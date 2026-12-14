//! Drawing for the compose area (see `crate::compose`). Owned by the compose area worker.
//!
//! The composer (inline, compose window or full-screen card), the From
//! picker, recipient suggestions, the quit and overdue prompts, and the
//! undo-send toast's countdown tick. Colours, fonts, sizes and radii come
//! only from `crate::theme` (REQ-APP-01); every control has a role and a
//! label (REQ-PLT-05).

use crate::app::RunCommand;
use crate::areas::Slot;
use crate::compose::composer::{Composer, Field, SigState};
use crate::compose::engine::{PickerKind, QuitState};
use crate::compose::store::SendState;
use crate::compose::{addr, engine, mime, spell, ComposeArea, EngineRef};
use crate::theme::{Theme, RADIUS_CHIP, RADIUS_INPUT, RADIUS_POPOVER, SPACING};
use crate::views::main::model::{Placement, WindowModel};
use crate::views::main::MainView;
use accesskit::Role;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, ExternalPaths, Hsla, SharedString};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn h(t: &Theme, name: &str) -> Hsla {
    t.hsla(name)
}

fn label(t: &Theme, text: impl Into<SharedString>, token: &str, size: &str) -> gpui::Div {
    let f = t.font(size);
    div().font_family(f.family).font_weight(gpui::FontWeight(f.weight as f32)).text_size(px(f.size)).line_height(px(f.line)).text_color(h(t, token)).child(text.into())
}

thread_local! {
    static DRIVER: RefCell<Option<Rc<dyn Fn(&EngineRef)>>> = const { RefCell::new(None) };
    static TICKING: Cell<bool> = const { Cell::new(false) };
}

/// The app's async executor runs compose's provider calls: it is handed the
/// engine whenever jobs are queued and should run `compose::pump` on it
/// (the one place a later executor swap touches).
/// Shows the file picker and calls back with the chosen paths. The default
/// is the system open panel (`cx.prompt_for_paths`); tests replace it.
pub type FilePicker = Rc<dyn Fn(&mut gpui::Window, &mut Context<MainView>, Box<dyn FnOnce(Vec<std::path::PathBuf>, &mut MainView, &mut gpui::Window, &mut Context<MainView>)>)>;

thread_local! {
    static PICKER: std::cell::RefCell<Option<FilePicker>> = const { std::cell::RefCell::new(None) };
}

pub fn set_file_picker(f: FilePicker) {
    PICKER.with(|p| *p.borrow_mut() = Some(f));
}

/// Show the picker for `riffle.compose.attach` and attach what is chosen.
pub fn pick_files(window: &mut gpui::Window, cx: &mut Context<MainView>) {
    let done: Box<dyn FnOnce(Vec<std::path::PathBuf>, &mut MainView, &mut gpui::Window, &mut Context<MainView>)> = Box::new(|paths, v, w, cx| {
        if paths.is_empty() {
            return;
        }
        let arg = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n");
        v.run("riffle.compose.attach", Some(&arg), w, cx);
    });
    if let Some(p) = PICKER.with(|p| p.borrow().clone()) {
        return p(window, cx, done);
    }
    let rx = cx.prompt_for_paths(gpui::PathPromptOptions { files: true, directories: false, multiple: true, prompt: Some("Attach".into()) });
    cx.spawn_in(window, async move |this, cx| {
        if let Ok(Ok(Some(paths))) = rx.await {
            let _ = this.update_in(cx, |v, w, cx| done(paths, v, w, cx));
        }
    })
    .detach();
}

pub fn set_driver(f: Rc<dyn Fn(&EngineRef)>) {
    DRIVER.with(|d| *d.borrow_mut() = Some(f));
}

/// Hand queued provider calls to the driver.
pub fn kick(eng: &EngineRef) {
    if eng.borrow().jobs.is_empty() {
        return;
    }
    let d = DRIVER.with(|d| d.borrow().clone());
    if let Some(d) = d {
        d(eng);
    }
}

