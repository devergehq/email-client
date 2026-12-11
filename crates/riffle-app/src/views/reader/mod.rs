//! Drawing for the reader area (see `crate::reader`). Owned by the reader area worker.
//!
//! The HTML body is the bitmap `RenderedBody::paint` produces, drawn as a GPUI
//! image in the window's own scene: overlays draw above it (REQ-RDR-07) and
//! clicks in it go to `link_at` → `links::classify` without moving key focus
//! (REQ-RDR-06, REQ-RDR-17, REQ-RDR-18). Every colour, font, size and radius
//! comes from `crate::theme` (REQ-APP-01).

use crate::areas::Slot;
use crate::reader::state::{plain_paragraphs, Card, Effect, ReaderState};
use crate::reader::{raw_mode_label, ReaderArea, ORIGINAL_COLOURS};
use crate::state::layout::READER_BODY_MAX;
use crate::theme::{AccentRole, Appearance, Theme, RADIUS_CARD, RADIUS_CHIP, SPACING};
use crate::views::main::model::{Placement, WindowModel};
use crate::views::main::MainView;
use accesskit::Role;
use gpui::prelude::*;
use gpui::{canvas, div, img, px, AnyElement, Bounds, ClickEvent, Context, ImageSource, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, RenderImage, SharedString, Window};
use riffle_core::ids::MessageId;
use riffle_mime::metadata::Method;
use riffle_mime::raw::RawMode;
use riffle_render::darkmode::DarkToggle;
use riffle_render::export::BROWSER_WARNING;
use riffle_render::links::LinkAction;
use riffle_render::reader::Body;
use riffle_render::readstate::{MarkRead, MARK_READ_DELAY};
use riffle_render::render::Bitmap;
use riffle_render::simplified::SIMPLIFIED_CHIP;
use riffle_render::thread::CardState;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

/// GPUI images of painted bodies, by message and render generation.
#[derive(Default)]
pub struct ImageCache {
    map: HashMap<(MessageId, u64), Arc<RenderImage>>,
}

/// Premultiplied RGBA → the BGRA GPUI images hold.
pub fn to_render_image(b: &Bitmap) -> Arc<RenderImage> {
    let mut px = b.rgba.clone();
    for p in px.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    let buf = image::RgbaImage::from_raw(b.width, b.height, px).unwrap_or_else(|| image::RgbaImage::new(1, 1));
    Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))
}

fn text(t: &Theme, s: impl Into<SharedString>, colour: &str, font: &str) -> gpui::Div {
    let f = t.font(font);
    div().font_family(f.family).font_weight(gpui::FontWeight(f.weight as f32)).text_size(px(f.size)).line_height(px(f.line)).text_color(t.hsla(colour)).child(s.into())
}

fn button(t: &Theme, id: impl Into<gpui::ElementId>, selector: String, label: String) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || selector.clone())
        .role(Role::Button)
        .aria_label(label.clone())
        .px(px(SPACING[2]))
        .py(px(SPACING[0]))
        .rounded(px(RADIUS_CHIP))
        .border_1()
        .border_color(t.hsla("border.subtle"))
        .cursor_pointer()
        .child(text(t, label, "text.primary", "font.ui").text_color(t.accent_hsla(AccentRole::Link)))
}

/// Apply what a click asked for.
fn apply(this: &mut MainView, e: Effect, window: &mut Window, cx: &mut Context<MainView>) {
    match e {
        Effect::OpenUrl(u) => cx.open_url(&u),
        Effect::Compose(m) => this.run("riffle.compose", Some(&m), window, cx),
        Effect::Redraw => cx.notify(),
        Effect::None => {}
    }
}

/// Mark messages read through the mailbox, off the undo stack so `Cmd-Z`
/// after Done undoes the Done; `U` restores `UNREAD` (REQ-RDR-29, D127).
fn mark_read(w: &WindowModel, ids: &[String]) -> bool {
    let Some(t) = w.focused_thread() else { return false };
    if ids.is_empty() {
        return false;
    }
    match w.shared.try_borrow_mut() {
        Ok(mut s) => s.mailbox.mark_read_quietly(&[t]),
        Err(_) => false,
    }
}

