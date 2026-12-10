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

fn field_row(t: &Theme, c: &Composer, f: Field, editing: Option<&str>) -> AnyElement {
    let (id, name): (&'static str, &str) = match f {
        Field::To => ("compose-to", "To"),
        Field::Cc => ("compose-cc", "Cc"),
        Field::Bcc => ("compose-bcc", "Bcc"),
        Field::Subject => ("compose-subject", "Subject"),
    };
    let text = editing.map(str::to_string).unwrap_or_else(|| c.field_text(f).to_string());
    let mut row = div().id(id).debug_selector(move || id.into()).role(Role::TextInput).aria_label(name).flex().gap(px(SPACING[2])).child(label(t, format!("{name}:"), "text.secondary", "font.ui"));
    if f == Field::Subject {
        return row.child(label(t, text, "text.primary", "font.ui")).into_any_element();
    }
    // Recipient tokens; an invalid one is red (REQ-CMP-26).
    for (i, tok) in addr::parse_list(&text).into_iter().enumerate() {
        let token = if tok.is_valid() { "text.primary" } else { "critical.text" };
        let tid = SharedString::from(format!("{id}-token-{i}"));
        let sel = format!("{id}-token-{i}{}", if tok.is_valid() { "" } else { "-invalid" });
        row = row.child(
            div()
                .id(tid)
                .debug_selector(move || sel.clone())
                .role(Role::ListItem)
                .aria_label(SharedString::from(format!("{}{}", tok.text(), if tok.is_valid() { "" } else { ", invalid address" })))
                .px(px(SPACING[1]))
                .rounded(px(RADIUS_CHIP))
                .bg(h(t, if tok.is_valid() { "bg.badge" } else { "bg.critical.tint" }))
                .child(label(t, tok.text(), token, "font.ui")),
        );
    }
    row.into_any_element()
}

