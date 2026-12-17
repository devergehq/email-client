//! One line of an editable field as drawn: its text, the selection behind
//! the selected chars and the caret at the cursor (D164). The compose
//! header fields and the settings fields draw through this, so the text keys'
//! moves and Shift-selections show the same way in each.

use crate::state::text::TextBuffer;
use gpui::prelude::*;

/// [`line`] for a whole buffer.
pub fn buffer(buf: &TextBuffer, caret: Option<Hsla>, caret_h: f32, caret_id: &'static str, selection: Hsla, piece: impl Fn(String) -> gpui::Div) -> gpui::Div {
    line(&buf.text, buf.cursor, buf.anchor, caret, caret_h, caret_id, selection, piece)
}
use gpui::{div, px, AnyElement, Hsla};

/// The text split at the cursor and selection: before, selected, after, and
/// whether the caret sits before the selected part (else after it).
pub fn spans(text: &str, cursor: usize, anchor: Option<usize>) -> (String, String, String, bool) {
    let n = text.chars().count();
    let c = cursor.min(n);
    let a = anchor.map(|a| a.min(n)).unwrap_or(c);
    let (s, e) = (a.min(c), a.max(c));
    let b = |ch: usize| text.char_indices().nth(ch).map(|(b, _)| b).unwrap_or(text.len());
    (text[..b(s)].to_string(), text[b(s)..b(e)].to_string(), text[b(e)..].to_string(), c == s)
}

/// The field's line: `piece` styles each run of text; `caret` is drawn when
/// `Some` (the visible half of its blink) with `caret_id` as its selector;
/// a selection shows on `selection`.
pub fn line(
    text: &str,
    cursor: usize,
    anchor: Option<usize>,
    caret: Option<Hsla>,
    caret_h: f32,
    caret_id: &'static str,
    selection: Hsla,
    piece: impl Fn(String) -> gpui::Div,
) -> gpui::Div {
    let (before, sel, after, caret_first) = spans(text, cursor, anchor);
    let mut row = div().flex().flex_row().items_center().min_w_0().whitespace_nowrap();
    let bar = || -> AnyElement {
        match caret {
            Some(c) => div().debug_selector(move || caret_id.into()).flex_none().w(px(1.)).h(px(caret_h)).bg(c).into_any_element(),
            None => div().flex_none().w(px(1.)).h(px(caret_h)).into_any_element(),
        }
    };
    if !before.is_empty() {
        row = row.child(piece(before));
    }
    if caret_first {
        row = row.child(bar());
    }
    if !sel.is_empty() {
        row = row.child(piece(sel).bg(selection).debug_selector(|| "text-selection".into()));
    }
    if !caret_first {
        row = row.child(bar());
    }
    if !after.is_empty() {
        row = row.child(piece(after));
    }
    row
}
