//! Command palette ranking (09 "Command palette", REQ-KEY-10/11/13).

use std::collections::HashMap;
use std::sync::OnceLock;

/// Milliseconds since the Unix epoch.
pub type Millis = i64;

const WEEK_MS: f64 = 7.0 * 24.0 * 3600.0 * 1000.0;
const FRECENCY_PER_USE: f64 = 50.0;
const FRECENCY_CAP: f64 = 200.0;
const CONTEXT_BOOST: i32 = 100;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EntryKind {
    Command(String),
    Label { account: String, name: String },
    Account(String),
    SavedSearch(String),
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub kind: EntryKind,
    pub title: String,
    pub aliases: Vec<String>,
    /// The shortcut drawn on the row, from the active keymap (REQ-KEY-12).
    pub shortcut: Option<String>,
    /// `Some(reason)` when the command is unavailable now ("Needs a selected thread").
    pub unavailable: Option<String>,
    /// The command applies to the captured selection (+100).
    pub applies_to_selection: bool,
    /// The title and aliases prepared for matching, built on first use and
    /// kept, so typing re-ranks without re-lowercasing 2,000 labels
    /// (REQ-KEY-13). Leave it `Default::default()`.
    pub prep: OnceLock<Prep>,
}

/// One entry's match texts, lowercased once, plus its usage key.
#[derive(Clone, Debug)]
pub struct Prep {
    texts: Vec<Text>,
    key: String,
}

/// A normalised match text: its chars, the char index where each word
/// starts, and the words' initials.
#[derive(Clone, Debug)]
struct Text {
    norm: String,
    chars: Vec<char>,
    word_starts: Vec<usize>,
    initials: String,
}

impl Text {
    fn new(s: &str) -> Text {
        let norm = norm(s);
        let chars: Vec<char> = norm.chars().collect();
        let mut word_starts = Vec::new();
        let mut prev_word = false;
        for (i, c) in chars.iter().enumerate() {
            let w = c.is_alphanumeric();
            if w && !prev_word {
                word_starts.push(i);
            }
            prev_word = w;
        }
        let initials = word_starts.iter().map(|&i| chars[i]).collect();
        Text { norm, chars, word_starts, initials }
    }

    /// 09's tier table for an already-normalised, non-empty query.
    fn tier(&self, q: &str, qc: &[char]) -> Option<i32> {
        let t = &self.norm;
        if q == t {
            return Some(1000);
        }
        if t.starts_with(q) {
            return Some(800);
        }
        if qc.len() >= 2 && self.initials.starts_with(q) {
            return Some(600);
        }
        if self.word_starts.iter().skip(1).any(|&i| self.chars[i..].starts_with(qc) && !self.chars[i..i + qc.len()].iter().any(|c| !c.is_alphanumeric())) {
            return Some(500);
        }
        if t.contains(q) {
            return Some(300);
        }
        // Fuzzy subsequence: 100 − 5 × gaps.
        let tc = &self.chars;
        let mut i = 0;
        let mut gaps = 0;
        let mut last: Option<usize> = None;
        for &c in qc {
            let pos = tc[i..].iter().position(|&x| x == c)? + i;
            i = pos + 1;
            if let Some(l) = last {
                if pos > l + 1 {
                    gaps += 1;
                }
            }
            last = Some(pos);
        }
        Some((100 - 5 * gaps).max(1))
    }
}

impl Entry {
    fn prepared(&self) -> &Prep {
        self.prep.get_or_init(|| Prep {
            texts: std::iter::once(self.title.as_str()).chain(self.aliases.iter().map(String::as_str)).map(Text::new).collect(),
            key: self.key(),
        })
    }
}

impl Entry {
    pub fn command(id: &str, title: &str, aliases: &[&str]) -> Entry {
        Entry {
            kind: EntryKind::Command(id.to_string()),
            title: title.to_string(),
            aliases: aliases.iter().map(|s| s.to_string()).collect(),
            shortcut: None,
            unavailable: None,
            applies_to_selection: false,
            prep: OnceLock::new(),
        }
    }