fn composer(t: &Theme, w: &WindowModel, e: &engine::ComposeEngine, c: &Composer, cx: &mut Context<MainView>) -> AnyElement {
    let host = w.compose.as_ref();
    let card = host.is_some_and(|h| h.placement == Placement::Card);
    let acc = e.identities.account(&c.account);
    let colour = acc.map(|a| t.account_color(a.colour)).map(crate::theme::to_hsla).unwrap_or_else(|| h(t, "text.secondary"));
    let mut col = div()
        .id("composer")
        .debug_selector(|| "composer".into())
        .role(Role::Form)
        .aria_label(if card { "Compose message, full-screen card" } else { "Compose message" })
        .flex()
        .flex_col()
        .gap(px(SPACING[2]))
        .p(px(SPACING[4]))
        .rounded(px(RADIUS_POPOVER))
        .bg(h(t, "bg.raised"))
        .border_1()
        .border_color(h(t, "border.subtle"))
        .on_drop(cx.listener(|v, paths: &ExternalPaths, window, cx| {
            let list: Vec<String> = paths.paths().iter().map(|p| p.to_string_lossy().into_owned()).collect();
            v.run("riffle.compose.attach", Some(&list.join("\n")), window, cx);
        }));
    // From: always visible, in the account colour (REQ-CMP-12).
    let from_text = match &c.from_name {
        Some(n) => format!("{n} <{}>", c.from),
        None => c.from.clone(),
    };
    col = col.child(
        div()
            .id("compose-from")
            .debug_selector(|| "compose-from".into())
            .role(Role::ComboBox)
            .aria_label(SharedString::from(format!("From {from_text}, {}", acc.map(|a| a.label.clone()).unwrap_or_default())))
            .flex()
            .gap(px(SPACING[2]))
            .child(label(t, "From:", "text.secondary", "font.ui"))
            .child(div().w(px(SPACING[2])).h(px(SPACING[2])).rounded(px(RADIUS_CHIP)).bg(colour))
            .child(label(t, from_text, "text.primary", "font.ui"))
            .on_click(cx.listener(|v, _, window, cx| v.run("riffle.compose.from", None, window, cx))),
    );
    let editing = host.map(|h| h.draft.recipients.text.as_str());
    col = col.child(field_row(t, c, Field::To, (c.field == Field::To).then_some(editing).flatten()));
    if c.show_cc || !c.cc.is_empty() {
        col = col.child(field_row(t, c, Field::Cc, (c.field == Field::Cc).then_some(editing).flatten()));
    }
    if c.show_bcc || !c.bcc.is_empty() {
        col = col.child(field_row(t, c, Field::Bcc, (c.field == Field::Bcc).then_some(editing).flatten()));
    }
    col = col.child(field_row(t, c, Field::Subject, (c.field == Field::Subject).then_some(editing).flatten()));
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
        let mut list = div().id("compose-picker").debug_selector(|| "compose-picker".into()).role(Role::ListBox).aria_label(if p.kind == PickerKind::From { "From addresses" } else { "Suggestions" }).bg(h(t, "bg.raised")).rounded(px(RADIUS_POPOVER)).border_1().border_color(h(t, "border.subtle"));
        for (i, (text, col_i)) in items.into_iter().enumerate() {
            let sel = i == p.index;
            let dot = col_i.map(|n| crate::theme::to_hsla(t.account_color(n))).unwrap_or_else(|| h(t, "text.secondary"));
            list = list.child(
                div()
                    .id(SharedString::from(format!("picker-{i}")))
                    .role(Role::ListBoxOption)
                    .aria_label(SharedString::from(text.clone()))
                    .flex()
                    .gap(px(SPACING[2]))
                    .px(px(SPACING[2]))
                    .when(sel, |d| d.bg(t.row_selected(true)))
                    .child(div().w(px(SPACING[2])).h(px(SPACING[2])).rounded(px(RADIUS_CHIP)).bg(dot))
                    .child(label(t, text, "text.primary", "font.ui")),
            );
        }
        col = col.child(list);
    }
    for (i, warn) in c.warnings.iter().enumerate() {
        col = col.child(div().id(SharedString::from(format!("compose-warning-{i}"))).role(Role::Alert).aria_label(SharedString::from(warn.clone())).p(px(SPACING[2])).rounded(px(RADIUS_INPUT)).bg(h(t, "bg.warning.tint")).child(label(t, warn.clone(), "warning.text", "font.ui")));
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
        col = col.child(div().id("compose-preview").debug_selector(|| "compose-preview".into()).role(Role::Document).aria_label("Preview of the message as sent").child(label(t, html, "text.primary", "font.reader.body")));
    } else {
        let body = host.map(|h| h.draft.body.text.clone()).unwrap_or_else(|| c.body.clone());
        let misspelt = spell::check(crate::platform::spelling::current().as_ref(), &body, e.settings.spellcheck && w.spellcheck);
        let mut b = div().id("compose-body").debug_selector(|| "compose-body".into()).role(Role::MultilineTextInput).aria_label("Message body").min_h(px(120.)).child(label(t, body.clone(), "text.primary", "font.reader.body"));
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
    // Signature block (05 D3): read-only, removable, convertible.
    if let (SigState::Block, Some(sig)) = (c.sig, c.live_signature()) {
        col = col.child(
            div()
                .id("compose-signature")
                .debug_selector(|| "compose-signature".into())
                .role(Role::Group)
                .aria_label("Signature")
                .flex()
                .justify_between()
                .child(label(t, crate::compose::signature::html_to_text(sig), "text.secondary", "font.ui"))
                .child(button(t, "signature-remove", "×", "riffle.signature.remove", None, cx)),
        );
    }
    if let Some(q) = c.live_quote() {
        let text = if q.expanded { q.text.clone() } else { "•••".into() };
        col = col.child(div().id("quote").debug_selector(|| "quote".into()).role(Role::Button).aria_label(if q.expanded { "Quoted text, expanded" } else { "Quoted text, collapsed" }).child(label(t, text, "text.secondary", "font.ui")));
    }
    // Attachments, each removable (REQ-CMP-08), and the running size (REQ-CMP-23).
    let files: Vec<_> = c.attachments.iter().filter(|a| a.inline_cid.is_none()).collect();
    if !files.is_empty() {
        let mut row = div().id("compose-attachments").role(Role::List).aria_label("Attachments").flex().flex_wrap().gap(px(SPACING[2]));
        for (i, a) in files.iter().enumerate() {
            let sel = format!("attachment-{}", a.name);
            row = row.child(
                div()
                    .id(SharedString::from(format!("attachment-{i}")))
                    .debug_selector(move || sel.clone())
                    .role(Role::ListItem)
                    .aria_label(SharedString::from(a.name.clone()))
                    .flex()
                    .gap(px(SPACING[1]))
                    .px(px(SPACING[2]))
                    .rounded(px(RADIUS_CHIP))
                    .bg(h(t, "bg.badge"))
                    .child(label(t, a.name.clone(), "text.primary", "font.ui"))
                    .child(button(t, "attachment-remove", "×", "riffle.compose.remove_attachment", Some(i.to_string()), cx)),
            );
        }
        col = col.child(row);
    }
    let size = c.encoded_attachment_bytes();
    if size > 0 {
        let over = size > engine::GMAIL_LIMIT;
        col = col.child(div().id("compose-size").debug_selector(|| "compose-size".into()).role(Role::Status).aria_label(SharedString::from(engine::size_line(size))).child(label(t, engine::size_line(size), if over { "critical.text" } else { "text.secondary" }, "font.footer")));
    }
    if c.plain_only {
        col = col.child(label(t, "Plain text only", "text.secondary", "font.footer"));
    }
    col.into_any_element()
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