/// Draw the reading pane.
pub fn render(area: &ReaderArea, w: &WindowModel, cx: &mut Context<MainView>) -> AnyElement {
    let t = w.shared.borrow().theme();
    let dark = t.appearance == Appearance::Dark;
    let thread = w.focused_thread();
    let messages = thread.as_ref().map(|id| w.shared.borrow().mailbox.thread_messages(id).into_iter().cloned().collect()).unwrap_or_default();
    let now = Instant::now();
    ensure_quit_hook(cx);
    {
        let mut s = area.state.borrow_mut();
        let opened = s.thread != thread;
        let mut marked = s.show(thread.clone(), messages, dark, now);
        marked.extend(s.tick(now));
        s.set_dark(dark);
        if mark_read(w, &marked) {
            cx.notify();
        }
        if opened && thread.is_some() && crate::reader::shared().borrow().mark_read == MarkRead::After2s {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(MARK_READ_DELAY + std::time::Duration::from_millis(50)).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
        // The per-message Original/Adapted toggle lives in the shell (REQ-RDR-14).
        let default = crate::reader::shared().borrow().dark_default;
        for i in 0..s.cards.len() {
            let flipped = w.original.is_original(s.cards[i].id.as_str());
            let want = match (default, flipped) {
                (d, false) => d,
                (DarkToggle::Original, true) => DarkToggle::Adapted,
                (DarkToggle::Adapted, true) => DarkToggle::Original,
            };
            s.set_toggle(i, want);
        }
    }

    let mut col = div()
        .id("reader")
        .debug_selector(|| "reader".into())
        .role(Role::Document)
        .aria_label("Reader")
        .size_full()
        .flex()
        .flex_col()
        .gap(px(SPACING[3]))
        .overflow_y_scroll()
        .px(px(t.metrics().reader_padding_x))
        .py(px(SPACING[3]));
    if let Some(tid) = &thread {
        let subject = w.shared.borrow().mailbox.thread(tid).map(|t| t.subject.clone()).unwrap_or_default();
        col = col.child(text(&t, subject, "text.primary", "font.reader.subject"));
        let raw_open = area.state.borrow().raw.is_some();
        if raw_open {
            col = col.child(raw_view(area, &t, cx));
        } else {
            let n = area.state.borrow().cards.len();
            let class = w.shared.borrow().mailbox.class(tid);
            for i in 0..n {
                col = col.child(card(area, i, &t, dark, class, cx));
            }
        }
    }
    if let Some(c) = &w.compose {
        if c.placement == Placement::Inline {
            if let Some(e) = w.areas.iter().find_map(|a| a.render(Slot::Compose, w, cx)) {
                col = col.child(e);
            }
        }
    }
    let mut root = div().relative().size_full().child(col);
    if let Some(d) = confirm_sheet(area, &t, cx) {
        root = root.child(d);
    }
    if let Some(d) = export_sheet(area, &t, cx) {
        root = root.child(d);
    }
    root.into_any_element()
}

fn ensure_quit_hook(cx: &mut Context<MainView>) {
    let sh = crate::reader::shared();
    if sh.borrow().quit_hook {
        return;
    }
    sh.borrow_mut().quit_hook = true;
    // App-level, not tied to this window: closing the first window must not
    // drop the cleanup (REQ-RDR-32).
    let app: &mut gpui::App = cx;
    app.on_app_quit(|_| {
        crate::reader::quit_cleanup();
        async {}
    })
    .detach();
}

fn card(area: &ReaderArea, i: usize, t: &Theme, dark: bool, class: Option<riffle_core::class::MailClass>, cx: &mut Context<MainView>) -> AnyElement {
    let st = area.state.clone();
    let mut s = area.state.borrow_mut();
    let focus = s.focus;
    let metadata = s.metadata;
    let c = &mut s.cards[i];
    if c.state == CardState::Collapsed {
        let label = format!("{}, {}", c.sender, c.snippet);
        return div()
            .id(("reader-card-line", i))
            .debug_selector(move || format!("reader-card-line-{i}"))
            .role(Role::Button)
            .aria_label(label.clone())
            .aria_expanded(false)
            .px(px(SPACING[3]))
            .py(px(SPACING[1]))
            .rounded(px(RADIUS_CARD))
            .bg(t.hsla("bg.raised"))
            .cursor_pointer()
            .child(text(t, label, "text.secondary", "font.list.snippet"))
            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                st.borrow_mut().expand(i, dark);
                cx.notify();
            }))
            .into_any_element();
    }
    let mut header = div().flex().flex_row().items_center().gap(px(SPACING[2])).child(text(t, c.sender.clone(), "text.primary", "font.ui.emphasis"));
    if c.reply_to_mismatch {
        let rt = c.parsed.header("Reply-To").map(|h| h.value.clone()).unwrap_or_default();
        let l = format!("Reply-To: {rt}");
        header = header.child(
            div()
                .id(("reply-to-mismatch", i))
                .debug_selector(move || format!("reply-to-mismatch-{i}"))
                .role(Role::Alert)
                .aria_label(format!("Reply goes to another domain: {rt}"))
                .px(px(SPACING[1]))
                .rounded(px(RADIUS_CHIP))
                .bg(t.hsla("bg.warning.tint"))
                .child(text(t, l, "warning.text", "font.ui")),
        );
    }
    let html = c.is_html();
    let has_plain = !c.parsed.text_bodies.is_empty() && !c.parsed.html_bodies.is_empty();
    let showing_plain = c.body.as_ref().is_some_and(|b| b.showing_plain);
    let mut actions = div().flex().flex_row().gap(px(SPACING[2]));
    if html {
        let st2 = st.clone();
        actions = actions.child(button(t, ("open-in-browser", i), format!("open-in-browser-{i}"), "Open in browser".into()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            let e = st2.borrow_mut().open_in_browser(i);
            apply(this, e, window, cx);
        })));
    }
    if html && dark {
        let l = if c.toggle == DarkToggle::Original { "Adapt colours" } else { "Show original colours" };
        let st2 = st.clone();
        actions = actions.child(button(t, ("original-colours", i), format!("original-colours-{i}"), l.into()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            st2.borrow_mut().focus = i;
            this.run(ORIGINAL_COLOURS, None, window, cx);
        })));
    }
    if has_plain {
        let l = if showing_plain { "Show HTML" } else { "Show plain text" };
        let st2 = st.clone();
        actions = actions.child(button(t, ("plain-toggle", i), format!("plain-toggle-{i}"), l.into()).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            st2.borrow_mut().show_plain(i, !showing_plain);
            cx.notify();
        })));
    }
    let mut card = div()
        .id(("reader-card", i))
        .debug_selector(move || format!("reader-card-{i}"))
        .flex()
        .flex_col()
        .gap(px(SPACING[2]))
        .p(px(SPACING[3]))
        .rounded(px(RADIUS_CARD))
        .bg(t.hsla("bg.raised"))
        .when(i == focus, |d| d.border_1().border_color(t.hsla("border.strong")))
        .child(header)
        .child(actions);
    if let Some(b) = c.body.as_ref().and_then(|b| b.banner.clone()) {
        let mut banner = div()
            .id(("remote-banner", i))
            .debug_selector(move || format!("remote-banner-{i}"))
            .role(Role::Alert)
            .aria_label(format!("{} {}", b.text, b.ip_note.unwrap_or("")))
            .flex()
            .flex_col()
            .gap(px(SPACING[1]))
            .p(px(SPACING[2]))
            .rounded(px(RADIUS_CHIP))
            .bg(t.hsla("bg.warning.tint"))
            .child(text(t, b.text.clone(), "warning.text", "font.ui"));
        if let Some(note) = b.ip_note {
            banner = banner.child(text(t, note, "text.secondary", "font.ui"));
        }
        let mut row = div().flex().flex_row().gap(px(SPACING[2]));
        for (k, choice) in b.choices.iter().copied().enumerate() {
            let st2 = st.clone();
            row = row.child(button(t, ("remote-choice", i * 8 + k), format!("remote-choice-{i}-{k}"), choice.label().into()).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                st2.borrow_mut().choose(i, choice);
                cx.notify();
            })));
        }
        card = card.child(banner.child(row));
    }
    if c.body.as_ref().is_some_and(|b| b.simplified_chip()) {
        card = card.child(
            div()
                .id(("simplified-chip", i))
                .debug_selector(move || format!("simplified-chip-{i}"))
                .role(Role::Status)
                .aria_label(SIMPLIFIED_CHIP)
                .px(px(SPACING[1]))
                .rounded(px(RADIUS_CHIP))
                .bg(t.hsla("bg.badge"))
                .child(text(t, SIMPLIFIED_CHIP, "text.secondary", "font.ui")),
        );
    }
    let body_text = c.body_text();
    let body = body_view(&mut s, i, t, area, body_text, cx);
    card = card.child(body);
    drop(s);
    if metadata && i == focus {
        card = card.child(metadata_panel(area, t, cx));
        let id = area.state.borrow().cards.get(i).map(|c| c.id.clone());
        if let Some(line) = id.and_then(|id| crate::reader::classified_as(&id, class)) {
            card = card.child(
                div()
                    .id("classified-as")
                    .debug_selector(|| "classified-as".into())
                    .role(Role::Label)
                    .aria_label(line.clone())
                    .child(text(t, line, "text.secondary", "font.ui")),
            );
        }
    }
    card.into_any_element()
}

