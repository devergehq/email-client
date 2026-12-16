//! Drawing for the inbox area (see `crate::inbox`). Owned by the inbox area worker.
//!
//! The thread list: the pinned Critical band header with its count, or the
//! collapsed "No critical mail" line (REQ-TRI-04, REQ-TRI-31), then one row
//! per thread with its account colour marker and short name (REQ-TRI-02).
//! Every line has an AccessKit role and label (REQ-PLT-05); every colour,
//! font and size comes from `crate::theme` (REQ-APP-01).

use crate::inbox::present::{lines, Line, RowView};
use crate::theme::{AccentRole, Theme, SPACING};
use crate::views::main::model::{Pane, WindowModel};
use crate::views::main::MainView;
use accesskit::Role;
use gpui::prelude::*;
use gpui::{div, px, uniform_list, AnyElement, Context, Hsla, MouseButton, MouseDownEvent, SharedString};

fn h(t: &Theme, name: &str) -> Hsla {
    t.hsla(name)
}

fn label(t: &Theme, text: impl Into<SharedString>, token: &str, size: &str) -> gpui::Div {
    let f = t.font(size);
    div().font_family(f.family).font_weight(gpui::FontWeight(f.weight as f32)).text_size(px(f.size)).line_height(px(f.line)).text_color(h(t, token)).child(text.into())
}

/// The list column. The band line (the Critical header or "No critical mail") is pinned
/// above the rows, outside the `uniform_list`: a uniform list sizes every item like its
/// first, and with the half-height band line first every row was drawn half height, each
/// overlapping the next (Patrick's 0.1.7 screenshot).
pub fn list(w: &WindowModel, cx: &mut Context<MainView>) -> AnyElement {
    let all = lines(w);
    let rows = all.iter().filter(|l| matches!(l, Line::Row(_))).count();
    let t = w.shared.borrow().theme();
    let band = all.iter().position(|l| !matches!(l, Line::Row(_))).map(|i| line(&t, w, i, all[i].clone(), cx));
    div()
        .id("thread-list")
        .debug_selector(|| "list".into())
        .role(Role::List)
        .aria_label(format!("{rows} threads"))
        .size_full()
        .flex()
        .flex_col()
        .children(band)
        .child(
            uniform_list(
                "inbox-lines",
                rows,
                cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                    let t = this.model.shared.borrow().theme();
                    let row_h = t.metrics().list_row_height;
                    let all: Vec<RowView> = lines(&this.model).into_iter().filter_map(|l| if let Line::Row(r) = l { Some(r) } else { None }).collect();
                    range.filter_map(|i| all.get(i).cloned().map(|r| row(&t, &this.model, r, row_h, cx))).collect::<Vec<_>>()
                }),
            )
            .flex_1()
            .min_h_0(),
        )
        .into_any_element()
}

fn line(t: &Theme, m: &WindowModel, i: usize, l: Line, cx: &mut Context<MainView>) -> AnyElement {
    let row_h = t.metrics().list_row_height;
    match l {
        Line::BandHeader { count } => div()
            .id(("band", i))
            .debug_selector(|| "critical-band".into())
            .role(Role::Heading)
            .aria_label(format!("Critical, {count}"))
            .h(px(row_h / 2.0))
            .px(px(t.metrics().list_row_padding_x))
            .flex()
            .items_center()
            .gap(px(SPACING[2]))
            .border_l_2()
            .border_color(h(t, "critical.bar"))
            .bg(h(t, "bg.critical.tint"))
            .child(label(t, "Critical", "critical.text", "font.ui.emphasis"))
            .child(label(t, count.to_string(), "critical.text", "font.footer"))
            .into_any_element(),
        Line::NoCritical => div()
            .id(("band", i))
            .debug_selector(|| "no-critical".into())
            .role(Role::Label)
            .aria_label(crate::inbox::present::NO_CRITICAL)
            .h(px(row_h / 2.0))
            .px(px(t.metrics().list_row_padding_x))
            .flex()
            .items_center()
            .child(label(t, crate::inbox::present::NO_CRITICAL, "text.secondary", "font.footer"))
            .into_any_element(),
        Line::Row(r) => row(t, m, r, row_h, cx),
    }
}

fn row(t: &Theme, m: &WindowModel, r: RowView, row_h: f32, cx: &mut Context<MainView>) -> AnyElement {
    let i = r.index;
    let selected = i == m.cursor || m.selection.contains(&r.thread);
    let bg = selected.then(|| t.row_selected(m.focus == Pane::List));
    let email = r.account_email.clone();
    let aria = r.aria();
    div()
        .id(("row", i))
        .debug_selector(move || format!("row-{i}"))
        .role(Role::ListItem)
        .aria_label(aria)
        .aria_selected(selected)
        .h(px(row_h))
        .px(px(t.metrics().list_row_padding_x))
        .flex()
        .gap(px(SPACING[2]))
        .items_center()
        .when_some(bg, |d, bg| d.bg(bg))
        .when(r.critical, |d| d.border_l_2().border_color(h(t, "critical.bar")))
        .hover(|d| d.bg(h(t, "bg.row.hover")))
        .child(div().size(px(SPACING[2] - SPACING[0])).rounded_full().when(r.unread, |d| d.bg(t.accent_hsla(AccentRole::UnreadDot))))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .gap(px(SPACING[1]))
                        .items_center()
                        .child(label(t, r.sender.clone(), "text.primary", if r.unread { "font.ui.emphasis" } else { "font.ui" }))
                        .child(
                            div()
                                .debug_selector(move || format!("account-marker-{i}"))
                                .size(px(SPACING[2]))
                                .rounded_full()
                                .bg(crate::theme::to_hsla(t.account_color(r.account_color))),
                        )
                        .child(
                            div()
                                .id(("acct", i))
                                .debug_selector(move || format!("account-short-{i}"))
                                .tooltip(move |_, cx| cx.new(|_| crate::views::main::a11y::Tooltip(email.clone())).into())
                                .child(label(t, r.account_short.clone(), "text.secondary", "font.footer")),
                        )
                        .when(r.possibly_critical, |d| d.child(label(t, "Possibly critical", "critical.text", "font.footer"))),
                )
                .child(label(t, r.subject.clone(), "text.primary", "font.list.subject").whitespace_nowrap().overflow_hidden().text_ellipsis())
                .child(label(t, r.snippet.clone(), "text.secondary", "font.list.snippet").whitespace_nowrap().overflow_hidden().text_ellipsis().debug_selector(move || format!("row-snippet-{i}"))),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                if e.click_count >= 2 {
                    this.model.click_row(i, false);
                    this.run("fini.open_in_window", None, window, cx);
                } else {
                    this.model.click_row(i, e.modifiers.platform);
                    this.after_change(window, cx);
                }
            }),
        )
        .into_any_element()
}
