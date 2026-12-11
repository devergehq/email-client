//! Attachments (ATT, 06): metadata at sync, the encrypted cache, downloads,
//! the attachment strip and its commands, hand-offs (Quick Look, open, save,
//! copy, reveal, drag), risk levels, cloud links and `winmail.dat`.
//! Logic without GPUI lives here; drawing lives in `crate::views::attachments`.
//! Owned by the attachments area worker: the shell does not edit this module.

pub mod cache;
pub mod cloud;
pub mod desktop;
pub mod download;
pub mod handoff;
pub mod meta;
pub mod names;
pub mod preview;
pub mod risk;
pub mod tnef;

use crate::areas::{with_area, Area, Slot};
use crate::menus::model::MenuState;
use crate::state::compose::Draft;
use crate::views::main::model::{Pane, Request, WindowModel};
use crate::views::main::MainView;
use cache::Cache;
use gpui::{AnyElement, Context};
use handoff::{Handoff, Opened};
use riffle_store::attachments::AttachmentRecord;
use std::path::PathBuf;

/// What the area needs from the app: the cache (store) and the hand-off
/// machinery. Absent until the app wires them (fixture windows have none).
pub struct Services {
    pub cache: Cache,
    pub handoff: Handoff,
}

/// The attachment strip of the message open in the reader.
#[derive(Clone, Debug, Default)]
pub struct Strip {
    /// The message's HTML body, for the inline rule (REQ-ATT-05).
    pub html: String,
    pub records: Vec<AttachmentRecord>,
    /// The focused chip; `None` while focus is in the body.
    pub focused: Option<usize>,
    /// Risk raise for this message (REQ-ATT-38).
    pub dmarc_failed: bool,
    pub in_screener: bool,
}

impl Strip {
    /// The chips shown, in order.
    pub fn chips(&self) -> Vec<&AttachmentRecord> {
        meta::strip(&self.records, &self.html)
    }
    /// Cloud chips from the body's file-share links (REQ-ATT-20).
    pub fn cloud(&self) -> Vec<cloud::CloudLink> {
        cloud::from_html(&self.html)
    }
    pub fn focused_record(&self) -> Option<&AttachmentRecord> {
        self.focused.and_then(|i| self.chips().get(i).copied())
    }
    /// The chip's risk, with its reasons (base assessment raised for the message).
    pub fn assessment(&self, r: &AttachmentRecord) -> risk::Assessment {
        let mut base = risk::assess(&r.filename, &r.declared_type, None);
        if r.risk == riffle_store::attachments::Risk::Dangerous && base.level != riffle_store::attachments::Risk::Dangerous {
            base.level = r.risk;
        }
        risk::raised(&base, self.dmarc_failed, self.in_screener)
    }
}

/// An action waiting for the user to confirm opening a dangerous file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confirm {
    pub text: String,
    pub record: String,
    pub app: Option<String>,
}

/// Where files were dropped (REQ-ATT-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropTarget {
    Compose,
    List,
    Reader,
}

#[derive(Default)]
pub struct AttachmentsArea {
    pub services: Option<Services>,
    pub strip: Strip,
    pub confirm: Option<Confirm>,
    /// Attachments whose bytes must be fetched before the command can run.
    pub downloads: Vec<String>,
    pub now_ms: i64,
    /// Save As… asked for a save panel: (attachment id, default folder).
    pub save_panel: Option<(String, PathBuf)>,
}

impl AttachmentsArea {
    /// A window's area, with the cache and hand-off when the store is open.
    pub fn new() -> Self {
        AttachmentsArea { services: crate::storage::installed().and_then(|s| s.services()), ..Default::default() }
    }

    /// Show a message's attachments (the reader calls this when it opens a message).
    pub fn show(&mut self, records: Vec<AttachmentRecord>, html: String) {
        if records.first().map(|r| &r.message) != self.strip.records.first().map(|r| &r.message) {
            self.strip.focused = None;
        }
        self.strip.records = records.into_iter().filter(|r| r.disposition != riffle_store::attachments::Disposition::CloudLink).collect();
        self.strip.html = html;
    }

    /// Load the strip for the focused thread's newest message from the store,
    /// when nothing was shown for it yet.
    fn load(&mut self, w: &WindowModel) {
        let Some(t) = w.focused_thread() else { return };
        let msg = {
            let s = w.shared.borrow();
            s.mailbox.thread(&t).and_then(|th| Some((th.account_id.clone(), th.messages.last()?.clone())))
        };
        let (Some((account, message)), Some(s)) = (msg, self.services.as_ref()) else { return };
        if self.strip.records.first().is_some_and(|r| r.message == message) {
            return;
        }
        if let Ok(records) = s.cache.store.attachments_for_message(&account, &message) {
            let html = std::mem::take(&mut self.strip.html);
            self.show(records, html);
        }
    }

