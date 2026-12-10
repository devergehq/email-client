//! Spell checking for Edit › Spelling (REQ-MNU-20).
//!
//! 14 puts the spell-check trait in riffle-platform, which does not have one
//! yet; this local trait has the shape the app needs, and riffle-platform's
//! NSSpellChecker / Windows implementation should replace [`WordList`].

/// A misspelt word: byte range in the text and suggestions.
#[derive(Clone, Debug, PartialEq)]
pub struct Misspelling {
    pub range: std::ops::Range<usize>,
    pub suggestions: Vec<String>,
}

pub trait SpellCheck {
    fn check(&self, text: &str) -> Vec<Misspelling>;
}

/// A tiny word-list checker with a correction table (tests and fallback).
pub struct WordList {
    pub corrections: Vec<(&'static str, &'static str)>,
}

impl Default for WordList {
    fn default() -> Self {
        WordList { corrections: vec![("teh", "the"), ("recieve", "receive"), ("adress", "address")] }
    }
}

impl SpellCheck for WordList {
    fn check(&self, text: &str) -> Vec<Misspelling> {
        let mut out = Vec::new();
        let mut start = None;
        for (i, c) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
            match (c.is_alphabetic(), start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    let w = &text[s..i];
                    if let Some((_, fix)) = self.corrections.iter().find(|(bad, _)| bad.eq_ignore_ascii_case(w)) {
                        out.push(Misspelling { range: s..i, suggestions: vec![fix.to_string()] });
                    }
                    start = None;
                }
                _ => {}
            }
        }
        out
    }
}

/// The underline ranges a compose body draws while "Check Spelling While
/// Typing" is checked; none when it is off.
pub fn underlines(checker: &dyn SpellCheck, text: &str, enabled: bool) -> Vec<Misspelling> {
    if enabled { checker.check(text) } else { vec![] }
}
