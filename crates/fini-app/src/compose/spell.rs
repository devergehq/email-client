//! Spelling in the compose body and subject (05 L5, REQ-CMP-51). The checker
//! is the platform trait (`crate::platform::spelling`); compose decides what
//! is not checked: code spans and blocks, URLs and email addresses. Quotes
//! and signatures are separate blocks and never part of the checked text.

use crate::platform::spelling::{Misspelling, SpellCheck};
use std::ops::Range;

/// Byte ranges of the text spell checking skips.
pub fn skipped(text: &str) -> Vec<Range<usize>> {
    let mut out = vec![];
    // Fenced blocks and code spans.
    let mut i = 0;
    while let Some(p) = text[i..].find('`') {
        let s = i + p;
        let fence = text[s..].starts_with("```");
        let tick = if fence { "```" } else { "`" };
        let from = s + tick.len();
        let e = text[from..].find(tick).map(|e| from + e + tick.len()).unwrap_or(text.len());
        out.push(s..e);
        i = e;
        if i >= text.len() {
            break;
        }
    }
    // URLs and email addresses: whitespace-delimited words containing "://", "www." or "@".
    let mut start = None;
    for (j, c) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        match (c.is_whitespace() || c == '<' || c == '>' || c == '(' || c == ')', start) {
            (false, None) => start = Some(j),
            (true, Some(s)) => {
                let w = &text[s..j];
                if w.contains("://") || w.starts_with("www.") || w.contains('@') {
                    out.push(s..j);
                }
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The underlines to draw: the checker's findings outside skipped ranges.
pub fn check(checker: &dyn SpellCheck, text: &str, enabled: bool) -> Vec<Misspelling> {
    if !enabled {
        return vec![];
    }
    let skip = skipped(text);
    checker.check(text).into_iter().filter(|m| !skip.iter().any(|r| r.start <= m.range.start && m.range.end <= r.end)).collect()
}

/// Replace a misspelt range (bytes) with a suggestion.
pub fn replace(text: &str, range: Range<usize>, with: &str) -> String {
    format!("{}{with}{}", &text[..range.start], &text[range.end..])
}