/// Keep `riffle.compose.tick` running while anything waits on time: a hold
/// counting down, an autosave due, a queued retry, a quit in progress.
fn schedule_tick(eng: &EngineRef, cx: &mut Context<MainView>) {
    let busy = {
        let e = eng.borrow();
        !e.sends.is_empty() || e.composers.values().any(|c| c.dirty()) || e.quit.is_some() || !e.recovered
    };
    if !busy || TICKING.with(|t| t.replace(true)) {
        return;
    }
    cx.spawn(async move |_this, cx| {
        cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
        TICKING.with(|t| t.set(false));
        cx.update(|app| app.dispatch_action(&RunCommand { id: "riffle.compose.tick".into(), arg: None }));
    })
    .detach();
}

pub fn render(area: &ComposeArea, slot: Slot, w: &WindowModel, cx: &mut Context<MainView>) -> Option<AnyElement> {
    let eng = crate::compose::engine(&w.shared);
    kick(&eng);
    let t = w.shared.borrow().theme();
    match slot {
        Slot::Compose => {
            schedule_tick(&eng, cx);
            let host = w.compose.as_ref()?;
            // A compose window drawn before any command ran: its Draft.id names the composer.
            let id = area.active().or_else(|| eng.borrow().hosts.get(&host.draft.id).copied())?;
            let e = eng.borrow();
            let c = e.get(id)?;
            Some(composer(&t, w, &e, c, cx))
        }
        Slot::Overlay => overlay(&t, &eng, cx),
        _ => None,
    }
}

fn button(t: &Theme, id: &'static str, text: &str, cmd: &'static str, arg: Option<String>, cx: &mut Context<MainView>) -> AnyElement {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Button)
        .aria_label(SharedString::from(text.to_string()))
        .px(px(SPACING[3]))
        .py(px(SPACING[1]))
        .rounded(px(RADIUS_CHIP))
        .bg(h(t, "bg.badge"))
        .child(label(t, text.to_string(), "text.primary", "font.ui"))
        .on_click(cx.listener(move |v, _, window, cx| v.run(cmd, arg.as_deref(), window, cx)))
        .into_any_element()
}

/// A quiet × that removes something (the frames draw no remove control,
/// so it stays tertiary until hovered).
fn remove_x(t: &Theme, id: &'static str, aria: &str, cmd: &'static str, arg: Option<String>, cx: &mut Context<MainView>) -> AnyElement {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Button)
        .aria_label(SharedString::from(aria.to_string()))
        .px(px(5.))
        .rounded(px(4.))
        .hover(|d| d.bg(h(t, "bg.row.hover")))
        .child(txt(t, "×", 13.0, 400.0, h(t, "text.tertiary")))
        .on_click(cx.listener(move |v, _, window, cx| v.run(cmd, arg.as_deref(), window, cx)))
        .into_any_element()
}

/// UI text at a size and weight (the design frames' sizes, D144).
fn txt(t: &Theme, text: impl Into<SharedString>, size: f32, weight: f32, color: Hsla) -> gpui::Div {
    let f = t.font("font.ui");
    div().font_family(f.family).font_weight(gpui::FontWeight(weight)).text_size(px(size)).line_height(px((size * 1.35).round())).text_color(color).child(text.into())
}

/// A header row of the compose-new-message frame: the field name in a 76 pt
/// column, the value after it, a hairline under it.
fn header_row(t: &Theme, name: &str, min_h: f32) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .min_h(px(min_h))
        .pt(px(6.))
        .pb(px(3.))
        .border_b_1()
        .border_color(h(t, "border.subtle"))
        .child(div().w(px(76.)).flex_none().child(txt(t, name.to_string(), 13.0, 400.0, h(t, "text.tertiary"))))
}

/// A token's chip text: the display name, else the address.
fn chip_text(tok: &addr::Token) -> String {
    match tok {
        addr::Token::Valid(a) => a.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| a.email.clone()),
        addr::Token::Invalid(s) => s.clone(),
    }
}