fn body_view(s: &mut ReaderState, i: usize, t: &Theme, area: &ReaderArea, body_text: String, cx: &mut Context<MainView>) -> AnyElement {
    let base = div()
        .id(("reader-body", i))
        .debug_selector(move || format!("reader-body-{i}"))
        .role(Role::Document)
        .aria_label("Message body")
        .aria_value(body_text.clone())
        .max_w(px(READER_BODY_MAX));
    let c: &Card = &s.cards[i];
    let (id, gen) = (c.id.clone(), c.generation);
    match c.body.as_ref().map(|b| &b.body) {
        Some(Body::Html(_)) => {
            let Some(bitmap) = s.ensure_bitmap(i) else { return base.into_any_element() };
            let scale = crate::reader::shared().borrow().scale.max(0.01);
            let (w_px, h_px) = (bitmap.width as f32 / scale, bitmap.height as f32 / scale);
            let image = {
                let mut cache = area.images.borrow_mut();
                if !cache.map.contains_key(&(id.clone(), gen)) {
                    cache.map.retain(|(m, _), _| *m != id);
                    cache.map.insert((id.clone(), gen), to_render_image(bitmap));
                }
                cache.map[&(id.clone(), gen)].clone()
            };
            let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
            let b2 = bounds.clone();
            let st = area.state.clone();
            base.relative()
                .w(px(w_px))
                .h(px(h_px))
                .cursor_pointer()
                .child(img(ImageSource::Render(image)).w(px(w_px)).h(px(h_px)))
                .child(canvas(move |b, _, _| b2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                        let b = bounds.get();
                        let (x, y) = (f32::from(e.position.x - b.origin.x), f32::from(e.position.y - b.origin.y));
                        let eff = st.borrow_mut().click(i, x, y);
                        apply(this, eff, window, cx);
                    }),
                )
                .into_any_element()
        }
        Some(Body::Simplified(_)) => {
            let hl = s.highlights(&body_text);
            base.child(crate::views::main::label_hl(t, body_text, hl, "text.primary", "font.reader.body")).into_any_element()
        }
        Some(Body::Plain(blocks)) => {
            let mut d = base.flex().flex_col().gap(px(SPACING[2]));
            for (j, (depth, p)) in plain_paragraphs(blocks).into_iter().enumerate() {
                let hl = s.highlights(&p);
                let para = crate::views::main::label_hl(t, p, hl, if depth > 0 { "text.secondary" } else { "text.primary" }, "font.reader.body");
                let para = if depth > 0 { para.pl(px(SPACING[3] * depth as f32)).border_l_2().border_color(t.hsla("border.subtle")) } else { para };
                d = d.child(selectable(&*s, area, i, j, para.into_any_element(), t, cx));
            }
            d.into_any_element()
        }
        None => base.into_any_element(),
    }
}

