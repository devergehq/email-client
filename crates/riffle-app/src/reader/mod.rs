//! The reader view (RDR): message cards over riffle-render.
//! Logic without GPUI lives here; drawing lives in `crate::views::reader`.
//! Owned by the reader area worker: the shell does not edit this module.
//!
//! The email body is a Blitz bitmap painted inside GPUI's own scene
//! (riffle-render, S1 spike), so the palette, shortcut overlay and context
//! menus draw above it (REQ-RDR-07), and a click in the body never moves key
//! focus off the window's root, so `J`, `K`, `E`, `H` and `⌘K` reach the
//! keymap on the first press (REQ-RDR-06).

pub mod source;
pub mod state;

use crate::areas::{Area, Slot};
use crate::views::main::model::WindowModel;
use crate::views::main::MainView;
use gpui::{AnyElement, Context};
use riffle_mime::raw::RawMode;
use riffle_render::remote::RemoteChoice;
use state::ReaderState;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

pub use source::{BodySource, MemorySource};
pub use state::{shared, ReaderShared};

/// Commands the reader handles itself.
pub const METADATA: &str = "riffle.view.metadata";
pub const RAW_SOURCE: &str = "riffle.view.raw_source";
pub const LOAD_IMAGES: &str = "riffle.view.load_images";
pub const ORIGINAL_COLOURS: &str = "riffle.view.original_colours";

/// Parent of every session's "Open in browser" directory; wiped at launch.
pub fn export_root() -> PathBuf {
    std::env::temp_dir().join("riffle-open-in-browser")
}

/// Change the app-wide reader collaborators (body source, policy, engine …).
pub fn configure(f: impl FnOnce(&mut ReaderShared)) {
    f(&mut shared().borrow_mut());
}

/// Delete this session's exports (on quit, REQ-RDR-32).
pub fn quit_cleanup() {
    let dir = shared().borrow().export_dir.clone();
    let _ = riffle_render::export::wipe_session_dir(&dir);
}

pub struct ReaderArea {
    pub state: Rc<RefCell<ReaderState>>,
    pub(crate) images: Rc<RefCell<crate::views::reader::ImageCache>>,
}

impl Default for ReaderArea {
    fn default() -> Self {
        let state = Rc::new(RefCell::new(ReaderState::default()));
        shared().borrow_mut().windows.push(Rc::downgrade(&state));
        ReaderArea { state, images: Rc::default() }
    }
}

/// The reader state of every open window, oldest first.
pub fn states() -> Vec<Rc<RefCell<ReaderState>>> {
    let sh = shared();
    let mut s = sh.borrow_mut();
    s.windows.retain(|w| w.strong_count() > 0);
    s.windows.iter().filter_map(|w| w.upgrade()).collect()
}

impl ReaderArea {
    /// This window's reader state (tests and the integration layer read it).
    pub fn state(&self) -> Rc<RefCell<ReaderState>> {
        self.state.clone()
    }
}

impl Area for ReaderArea {
    fn name(&self) -> &'static str {
        "reader"
    }

    fn run(&mut self, w: &mut WindowModel, cmd: &str, _arg: Option<&str>) -> bool {
        if w.focused_thread().is_none() {
            return false;
        }
        let mut s = self.state.borrow_mut();
        match cmd {
            METADATA => {
                s.metadata = !s.metadata;
                true
            }
            RAW_SOURCE => {
                s.toggle_raw();
                true
            }
            LOAD_IMAGES => {
                let i = s.focus;
                s.choose(i, RemoteChoice::LoadOnce);
                true
            }
            // The shell keeps the per-message toggle (`WindowModel::original`);
            // the view re-renders from it.
            ORIGINAL_COLOURS => false,
            "riffle.escape" | "riffle.back" if s.raw.is_some() || s.confirm.is_some() || s.export_warning.is_some() => {
                s.raw = None;
                s.confirm = None;
                s.export_warning = None;
                true
            }
            _ => false,
        }
    }

    fn render(&self, slot: Slot, w: &WindowModel, cx: &mut Context<MainView>) -> Option<AnyElement> {
        (slot == Slot::Reader).then(|| crate::views::reader::render(self, w, cx))
    }
}

/// The raw view's two modes, for the toggle's label.
pub fn raw_mode_label(m: RawMode) -> &'static str {
    match m {
        RawMode::Exact => "Exact",
        RawMode::Decoded => "Decoded",
    }
}