fn field_row(t: &Theme, c: &Composer, f: Field, editing: Option<&str>) -> AnyElement {
    let (id, name): (&'static str, &str) = match f {
        Field::To => ("compose-to", "To"),
        Field::Cc => ("compose-cc", "Cc"),
        Field::Bcc => ("compose-bcc", "Bcc"),
        Field::Subject => ("compose-subject", "Subject"),
    };
    let text = editing.map(str::to_string).unwrap_or_else(|| c.field_text(f).to_string());
    let focused = c.field == f && editing.is_some();
    let caret = || div().w(px(1.)).h(px(17.)).bg(h(t, "text.primary"));
    if f == Field::Subject {
        return header_row(t, name, 36.)
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::TextInput)
            .aria_label(name)
            .child(txt(t, text, 13.0, 600.0, h(t, "text.primary")))
            .when(focused, |d| d.child(caret()))
            .into_any_element();
    }
    let mut chips = div().flex().flex_wrap().items_center().gap(px(8.)).flex_1().min_w_0();
    // Recipient chips; an invalid one is red (REQ-CMP-26).
    for (i, tok) in addr::parse_list(&text).into_iter().enumerate() {
        let tid = SharedString::from(format!("{id}-token-{i}"));
        let sel = format!("{id}-token-{i}{}", if tok.is_valid() { "" } else { "-invalid" });
        chips = chips.child(
            div()
                .id(tid)
                .debug_selector(move || sel.clone())
                .role(Role::ListItem)
                .aria_label(SharedString::from(format!("{}{}", tok.text(), if tok.is_valid() { "" } else { ", invalid address" })))
                .px(px(8.))
                .py(px(3.))
                .rounded(px(12.))
                .bg(h(t, if tok.is_valid() { "bg.row.hover" } else { "bg.critical.tint" }))
                .child(txt(t, chip_text(&tok), 12.0, 400.0, h(t, if tok.is_valid() { "text.primary" } else { "critical.text" }))),
        );
    }
    if focused {
        chips = chips.child(caret());
    }
    header_row(t, name, if f == Field::To { 41. } else { 37. }).id(id).debug_selector(move || id.into()).role(Role::TextInput).aria_label(name).child(chips).into_any_element()
}

/// The compose window's title and draft status for the toolbar
/// ("New message" … "Draft saved 9:52", compose-new-message, D144).
pub fn window_title(w: &WindowModel) -> Option<(String, Option<String>)> {
    let host = w.compose.as_ref()?;
    let eng = crate::compose::engine(&w.shared);
    let e = eng.borrow();
    let id = e.hosts.get(&host.draft.id).copied()?;
    let c = e.get(id)?;
    let title = match c.kind {
        crate::compose::composer::Kind::New => "New message".to_string(),
        crate::compose::composer::Kind::Reply | crate::compose::composer::Kind::ReplyAll => {
            if c.subject.is_empty() { "Reply".into() } else { c.subject.clone() }
        }
        crate::compose::composer::Kind::Forward => {
            if c.subject.is_empty() { "Forward".into() } else { c.subject.clone() }
        }
    };
    let s = w.shared.borrow();
    Some((title, c.save_status(s.tz_offset_min)))
}