    pub fn key(&self) -> String {
        match &self.kind {
            EntryKind::Command(id) => id.clone(),
            EntryKind::Label { account, name } => format!("label:{account}:{name}"),
            EntryKind::Account(a) => format!("account:{a}"),
            EntryKind::SavedSearch(s) => format!("search:{s}"),
        }
    }
}

/// Use history for frecency.
#[derive(Clone, Debug, Default)]
pub struct Usage {
    uses: HashMap<String, Vec<Millis>>,
}

impl Usage {
    pub fn record(&mut self, key: &str, at: Millis) {
        self.uses.entry(key.to_string()).or_default().push(at);
    }

    /// Up to +200: each use adds weight that halves every 7 days.
    pub fn frecency(&self, key: &str, now: Millis) -> i32 {
        let Some(v) = self.uses.get(key) else { return 0 };
        let w: f64 = v.iter().map(|&t| FRECENCY_PER_USE * 0.5f64.powf(((now - t).max(0)) as f64 / WEEK_MS)).sum();
        w.min(FRECENCY_CAP).round() as i32
    }

    /// Most recently used keys, newest first.
    pub fn recent(&self, n: usize) -> Vec<String> {
        let mut v: Vec<(Millis, &String)> = self.uses.iter().filter_map(|(k, t)| t.iter().max().map(|m| (*m, k))).collect();
        v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        v.into_iter().take(n).map(|(_, k)| k.clone()).collect()
    }
}

fn norm(s: &str) -> String {
    s.trim().trim_end_matches('…').trim_end_matches("...").trim().to_lowercase()
}

/// The best tier score of `query` against one string (09's tier table).
pub fn tier(query: &str, text: &str) -> Option<i32> {
    let q = norm(query);
    if q.is_empty() {
        return None;
    }
    let qc: Vec<char> = q.chars().collect();
    Text::new(text).tier(&q, &qc)
}

#[derive(Clone, Debug)]
pub struct Ranked {
    pub index: usize,
    pub score: i32,
    /// Shown dimmed with this reason (only for exact matches of unavailable commands).
    pub dimmed: Option<String>,
}

/// Rank `entries` for `query`. Deterministic: ties break alphabetically by title.
pub fn rank(entries: &[Entry], query: &str, usage: &Usage, now: Millis) -> Vec<Ranked> {
    let q = norm(query);
    if q.is_empty() {
        return vec![];
    }
    let qc: Vec<char> = q.chars().collect();
    let use_frecency = !usage.uses.is_empty();
    let mut out: Vec<Ranked> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let p = e.prepared();
        let Some(base) = p.texts.iter().filter_map(|t| t.tier(&q, &qc)).max() else { continue };
        if let Some(reason) = &e.unavailable {
            if base < 1000 {
                continue;
            }
            out.push(Ranked { index: i, score: base, dimmed: Some(reason.clone()) });
            continue;
        }
        let mut score = base;
        if use_frecency {
            score += usage.frecency(&p.key, now);
        }
        if e.applies_to_selection {
            score += CONTEXT_BOOST;
        }
        out.push(Ranked { index: i, score, dimmed: None });
    }
    out.sort_unstable_by(|a, b| b.score.cmp(&a.score).then_with(|| entries[a.index].title.cmp(&entries[b.index].title)).then(a.index.cmp(&b.index)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_the_table() {
        assert_eq!(tier("done", "Done"), Some(1000));
        assert_eq!(tier("rep", "Reply"), Some(800));
        assert_eq!(tier("sad", "Send and Done"), Some(600));
        assert_eq!(tier("all", "Reply All"), Some(500));
        assert_eq!(tier("ply", "Reply"), Some(300));
        assert_eq!(tier("rpl", "Reply"), Some(95));
        assert_eq!(tier("zzz", "Reply"), None);
    }
}