    /// Open a cloud chip's URL in the default browser.
    pub fn open_cloud(&self, url: &str) {
        if let Some(s) = self.services.as_ref() {
            s.handoff.desktop.open_url(url);
        }
    }

    fn bytes(&mut self, id: &str) -> Option<(AttachmentRecord, Vec<u8>)> {
        let now = self.now_ms;
        let mut r = self.strip.records.iter().find(|r| r.id == id)?.clone();
        let s = self.services.as_ref()?;
        match s.cache.get(&mut r, now).ok().flatten() {
            Some(b) => Some((r, b.to_vec())),
            None => {
                if !self.downloads.contains(&r.id) {
                    self.downloads.push(r.id.clone());
                }
                None
            }
        }
    }

    fn focused_id(&self) -> Option<String> {
        self.strip.focused_record().map(|r| r.id.clone())
    }

    fn open(&mut self, w: &mut WindowModel, id: &str, app: Option<&str>, confirmed: bool) {
        let Some((r, b)) = self.bytes(id) else {
            w.toast = Some("Downloading…".into());
            return;
        };
        let a = self.strip.assessment(&r);
        let Some(s) = self.services.as_mut() else { return };
        let res = match app {
            Some(app) => s.handoff.open_with(&r, &b, &a, app, confirmed),
            None => s.handoff.open(&r, &b, &a, confirmed),
        };
        match res {
            Ok(Opened::NeedsConfirm(text)) => self.confirm = Some(Confirm { text, record: r.id.clone(), app: app.map(str::to_string) }),
            Ok(Opened::Preview) => w.toast = Some(format!("Previewing {} in Riffle", r.filename)),
            Ok(Opened::Opened(_)) => {}
            Err(e) => w.toast = Some(format!("Could not open {}: {e}", r.filename)),
        }
    }

    fn quick_look(&mut self, w: &mut WindowModel, start: usize) {
        if let Some(s) = self.services.as_mut() {
            if s.handoff.quick_look.is_some() {
                // The same command again closes the panel; focus returns to the chip.
                if let Ok(Some(id)) = s.handoff.close_quick_look() {
                    self.strip.focused = self.strip.chips().iter().position(|r| r.id == id);
                    w.focus = Pane::Reader;
                }
                return;
            }
        }
        let ids: Vec<String> = self.strip.chips().iter().map(|r| r.id.clone()).collect();
        let items: Vec<(AttachmentRecord, Vec<u8>)> = ids.iter().filter_map(|id| self.bytes(id)).collect();
        if items.len() < ids.len() {
            w.toast = Some("Downloading…".into());
            return;
        }
        if let Some(s) = self.services.as_mut() {
            let _ = s.handoff.quick_look(&items, start);
        }
    }

    /// The Quick Look panel closed by its own control.
    pub fn quick_look_closed(&mut self, w: &mut WindowModel) {
        if let Some(s) = self.services.as_mut() {
            if let Ok(Some(id)) = s.handoff.close_quick_look() {
                self.strip.focused = self.strip.chips().iter().position(|r| r.id == id);
                w.focus = Pane::Reader;
            }
        }
    }

    pub fn can_reveal(&self) -> bool {
        match (self.focused_id(), self.services.as_ref()) {
            (Some(id), Some(s)) => s.handoff.can_reveal(&id),
            _ => false,
        }
    }
}