fn composer(t: &Theme, w: &WindowModel, e: &engine::ComposeEngine, c: &Composer, cx: &mut Context<MainView>) -> AnyElement {
    let host = w.compose.as_ref();
    let card = host.is_some_and(|h| h.placement == Placement::Card);
    let window = host.is_some_and(|h| h.placement == Placement::Window);
    let inline = host.is_some_and(|h| h.placement == Placement::Inline);
    // Inline, the header rows give way to one line while the body has focus
    // (compose-reply-inline, D145); they return for editing recipients.
    let rows = !inline || c.show_cc || c.show_bcc || host.is_some_and(|h| h.draft.focus == crate::state::compose::ComposeFocus::Recipients);
    let mono = t.font("font.mono").family;
    let keys = |cmd: &str| w.shared.borrow().keymap.shortcut_label(cmd);
    let acc = e.identities.account(&c.account);
    let colour = acc.map(|a| t.account_color(a.colour)).map(crate::theme::to_hsla).unwrap_or_else(|| h(t, "text.secondary"));
    let mut outer = div()
        .id("composer")
        .debug_selector(|| "composer".into())
        .role(Role::Form)
        .aria_label(if card { "Compose message, full-screen card" } else { "Compose message" })
        .flex()
        .flex_col()
        .on_drop(cx.listener(|v, paths: &ExternalPaths, window, cx| {
            let list: Vec<String> = paths.paths().iter().map(|p| p.to_string_lossy().into_owned()).collect();
            v.run("riffle.compose.attach", Some(&list.join("\n")), window, cx);
        }));
    outer = if window {
        // The compose window is the composer, edge to edge (compose-new-message).
        outer.size_full().bg(h(t, "bg.window"))
    } else if inline {
        // The reply card at the foot of the thread, ringed in the focus colour.
        outer.flex_none().rounded(px(8.)).bg(h(t, "bg.window")).border_1().border_color(t.accent_hsla(crate::theme::AccentRole::FocusRing)).overflow_hidden()
    } else {
        outer.rounded(px(RADIUS_POPOVER)).bg(h(t, "bg.raised")).border_1().border_color(h(t, "border.subtle")).overflow_hidden().when(card, |d| d.size_full())
    };
    let mut col = div().id("compose-scroll").flex().flex_col().px(px(if inline { 16. } else { 24. }));
    if window || card {
        col = col.flex_1().min_h_0().overflow_y_scroll();
    }
    // From: always visible, in the account colour (REQ-CMP-12).
    let from_text = match &c.from_name {
        Some(n) => format!("{n} <{}>", c.from),
        None => c.from.clone(),
    };
    if inline && !rows {
        let to = addr::parse_list(&c.to).first().map(chip_text).unwrap_or_default();
        let what = match c.kind {
            crate::compose::composer::Kind::Forward => "Forward",
            crate::compose::composer::Kind::ReplyAll => "Reply all to",
            _ => "Reply to",
        };
        let line = if to.is_empty() { format!("{what} · from {}", c.from) } else { format!("{what} {to} · from {}", c.from) };
        col = col.child(
            div()
                .id("compose-inline-header")
                .debug_selector(|| "compose-inline-header".into())
                .flex()
                .items_center()
                .gap(px(8.))
                .pt(px(12.))
                .child(crate::icons::icon("reply", 13.0, h(t, "text.tertiary")))
                .child(
                    // From stays in view (REQ-CMP-12): the address, and the
                    // picker on click.
                    div()
                        .id("compose-from")
                        .debug_selector(|| "compose-from".into())
                        .role(Role::ComboBox)
                        .aria_label(SharedString::from(format!("From {}, {}", c.from, acc.map(|a| a.label.clone()).unwrap_or_default())))
                        .flex_1()
                        .min_w_0()
                        .child(txt(t, line, 12.0, 400.0, h(t, "text.secondary")))
                        .on_click(cx.listener(|v, _, window, cx| v.run("riffle.compose.from", None, window, cx))),
                )
                .child(div().debug_selector(|| "compose-popout-hint".into()).font_family(mono).text_size(px(11.)).text_color(h(t, "text.tertiary")).child(format!("{} pop out", keys("riffle.compose.pop_out").unwrap_or_default()))),
        );
    }
    if rows {
    col = col.child(
        header_row(t, "From", 46.).child(
            div()
                .id("compose-from")
                .debug_selector(|| "compose-from".into())
                .role(Role::ComboBox)
                .aria_label(SharedString::from(format!("From {from_text}, {}", acc.map(|a| a.label.clone()).unwrap_or_default())))
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(26.))
                .px(px(9.))
                .rounded(px(6.))
                .bg(h(t, "bg.row.hover"))
                .child(div().size(px(8.)).rounded_full().bg(colour))
                .child(txt(t, from_text, 13.0, 400.0, h(t, "text.primary")))
                .child(crate::icons::icon("chevrons-up-down", 12.0, h(t, "text.tertiary")))
                .on_click(cx.listener(|v, _, window, cx| v.run("riffle.compose.from", None, window, cx))),
        ),
    );
    let editing = host.map(|h| h.draft.recipients.text.as_str());
    col = col.child(field_row(t, c, Field::To, (c.field == Field::To).then_some(editing).flatten()));
    let cc = c.show_cc || !c.cc.is_empty();
    let bcc = c.show_bcc || !c.bcc.is_empty();
    if cc {
        col = col.child(field_row(t, c, Field::Cc, (c.field == Field::Cc).then_some(editing).flatten()));
    }
    if bcc {
        col = col.child(field_row(t, c, Field::Bcc, (c.field == Field::Bcc).then_some(editing).flatten()));
    }
    if !cc || !bcc {
        // The hidden fields, and the keys that show them (the frame's Cc row).
        let mut hints = vec![];
        if !cc {
            hints.push(format!("{} add Cc", keys("riffle.compose.cc").unwrap_or_default()));
        }
        if !bcc {
            hints.push(format!("{} add Bcc", keys("riffle.compose.bcc").unwrap_or_default()));
        }
        col = col.child(header_row(t, if cc { "Bcc" } else { "Cc" }, 37.).debug_selector(|| "compose-cc-hint".into()).child(txt(t, hints.join(" · "), 12.0, 400.0, h(t, "text.tertiary"))));
    }
    col = col.child(field_row(t, c, Field::Subject, (c.field == Field::Subject).then_some(editing).flatten()));
    }
    // Suggestions or the From picker.
    if let Some(p) = e.picker.as_ref().filter(|p| p.composer == c.id) {
        let items: Vec<(String, Option<usize>)> = match p.kind {
            PickerKind::From => e.identities.picker().into_iter().map(|(a, al)| (format!("{}  ·  {}", al.email, e.identities.account(&a).map(|x| x.label.clone()).unwrap_or_default()), e.identities.account(&a).map(|x| x.colour))).collect(),
            PickerKind::Recipients => {
                let typed = c.field_text(c.field).rsplit([',', ';']).next().unwrap_or("").trim().to_string();
                let book = e.contacts(&w.shared.borrow().mailbox);
                book.suggest(&typed, 8)
                    .into_iter()
                    .map(|k| (addr::display(&k.address), k.account().and_then(|a| e.identities.account(a)).map(|x| x.colour)))
                    .collect()
            }
        };
        let mut list = div().id("compose-picker").debug_selector(|| "compose-picker".into()).role(Role::ListBox).aria_label(if p.kind == PickerKind::From { "From addresses" } else { "Suggestions" }).mt(px(4.)).p(px(4.)).bg(h(t, "bg.raised")).rounded(px(RADIUS_POPOVER)).border_1().border_color(h(t, "border.subtle"));
        for (i, (text, col_i)) in items.into_iter().enumerate() {
            let sel = i == p.index;
            let dot = col_i.map(|n| crate::theme::to_hsla(t.account_color(n))).unwrap_or_else(|| h(t, "text.secondary"));
            list = list.child(
                div()
                    .id(SharedString::from(format!("picker-{i}")))
                    .role(Role::ListBoxOption)
                    .aria_label(SharedString::from(text.clone()))
                    .flex()
                    .items_center()
                    .gap(px(SPACING[2]))
                    .h(px(28.))
                    .px(px(SPACING[2]))
                    .rounded(px(5.))
                    .when(sel, |d| d.bg(h(t, "bg.row.hover")))
                    .child(div().size(px(8.)).rounded_full().bg(dot))
                    .child(txt(t, text, 13.0, 400.0, h(t, "text.primary"))),
            );
        }
        col = col.child(list);
    }
    for (i, warn) in c.warnings.iter().enumerate() {
        col = col.child(div().id(SharedString::from(format!("compose-warning-{i}"))).role(Role::Alert).aria_label(SharedString::from(warn.clone())).mt(px(8.)).p(px(SPACING[2])).rounded(px(RADIUS_INPUT)).bg(h(t, "bg.warning.tint")).child(label(t, warn.clone(), "warning.text", "font.ui")));
    }
    if let Some(conf) = &c.conflict {
        col = col.child(
            div()
                .id("compose-conflict")
                .debug_selector(|| "compose-conflict".into())
                .role(Role::Alert)
                .aria_label("This draft was changed on another device")
                .flex()
                .gap(px(SPACING[2]))
                .mt(px(8.))
                .p(px(SPACING[2]))
                .bg(h(t, "bg.warning.tint"))
                .child(label(t, format!("Changed on another device: “{}”", conf.other_body.lines().next().unwrap_or("")), "text.primary", "font.ui"))
                .child(button(t, "conflict-keep", "Keep this", "riffle.compose.keep_this", None, cx))
                .child(button(t, "conflict-other", "Use other", "riffle.compose.use_other", None, cx)),
        );
    }
    // Body, or the preview of the exact HTML that will be sent (REQ-CMP-18).
    if c.preview {
        let html = if c.plain_only { mime::plain_part(c) } else { mime::html_part(c) };
        col = col.child(div().id("compose-preview").debug_selector(|| "compose-preview".into()).role(Role::Document).aria_label("Preview of the message as sent").pt(px(20.)).child(label(t, html, "text.primary", "font.reader.body")));
    } else {
        let body = host.map(|h| h.draft.body.text.clone()).unwrap_or_else(|| c.body.clone());
        let misspelt = spell::check(crate::platform::spelling::current().as_ref(), &body, e.settings.spellcheck && w.spellcheck);
        let mut b = div().id("compose-body").debug_selector(|| "compose-body".into()).role(Role::MultilineTextInput).aria_label("Message body").pt(px(if inline && !rows { 10. } else { 20. })).pb(px(14.)).min_h(px(if inline { 24. } else { 120. })).child(txt(t, body.clone(), 14.0, 400.0, h(t, "text.primary")).line_height(px(22.)));
        for (i, m) in misspelt.into_iter().enumerate() {
            let word = body[m.range.clone()].to_string();
            let sel = format!("spelling-{word}");
            let mut u = div()
                .id(SharedString::from(format!("spelling-{i}")))
                .debug_selector(move || sel.clone())
                .role(Role::Mark)
                .aria_label(SharedString::from(format!("Misspelt: {word}")))
                .flex()
                .gap(px(SPACING[1]))
                .border_b_1()
                .border_color(h(t, "critical.text"))
                .child(label(t, word.clone(), "critical.text", "font.ui"));
            for s in m.suggestions.iter().take(5) {
                let arg = format!("{}:{}:{s}", m.range.start, m.range.end);
                u = u.child(
                    div()
                        .id(SharedString::from(format!("spelling-{i}-{s}")))
                        .role(Role::MenuItem)
                        .aria_label(SharedString::from(format!("Replace with {s}")))
                        .child(label(t, s.clone(), "text.secondary", "font.footer"))
                        .on_click(cx.listener(move |v, _, window, cx| v.run("riffle.compose.spelling", Some(&arg), window, cx))),
                );
            }
            b = b.child(u);
        }
        col = col.child(b);
    }
    // Signature block (05 D3): read-only, removable, convertible. Its
    // caption names where it came from (the frame's "Signature · Deverge (from Gmail)").
    if let (SigState::Block, Some(sig)) = (c.sig, c.live_signature()) {
        let from = acc.map(|a| a.label.clone()).unwrap_or_default();
        col = col.child(
            div()
                .id("compose-signature")
                .debug_selector(|| "compose-signature".into())
                .role(Role::Group)
                .aria_label("Signature")
                .flex()
                .items_start()
                .pt(px(12.))
                .border_t_1()
                .border_color(h(t, "border.subtle"))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(div().debug_selector(|| "compose-signature-caption".into()).child(txt(t, format!("Signature · {from} (from Gmail)"), 11.0, 400.0, h(t, "text.tertiary"))))
                        .child(txt(t, crate::compose::signature::html_to_text(sig), 13.0, 400.0, h(t, "text.secondary")).line_height(px(20.))),
                )
                .child(remove_x(t, "signature-remove", "Remove signature", "riffle.signature.remove", None, cx)),
        );
    }
    if let Some(q) = c.live_quote() {
        let text = if q.expanded { q.text.clone() } else { "•••".into() };
        col = col.child(div().id("quote").debug_selector(|| "quote".into()).role(Role::Button).aria_label(if q.expanded { "Quoted text, expanded" } else { "Quoted text, collapsed" }).pt(px(8.)).child(label(t, text, "text.secondary", "font.ui")));
    }
    // Attachments, each removable (REQ-CMP-08), and the running size (REQ-CMP-23).
    let files: Vec<_> = c.attachments.iter().filter(|a| a.inline_cid.is_none()).collect();
    if !files.is_empty() {
        let mut row = div().id("compose-attachments").role(Role::List).aria_label("Attachments").flex().flex_wrap().gap(px(SPACING[2])).pt(px(14.));
        for (i, a) in files.iter().enumerate() {
            let sel = format!("attachment-{}", a.name);
            row = row.child(
                div()
                    .id(SharedString::from(format!("attachment-{i}")))
                    .debug_selector(move || sel.clone())
                    .role(Role::ListItem)
                    .aria_label(SharedString::from(a.name.clone()))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(28.))
                    .pl(px(10.))
                    .pr(px(4.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(h(t, "border.subtle"))
                    .child(crate::icons::icon("paperclip", 13.0, h(t, "text.secondary")))
                    .child(txt(t, a.name.clone(), 12.0, 400.0, h(t, "text.primary")))
                    .child(txt(t, riffle_mime::raw::size_label(a.bytes.len()), 11.0, 400.0, h(t, "text.tertiary")))
                    .child(remove_x(t, "attachment-remove", &format!("Remove {}", a.name), "riffle.compose.remove_attachment", Some(i.to_string()), cx)),
            );
        }
        col = col.child(row);
    }
    let size = c.encoded_attachment_bytes();
    if size > 0 {
        let over = size > engine::GMAIL_LIMIT;
        col = col.child(div().id("compose-size").debug_selector(|| "compose-size".into()).role(Role::Status).aria_label(SharedString::from(engine::size_line(size))).pt(px(6.)).child(label(t, engine::size_line(size), if over { "critical.text" } else { "text.secondary" }, "font.footer")));
    }
    if c.plain_only {
        col = col.child(div().pt(px(6.)).child(label(t, "Plain text only", "text.secondary", "font.footer")));
    }
    col = col.child(div().h(px(if inline { 4. } else { 16. })).flex_none());
    // The action bar: Send with its keys, the working shortcuts, and the
    // undo-send window at the right (the frame's bottom bar, D144).
    let hint = |id: &'static str, k: Option<String>, what: &'static str, cmd: &'static str, cx: &mut Context<MainView>| {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Button)
            .aria_label(what)
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().font_family(mono).text_size(px(10.)).text_color(h(t, "text.tertiary")).child(k.unwrap_or_default()))
            .child(txt(t, what, 12.0, 400.0, h(t, "text.secondary")))
            .on_click(cx.listener(move |v, _, window, cx| v.run(cmd, None, window, cx)))
    };
    if inline {
        // The reply card's bar: Send, then its keys in one mono line.
        let k = |cmd: &str, what: &str| keys(cmd).map(|k| format!("{k} {what}"));
        let line = [Some("Esc close".to_string()), k("riffle.compose.attach", "attach"), k("riffle.send_and_done", "send + done")].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let bar = div()
            .debug_selector(|| "compose-actions".into())
            .flex_none()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(16.))
            .pb(px(14.))
            .child(
                div()
                    .id("compose-send")
                    .debug_selector(|| "compose-send".into())
                    .role(Role::Button)
                    .aria_label("Send")
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(26.))
                    .px(px(12.))
                    .rounded(px(5.))
                    .bg(t.accent_hsla(crate::theme::AccentRole::DefaultButton))
                    .child(txt(t, "Send", 12.0, 600.0, h(t, "accent.on")))
                    .child(div().font_family(mono).text_size(px(10.)).text_color(h(t, "accent.on")).opacity(0.8).child(keys("riffle.send").unwrap_or_default()))
                    .on_click(cx.listener(|v, _, window, cx| v.run("riffle.send", None, window, cx))),
            )
            .child(div().debug_selector(|| "compose-inline-hints".into()).font_family(mono).text_size(px(11.)).text_color(h(t, "text.tertiary")).child(line));
        return outer.child(col).child(bar).into_any_element();
    }
    let bar = div()
        .debug_selector(|| "compose-actions".into())
        .flex_none()
        .flex()
        .items_center()
        .gap(px(14.))
        .h(px(54.))
        .px(px(24.))
        .border_t_1()
        .border_color(h(t, "border.subtle"))
        .child(
            div()
                .id("compose-send")
                .debug_selector(|| "compose-send".into())
                .role(Role::Button)
                .aria_label("Send")
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(30.))
                .px(px(14.))
                .rounded(px(6.))
                .bg(t.accent_hsla(crate::theme::AccentRole::DefaultButton))
                .child(txt(t, "Send", 13.0, 600.0, h(t, "accent.on")))
                .child(div().font_family(mono).text_size(px(10.)).text_color(h(t, "accent.on")).opacity(0.8).child(keys("riffle.send").unwrap_or_default()))
                .on_click(cx.listener(|v, _, window, cx| v.run("riffle.send", None, window, cx))),
        )
        .child(hint("compose-hint-attach", keys("riffle.compose.attach"), "Attach", "riffle.compose.attach", cx))
        .child(hint("compose-hint-preview", keys("riffle.compose.preview"), "Preview", "riffle.compose.preview", cx))
        .child(div().flex_1())
        .child(div().debug_selector(|| "compose-undo".into()).child(txt(t, format!("Undo send: {} s", e.settings.undo_secs), 12.0, 400.0, h(t, "text.tertiary"))));
    outer.child(col).child(bar).into_any_element()
}

