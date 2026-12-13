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
    (w.focus == Pane::Search).then(|| dropdown(a, w, &t, cx))
}

fn mono(t: &Theme, text: impl Into<SharedString>, color: gpui::Hsla) -> gpui::Div {
    div().font_family(t.font("font.mono").family).text_size(px(11.)).line_height(px(14.)).text_color(color).child(text.into())
}

/// The header over a search's results (window-search-results): tabs for
/// all accounts, the account with the most results and the results with
/// attachments; then the query's operators as chips and "+ operator". The
/// per-account status chips (REQ-SRC-05/06) join the chip row while any
/// account is loading or failed; once all have answered, the footer names them.
pub fn list_header(a: &SearchArea, w: &WindowModel, cx: &mut Context<MainView>) -> Option<AnyElement> {
    let q = a.query_of(&w.view)?;
    let t = w.shared.borrow().theme();
    let link = t.accent_hsla(crate::theme::AccentRole::Link);
    let rows = a.results.get(&q).map(|l| l.rows.clone()).unwrap_or_default();
    let (top, attach) = {
        let s = w.shared.borrow();
        let mb = &s.mailbox;
        let mut per: std::collections::BTreeMap<String, usize> = Default::default();
        for h in &rows {
            let name = mb.account(&h.account).map(|a| a.short_label.clone()).unwrap_or_else(|| h.account.to_string());
            *per.entry(name).or_default() += 1;
        }
        let top = per.into_iter().max_by(|x, y| x.1.cmp(&y.1).then_with(|| y.0.cmp(&x.0)));
        let attach = rows.iter().filter(|h| mb.attachments.get(&h.message).is_some_and(|n| *n > 0)).count();
        (top, attach)
    };
    let mut tabs = vec![("All accounts".to_string(), rows.len())];
    if let Some(top) = top.filter(|_| a.merges.get(&q).is_some_and(|m| m.accounts.len() > 1)) {
        tabs.push(top);
    }
    tabs.push(("Attachments".to_string(), attach));
    let mut row = div().flex().items_end().gap(px(20.)).px(px(20.)).pt(px(16.));
    for (k, (name, count)) in tabs.into_iter().enumerate() {
        let on = k == 0;
        let (lc, cc) = if on { (t.hsla("text.primary"), link) } else { (t.hsla("text.secondary"), t.hsla("text.tertiary")) };
        let w8 = gpui::FontWeight(if on { 600.0 } else { 400.0 });
        row = row.child(
            div()
                .id(("search-tab", k))
                .debug_selector(move || format!("search-tab-{k}"))
                .role(Role::Tab)
                .aria_label(format!("{name}, {count}"))
                .aria_selected(on)
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().text_size(px(13.)).font_weight(w8).text_color(lc).child(name))
                        .child(div().text_size(px(12.)).font_weight(w8).text_color(cc).child(count.to_string())),
                )
                .child(div().h(px(2.)).when(on, |d| d.bg(link))),
        );
    }
    let tabs = div()
        .h(px(46.))
        .flex_none()
        .flex()
        .justify_between()
        .items_end()
        .pr(px(20.))
        .border_b_1()
        .border_color(t.hsla("border.subtle"))
        .child(row)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .pb(px(12.))
                .child(crate::icons::icon("search", 14.0, t.hsla("text.tertiary")))
                .child(mono(&t, "/", t.hsla("text.tertiary"))),
        );
    let mut bar = div()
        .id("search-chips")
        .debug_selector(|| "search-chips".into())
        .role(Role::Group)
        .aria_label("Search scope")
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .px(px(20.))
        .py(px(8.))
        .border_b_1()
        .border_color(t.hsla("border.subtle"));
    for (i, op) in crate::search::operator_chips(&q).into_iter().enumerate() {
        bar = bar.child(
            div()
                .debug_selector(move || format!("search-operator-{i}"))
                .px(px(8.))
                .py(px(3.))
                .rounded(px(RADIUS_CHIP))
                .bg(t.hsla("bg.row.hover"))
                .border_1()
                .border_color(t.hsla("border.subtle"))
                .child(mono(&t, op, t.hsla("text.primary"))),
        );
    }
    bar = bar.child(
        div()
            .id("search-add-operator")
            .debug_selector(|| "search-add-operator".into())
            .role(Role::Button)
            .aria_label("Add operator")
            .px(px(8.))
            .py(px(3.))
            .rounded(px(RADIUS_CHIP))
            .border_1()
            .border_color(t.hsla("border.subtle"))
            .cursor_pointer()
            .child(mono(&t, "+ operator", t.hsla("text.secondary")))
            .on_click(cx.listener(|this, _, window, cx| this.run("riffle.search", None, window, cx))),
    );
    let chips = a.chips(&q);
    let settled = chips.iter().all(|c| !c.error && !c.pending);
    for (i, c) in chips.into_iter().enumerate().filter(|_| !settled) {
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
    Some(div().flex_none().flex().flex_col().child(tabs).child(bar).into_any_element())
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