/// One paragraph of a text body: drag across paragraphs (or double-click
/// one) to select text that R/A/F then quote (REQ-CMP-21). Never takes key focus.
fn selectable(s: &ReaderState, area: &ReaderArea, card: usize, para: usize, child: AnyElement, t: &Theme, cx: &mut Context<MainView>) -> AnyElement {
    let (down, up) = (area.state.clone(), area.state.clone());
    let mut d = div()
        .id(("reader-para", card * 10_000 + para))
        .debug_selector(move || format!("reader-para-{card}-{para}"))
        .child(child)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                let mut st = down.borrow_mut();
                if e.click_count >= 2 {
                    st.select_paragraphs(card, para..=para);
                } else {
                    st.press_paragraph(card, para);
                }
                cx.notify();
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |_, _: &MouseUpEvent, _, cx| {
                up.borrow_mut().release_paragraph(card, para);
                cx.notify();
            }),
        );
    if s.is_selected(card, para) {
        d = d.bg(t.accent_hsla(crate::theme::AccentRole::Selection)).rounded(px(RADIUS_CHIP));
    }
    d.into_any_element()
}

fn metadata_panel(area: &ReaderArea, t: &Theme, cx: &mut Context<MainView>) -> AnyElement {
    let Some(p) = area.state.borrow().metadata_panel() else { return div().into_any_element() };
    let mut d = div()
        .id("metadata-panel")
        .debug_selector(|| "metadata-panel".into())
        .role(Role::Group)
        .aria_label("Metadata")
        .flex()
        .flex_col()
        .gap(px(SPACING[1]))
        .p(px(SPACING[2]))
        .rounded(px(RADIUS_CHIP))
        .border_1()
        .border_color(t.hsla("border.subtle"))
        .child(text(t, p.verdict_label(), "text.primary", "font.ui.emphasis"));
    let rows = p.auth_rows.clone().unwrap_or_else(|| p.local_only.clone());
    for (k, r) in rows.iter().enumerate() {
        let mut l = format!("{:?} {}", r.method, r.provider.label()).to_uppercase();
        if let Some(dm) = &r.domain {
            let key = match r.method {
                Method::Spf => "smtp.mailfrom",
                Method::Dmarc => "header.from",
                _ => "d",
            };
            l.push_str(&format!(" {key}={dm}"));
        }
        if let Some(sel) = &r.selector {
            l.push_str(&format!(" s={sel}"));
        }
        if let Some(loc) = r.local {
            l.push_str(&format!(" · local {}", loc.label()));
        }
        if let Some(n) = r.note {
            l.push_str(&format!(" · {n}"));
        }
        let colour = if r.disagrees { "critical.text" } else { "text.secondary" };
        d = d.child(
            div()
                .id(("auth-row", k))
                .debug_selector(move || format!("auth-row-{k}"))
                .role(Role::Label)
                .aria_label(l.clone())
                .when(r.disagrees, |e| e.bg(t.hsla("bg.critical.tint")))
                .child(text(t, l, colour, "font.mono")),
        );
    }
    for (k, h) in p.received.iter().enumerate() {
        let l = format!(
            "{} {} {}",
            h.by_host.clone().unwrap_or_default(),
            h.ip.clone().unwrap_or_default(),
            h.delay_secs.map(|s| format!("+{s}s")).unwrap_or_default()
        );
        d = d.child(
            div()
                .id(("hop-row", k))
                .debug_selector(move || format!("hop-row-{k}"))
                .role(Role::Label)
                .aria_label(l.clone())
                .when(h.slow, |e| e.bg(t.hsla("bg.warning.tint")))
                .child(text(t, l, "text.secondary", "font.mono")),
        );
    }
    for (k, f) in p.identity.iter().chain(&p.lists).chain(&p.provider).enumerate() {
        let copy = f.copy.clone();
        let lab = f.label;
        d = d.child(
            div()
                .flex()
                .flex_row()
                .gap(px(SPACING[2]))
                .when(f.highlighted, |e| e.bg(t.hsla("bg.warning.tint")))
                .child(text(t, format!("{}: {}", f.label, f.display), if f.highlighted { "warning.text" } else { "text.secondary" }, "font.ui"))
                .child(button(t, ("copy-field", k), format!("copy-{lab}"), format!("Copy {lab}")).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy.clone()));
                }))),
        );
    }
    d.into_any_element()
}