fn overlay(t: &Theme, eng: &EngineRef, cx: &mut Context<MainView>) -> Option<AnyElement> {
    let e = eng.borrow();
    if e.quit == Some(QuitState::Asking) {
        let n = e.held_keys().len();
        let sheet = div()
            .id("quit-sheet")
            .debug_selector(|| "quit-sheet".into())
            .role(Role::AlertDialog)
            .aria_label("A message is waiting to send")
            .flex()
            .flex_col()
            .gap(px(SPACING[3]))
            .p(px(SPACING[4]))
            .rounded(px(RADIUS_POPOVER))
            .bg(h(t, "bg.raised"))
            .border_1()
            .border_color(h(t, "border.subtle"))
            .child(label(t, format!("{n} message{} waiting to send.", if n == 1 { " is" } else { "s are" }), "text.primary", "font.ui"))
            .child(
                div()
                    .flex()
                    .gap(px(SPACING[2]))
                    .child(button(t, "quit-cancel", "Cancel", "riffle.quit.cancel", None, cx))
                    .child(button(t, "quit-later", "Quit and Send at Next Launch", "riffle.quit.later", None, cx))
                    .child(button(t, "quit-send-now", "Send Now and Quit", "riffle.quit.send_now", None, cx)),
            );
        return Some(sheet.into_any_element());
    }
    let overdue: Vec<(String, String)> = e.sends.iter().filter(|s| s.state == SendState::Overdue).map(|s| (s.key.clone(), s.snapshot.subject.clone())).collect();
    if let Some((key, subject)) = overdue.into_iter().next() {
        let sheet = div()
            .id("overdue-sheet")
            .debug_selector(|| "overdue-sheet".into())
            .role(Role::AlertDialog)
            .aria_label("A message was not sent on time")
            .flex()
            .flex_col()
            .gap(px(SPACING[3]))
            .p(px(SPACING[4]))
            .rounded(px(RADIUS_POPOVER))
            .bg(h(t, "bg.raised"))
            .child(label(t, format!("“{subject}” was due to send more than 15 minutes ago and has not been sent."), "text.primary", "font.ui"))
            .child(
                div()
                    .flex()
                    .gap(px(SPACING[2]))
                    .child(button(t, "overdue-discard", "Discard", "riffle.outbox.discard", Some(key.clone()), cx))
                    .child(button(t, "overdue-edit", "Edit", "riffle.outbox.edit", Some(key.clone()), cx))
                    .child(button(t, "overdue-send", "Send now", "riffle.outbox.send_now", Some(key), cx)),
            );
        return Some(sheet.into_any_element());
    }
    None
}