/// Files dropped on a window (REQ-ATT-07): onto a composer they attach;
/// onto the list or the reader they open a new compose window with them.
/// Folders are refused with an offer to zip them.
pub fn drop_files(w: &mut WindowModel, target: DropTarget, paths: &[PathBuf]) -> usize {
    let (dirs, files): (Vec<&PathBuf>, Vec<&PathBuf>) = paths.iter().partition(|p| p.is_dir());
    if !dirs.is_empty() {
        w.toast = Some(format!("Folders can't be attached. Zip “{}” first?", dirs[0].file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
    }
    let names: Vec<String> = files.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    if names.is_empty() {
        return 0;
    }
    match (target, w.compose.as_mut()) {
        (DropTarget::Compose, Some(c)) => c.draft.attachments.extend(names.iter().cloned()),
        _ => {
            let account = w
                .focused_thread()
                .and_then(|t| w.shared.borrow().mailbox.thread(&t).map(|th| th.account_id.clone()))
                .or_else(|| w.filter.first().cloned())
                .or_else(|| w.shared.borrow().mailbox.accounts.first().map(|a| a.id().clone()));
            let Some(account) = account else { return 0 };
            let mut d = Draft::new(account, None);
            d.attachments = names.clone();
            w.requests.push(Request::OpenCompose(Box::new(d)));
        }
    }
    names.len()
}

/// Run a closure on the window's attachments area.
pub fn area<R>(w: &mut WindowModel, f: impl FnOnce(&mut AttachmentsArea, &mut WindowModel) -> R) -> Option<R> {
    with_area::<AttachmentsArea, _>(w, f)
}

impl Area for AttachmentsArea {
    fn name(&self) -> &'static str {
        "attachments"
    }

    fn run(&mut self, w: &mut WindowModel, cmd: &str, arg: Option<&str>) -> bool {
        let n = self.strip.chips().len();
        if self.confirm.is_some() {
            // The confirmation is modal: Escape cancels; only its button confirms.
            match cmd {
                "riffle.attachment.leave" | "riffle.attachment.cancel" | "dialog.cancel" => {
                    self.confirm = None;
                    return true;
                }
                "riffle.attachment.confirm" => {}
                c if c.starts_with("riffle.attachment.") => return true,
                _ => {}
            }
        }
        match cmd {
            "riffle.attachment.focus_strip" => {
                self.load(w);
                let n = self.strip.chips().len();
                if n == 0 || w.focus != Pane::Reader {
                    return false;
                }
                self.strip.focused = Some(0);
            }
            "riffle.attachment.next" | "riffle.attachment.previous" => {
                let Some(i) = self.strip.focused else { return false };
                self.strip.focused = Some(if cmd.ends_with("next") { (i + 1).min(n - 1) } else { i.saturating_sub(1) });
            }
            "riffle.attachment.leave" => {
                if self.strip.focused.is_none() {
                    return false;
                }
                self.strip.focused = None;
            }
            "riffle.attachment.open" => {
                let Some(id) = self.focused_id() else { return false };
                self.open(w, &id, arg, false);
            }
            "riffle.attachment.open_with" => {
                let (Some(id), Some(app)) = (self.focused_id(), arg) else { return false };
                self.open(w, &id, Some(app), false);
            }
            "riffle.attachment.confirm" => {
                if let Some(c) = self.confirm.take() {
                    self.open(w, &c.record, c.app.as_deref(), true);
                }
            }
            "riffle.attachment.cancel" | "dialog.cancel" if self.confirm.is_some() => self.confirm = None,
            "riffle.attachment.quick_look" => {
                let start = self.strip.focused.unwrap_or(0);
                if n == 0 {
                    return false;
                }
                self.quick_look(w, start);
            }
            "riffle.attachment.quick_look_all" => {
                if n == 0 {
                    return false;
                }
                self.quick_look(w, 0);
            }
            "riffle.attachment.save" => {
                let Some(id) = self.focused_id() else { return false };
                match self.bytes(&id) {
                    Some((r, b)) => {
                        if let Some(s) = self.services.as_mut() {
                            match s.handoff.save(&r, &b) {
                                Ok((_, toast)) => w.toast = Some(toast),
                                Err(e) => w.toast = Some(format!("Could not save: {e}")),
                            }
                        }
                    }
                    None => w.toast = Some("Downloading…".into()),
                }
            }
            "riffle.attachment.save_as" => {
                // Menu only (the chip's context menu and File menu): a save panel at the last-used folder.
                let Some(id) = self.focused_id() else { return false };
                let dir = self.services.as_ref().map(|s| s.handoff.last_folder.clone()).unwrap_or_default();
                self.save_panel = Some((id, dir));
            }
            "riffle.attachment.save_all" => {
                if n == 0 {
                    return false;
                }
                let ids: Vec<String> = self.strip.chips().iter().map(|r| r.id.clone()).collect();
                let items: Vec<_> = ids.iter().filter_map(|id| self.bytes(id)).collect();
                if items.len() < ids.len() {
                    w.toast = Some("Downloading…".into());
                    return true;
                }
                if let Some(s) = self.services.as_mut() {
                    let dir = arg.map(PathBuf::from).unwrap_or_else(|| s.handoff.last_folder.clone());
                    match s.handoff.save_all(&items, &dir) {
                        Ok(p) => w.toast = Some(format!("Saved {} attachments to {}", p.len(), dir.display())),
                        Err(e) => w.toast = Some(format!("Could not save: {e}")),
                    }
                }
            }
            "riffle.attachment.copy" => {
                let Some(id) = self.focused_id() else { return false };
                if let Some((r, b)) = self.bytes(&id) {
                    if let Some(s) = self.services.as_mut() {
                        let _ = s.handoff.copy(&r, &b);
                    }
                }
            }
            "riffle.attachment.reveal" => {
                let Some(id) = self.focused_id() else { return false };
                if let Some(s) = self.services.as_ref() {
                    if !s.handoff.reveal(&id) {
                        return true;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    fn context(&self, w: &WindowModel) -> Option<&'static str> {
        (w.focus == Pane::Reader && self.strip.focused.is_some() && w.overlay.is_none()).then_some("AttachmentStrip")
    }

    fn menu_state(&self, _w: &WindowModel, state: &mut MenuState) {
        state.attachments = state.attachments.max(self.strip.chips().len());
    }

    fn render(&self, slot: Slot, w: &WindowModel, cx: &mut Context<MainView>) -> Option<AnyElement> {
        match slot {
            Slot::Overlay => crate::views::attachments::overlay(self, w, cx),
            _ => None,
        }
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}