fn raw_view(area: &ReaderArea, t: &Theme, cx: &mut Context<MainView>) -> AnyElement {
    let s = area.state.borrow();
    let Some(r) = s.raw.as_ref() else { return div().into_any_element() };
    let other = if r.mode == RawMode::Exact { RawMode::Decoded } else { RawMode::Exact };
    let body = r.source.view(r.mode);
    let st = area.state.clone();
    div()
        .id("raw-source")
        .debug_selector(|| "raw-source".into())
        .role(Role::Document)
        .aria_label(format!("Raw source, {}", raw_mode_label(r.mode)))
        .aria_value(body.clone())
        .flex()
        .flex_col()
        .gap(px(SPACING[2]))
        .child(button(t, "raw-mode", "raw-mode".into(), format!("Show {}", raw_mode_label(other))).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            st.borrow_mut().set_raw_mode(other);
            cx.notify();
        })))
        .child(text(t, body, "text.primary", "font.mono").whitespace_normal())
        .into_any_element()
}

fn sheet(t: &Theme, id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .role(Role::AlertDialog)
        .absolute()
        .top(px(SPACING[5]))
        .left(px(SPACING[5]))
        .right(px(SPACING[5]))
        .flex()
        .flex_col()
        .gap(px(SPACING[2]))
        .p(px(SPACING[4]))
        .rounded(px(RADIUS_CARD))
        .bg(t.hsla("bg.raised"))
        .border_1()
        .border_color(t.hsla("border.strong"))
}

