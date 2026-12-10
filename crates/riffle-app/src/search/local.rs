//! Matching a parsed query against one message in Riffle itself: recently
//! synced mail before the local index exists (REQ-SRC-23). Operators Riffle
//! cannot evaluate here match everything, so the local set is a superset and
//! never hides a provider result.

use super::query::{Node, Term, Value};

/// The searchable text of one message.
#[derive(Clone, Debug, Default)]
pub struct Doc {
    pub subject: String,
    pub from: String,
    pub to: String,
    pub body: String,
    pub labels: Vec<String>,
    pub unread: bool,
    pub starred: bool,
    pub has_attachment: bool,
}

fn contains(hay: &str, needle: &str) -> bool {
    hay.to_lowercase().contains(&needle.to_lowercase())
}

fn term(t: &Term, d: &Doc) -> bool {
    let v = match &t.value {
        Value::Word(w) | Value::Phrase(w) => w.clone(),
        Value::Group(g) => {
            // `from:(a OR b)`: apply the operator to each term of the group.
            return group(t.op.as_deref(), g, d);
        }
    };
    match t.op.as_deref() {
        None => [&d.subject, &d.from, &d.to, &d.body].iter().any(|f| contains(f, &v)),
        Some("subject") => contains(&d.subject, &v),
        Some("from") => contains(&d.from, &v),
        Some("to") | Some("cc") | Some("bcc") => contains(&d.to, &v),
        Some("label") => d.labels.iter().any(|l| l.eq_ignore_ascii_case(&v) || l.replace('/', "-").eq_ignore_ascii_case(&v)),
        Some("is") => match v.as_str() {
            "unread" => d.unread,
            "read" => !d.unread,
            "starred" => d.starred,
            _ => true,
        },
        Some("has") if v == "attachment" => d.has_attachment,
        _ => true,
    }
}

fn group(op: Option<&str>, g: &Node, d: &Doc) -> bool {
    match g {
        Node::Term(t) if t.op.is_none() => term(&Term { op: op.map(str::to_string), value: t.value.clone() }, d),
        Node::Or(v, _) => v.iter().any(|x| group(op, x, d)),
        Node::And(v) => v.iter().all(|x| group(op, x, d)),
        Node::Group(x) => group(op, x, d),
        Node::Not(x) => !group(op, x, d),
        other => matches(other, d),
    }
}

pub fn matches(n: &Node, d: &Doc) -> bool {
    match n {
        Node::Term(t) => term(t, d),
        Node::Not(x) => !matches(x, d),
        Node::And(v) => v.iter().all(|x| matches(x, d)),
        Node::Or(v, _) => v.iter().any(|x| matches(x, d)),
        Node::Group(x) => matches(x, d),
        Node::Around(a, _, b) => matches(a, d) && matches(b, d),
    }
}

/// The words a result should highlight: every positive free-text, phrase
/// and `subject:` term (REQ-SRC-12).
pub fn highlight_terms(n: &Node) -> Vec<String> {
    let mut out = vec![];
    for (t, neg) in n.terms() {
        if neg {
            continue;
        }
        if matches!(t.op.as_deref(), None | Some("subject")) {
            if let Value::Word(w) | Value::Phrase(w) = &t.value {
                if !matches!(w.as_str(), "OR" | "AND" | "AROUND") {
                    out.push(w.clone());
                }
            }
        }
    }
    out
}

/// Byte ranges of `text` to highlight, case-insensitive, merged and sorted.
pub fn highlight(text: &str, terms: &[String]) -> Vec<std::ops::Range<usize>> {
    let lower = text.to_lowercase();
    let mut out: Vec<std::ops::Range<usize>> = vec![];
    if lower.len() != text.len() {
        // Lower-casing changed byte lengths: fall back to ASCII-only folding.
        return highlight_ascii(text, terms);
    }
    for t in terms {
        let t = t.to_lowercase();
        if t.is_empty() {
            continue;
        }
        let mut from = 0;
        while let Some(i) = lower[from..].find(&t) {
            out.push(from + i..from + i + t.len());
            from += i + t.len();
        }
    }
    out.sort_by_key(|r| r.start);
    out
}

fn highlight_ascii(text: &str, terms: &[String]) -> Vec<std::ops::Range<usize>> {
    let lower = text.to_ascii_lowercase();
    let mut out = vec![];
    for t in terms {
        let t = t.to_ascii_lowercase();
        let mut from = 0;
        while let Some(i) = lower[from..].find(&t) {
            out.push(from + i..from + i + t.len());
            from += i + t.len().max(1);
        }
    }
    out.sort_by_key(|r: &std::ops::Range<usize>| r.start);
    out
}
