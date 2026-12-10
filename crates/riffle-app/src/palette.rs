//! Command palette ranking (09 "Command palette", REQ-KEY-10/11/13).

use std::collections::HashMap;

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

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}

/// The best tier score of `query` against one string (09's tier table).
pub fn tier(query: &str, text: &str) -> Option<i32> {
    let q = norm(query);
    let t = norm(text);
    if q.is_empty() {
        return None;
    }
    if q == t {
        return Some(1000);
    }
    if t.starts_with(&q) {
        return Some(800);
    }
    let ws = words(&t);
    let initials: String = ws.iter().filter_map(|w| w.chars().next()).collect();
    if q.chars().count() >= 2 && initials.starts_with(&q) {
        return Some(600);
    }
    if ws.iter().skip(1).any(|w| w.starts_with(&q)) {
        return Some(500);
    }
    if t.contains(&q) {
        return Some(300);
    }
    // Fuzzy subsequence: 100 − 5 × gaps.
    let tc: Vec<char> = t.chars().collect();
    let mut i = 0;
    let mut gaps = 0;
    let mut last: Option<usize> = None;
    for qc in q.chars() {
        let mut found = None;
        while i < tc.len() {
            if tc[i] == qc {
                found = Some(i);
                i += 1;
                break;
            }
            i += 1;
        }
        let pos = found?;
        if let Some(l) = last {
            if pos > l + 1 {
                gaps += 1;
            }
        }
        last = Some(pos);
    }
    Some((100 - 5 * gaps).max(1))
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
    let mut out: Vec<Ranked> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let best = std::iter::once(e.title.as_str()).chain(e.aliases.iter().map(String::as_str)).filter_map(|s| tier(query, s)).max();
        let Some(base) = best else { continue };
        if let Some(reason) = &e.unavailable {
            if base < 1000 {
                continue;
            }
            out.push(Ranked { index: i, score: base, dimmed: Some(reason.clone()) });
            continue;
        }
        let mut score = base + usage.frecency(&e.key(), now);
        if e.applies_to_selection {
            score += CONTEXT_BOOST;
        }
        out.push(Ranked { index: i, score, dimmed: None });
    }
    out.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| entries[a.index].title.cmp(&entries[b.index].title)));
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