fn confirm_sheet(area: &ReaderArea, t: &Theme, cx: &mut Context<MainView>) -> Option<AnyElement> {
    let (real, shown) = match &area.state.borrow().confirm {
        Some(LinkAction::Confirm { real_host, shown, .. }) => (real_host.clone(), shown.clone()),
        _ => return None,
    };
    let msg = format!("This link goes to {real}, not {shown}.");
    let (a, b) = (area.state.clone(), area.state.clone());
    Some(
        sheet(t, "link-confirm")
            .aria_label(msg.clone())
            .child(text(t, msg, "warning.text", "font.ui.emphasis"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(SPACING[2]))
                    .child(button(t, "link-confirm-open", "link-confirm-open".into(), format!("Open {real}")).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let e = a.borrow_mut().resolve_confirm(true);
                        apply(this, e, window, cx);
                    })))
                    .child(button(t, "link-confirm-cancel", "link-confirm-cancel".into(), "Cancel".into()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let e = b.borrow_mut().resolve_confirm(false);
                        apply(this, e, window, cx);
                    }))),
            )
            .into_any_element(),
    )
}

fn export_sheet(area: &ReaderArea, t: &Theme, cx: &mut Context<MainView>) -> Option<AnyElement> {
    area.state.borrow().export_warning?;
    let (a, b) = (area.state.clone(), area.state.clone());
    Some(
        sheet(t, "export-warning")
            .aria_label(BROWSER_WARNING)
            .child(text(t, BROWSER_WARNING, "warning.text", "font.ui"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(SPACING[2]))
                    .child(button(t, "export-open", "export-open".into(), "Open in browser".into()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let e = a.borrow_mut().accept_export_warning(true);
                        apply(this, e, window, cx);
                    })))
                    .child(button(t, "export-cancel", "export-cancel".into(), "Cancel".into()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let e = b.borrow_mut().accept_export_warning(false);
                        apply(this, e, window, cx);
                    }))),
            )
            .into_any_element(),
    )
}
