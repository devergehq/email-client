//! Drawing for the search area (see `crate::search`). Owned by the search area worker.
//!
//! One overlay: under the search box while it has focus (the parse error
//! underlined, then autocomplete or recent searches), and the scope chips
//! above a search's results.

use crate::search::SearchArea;
use crate::theme::{Theme, RADIUS_CHIP, RADIUS_POPOVER, SPACING, TOOLBAR_HEIGHT};
use crate::views::main::model::{Pane, WindowModel};
use crate::views::main::MainView;
use accesskit::Role;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, SharedString};

fn label(t: &Theme, text: impl Into<SharedString>, token: &str, size: &str) -> gpui::Div {
    let f = t.font(size);
    div().font_family(f.family).font_weight(gpui::FontWeight(f.weight as f32)).text_size(px(f.size)).line_height(px(f.line)).text_color(t.hsla(token)).child(text.into())
}

/// The left edge of the list segment, where the search box sits.
fn left(w: &WindowModel) -> f32 {
    if w.layout.sidebar_hidden {
        SPACING[4]
    } else {
        w.layout.width(crate::state::layout::Column::Sidebar) + SPACING[2]
    }
}

pub fn overlay(a: &SearchArea, w: &WindowModel, cx: &mut Context<MainView>) -> Option<AnyElement> {
    let t = w.shared.borrow().theme();
    if w.focus == Pane::Search {
        return Some(dropdown(a, w, &t, cx));
    }
    let q = a.query_of(&w.view)?;
    let chips = a.chips(&q);
    if chips.is_empty() {
        return None;
    }
    let mut bar = div()
        .id("search-chips")
        .debug_selector(|| "search-chips".into())
        .role(Role::Group)
        .aria_label("Search scope")
        .absolute()
        .top(px(TOOLBAR_HEIGHT + SPACING[1]))
        .left(px(left(w)))
        .flex()
        .gap(px(SPACING[1]));
    for (i, c) in chips.into_iter().enumerate() {
        let token = if c.error { "critical.text" } else if c.pending { "text.tertiary" } else { "text.secondary" };
        let mut chip = div()
            .id(("search-chip", i))
            .debug_selector(move || format!("search-chip-{i}"))
            .role(if c.error { Role::Button } else { Role::Status })
            .aria_label(c.text.clone())
            .px(px(SPACING[2]))
            .rounded(px(RADIUS_CHIP))
            .bg(t.hsla(if c.error { "bg.critical.tint" } else { "bg.badge" }))
            .child(label(&t, c.text.clone(), token, "font.footer"));
        if let Some(acct) = c.retry {
            chip = chip.on_click(cx.listener(move |this, _, window, cx| this.run("riffle.search.retry", Some(acct.as_str()), window, cx)));
        }
        bar = bar.child(chip);
    }
    Some(bar.into_any_element())
}

fn dropdown(a: &SearchArea, w: &WindowModel, t: &Theme, _cx: &mut Context<MainView>) -> AnyElement {
    let mut panel = div()
        .id("search-dropdown")
        .debug_selector(|| "search-dropdown".into())
        .role(Role::ListBox)
        .aria_label("Search suggestions")
        .absolute()
        .top(px(TOOLBAR_HEIGHT))
        .left(px(left(w)))
        .w(px(w.layout.width(crate::state::layout::Column::List).max(320.0)))
        .p(px(SPACING[2]))
        .rounded(px(RADIUS_POPOVER))
        .bg(t.hsla("bg.raised"))
        .border_1()
        .border_color(t.hsla("border.subtle"))
        .flex()
        .flex_col()
        .gap(px(SPACING[1]));
    let text = &w.search.text;
    if let Some(e) = a.error.as_ref().filter(|_| !text.is_empty()) {
        // REQ-SRC-07: the query with the error position underlined.
        let at = e.position.min(text.len());
        let end = text[at..].chars().next().map(|c| at + c.len_utf8()).unwrap_or(at);
        let mid = if end > at { text[at..end].to_string() } else { " ".to_string() };
        panel = panel.child(
            div()
                .id("search-error")
                .debug_selector(|| "search-error".into())
                .role(Role::Alert)
                .aria_label(format!("Query error: {}", e.message))
                .flex()
                .child(label(t, text[..at].to_string(), "text.primary", "font.ui"))
                .child(
                    div()
                        .id("search-error-underline")
                        .debug_selector(|| "search-error-underline".into())
                        .border_b_2()
                        .border_color(t.hsla("critical.text"))
                        .child(label(t, mid, "critical.text", "font.ui")),
                )
                .child(label(t, text[end..].to_string(), "text.primary", "font.ui")),
        );
        panel = panel.child(label(t, e.message.clone(), "critical.text", "font.footer"));
    }
    let rows: Vec<(String, bool)> = if text.is_empty() {
        a.recent.iter().enumerate().map(|(i, r)| (r.clone(), a.recent_cursor == Some(i))).collect()
    } else {
        a.suggestions(text).into_iter().map(|s| (s.text, false)).collect()
    };
    let prefix = if text.is_empty() { "search-recent" } else { "search-suggestion" };
    for (i, (r, sel)) in rows.into_iter().enumerate() {
        panel = panel.child(
            div()
                .id((prefix, i))
                .debug_selector(move || format!("{prefix}-{i}"))
                .role(Role::ListBoxOption)
                .aria_label(r.clone())
                .aria_selected(sel)
                .px(px(SPACING[2]))
                .rounded(px(RADIUS_CHIP))
                .when(sel, |d| d.bg(t.row_selected(true)))
                .child(label(t, r, "text.primary", "font.ui")),
        );
    }
    panel.into_any_element()
}
