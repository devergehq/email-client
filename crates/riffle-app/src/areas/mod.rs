//! Feature areas: compose, search, attachments, settings, reader, inbox.
//!
//! Each area is a module the shell never edits. The shell asks every area
//! first for each command (keys, menus, the palette and clicks all arrive
//! here as 09 command ids), then for each drawing slot, falling back to its
//! own placeholder when no area answers. The ONE registration point is
//! [`all`]; it already lists every planned area, so an area worker only
//! edits files inside its own modules.

use crate::menus::model::MenuState;
use crate::views::main::model::WindowModel;
use crate::views::main::MainView;
use gpui::{AnyElement, Context};

/// Places in a window an area can draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    /// The thread list column (inbox views, search results, agent drafts, attachment library).
    List,
    /// The reading pane, and the body of a thread window.
    Reader,
    /// A composer: inline, compose window or full-screen card.
    Compose,
    /// Extra sheet over the window (search suggestions, attachment Quick Look …).
    Overlay,
}

pub trait Area {
    /// Short name, for logs and tests ("compose").
    fn name(&self) -> &'static str;

    /// Handle a 09 command id. Return `true` when handled: the shell's own
    /// handling is then skipped. Called before the shell, so an area can
    /// replace a shell placeholder (Send, for example). While this runs the
    /// window's areas are detached: a nested `w.run(..)` reaches only the shell.
    fn run(&mut self, _w: &mut WindowModel, _cmd: &str, _arg: Option<&str>) -> bool {
        false
    }

    /// Draw a slot. `None` leaves the shell's drawing (or the next area's).
    fn render(&self, _slot: Slot, _w: &WindowModel, _cx: &mut Context<MainView>) -> Option<AnyElement> {
        None
    }

    /// Add this area's facts to the menu predicate state (11 "Enabled when").
    fn menu_state(&self, _w: &WindowModel, _state: &mut MenuState) {}
}

/// Every area, in the order they are asked. One line per area.
pub fn all() -> Vec<Box<dyn Area>> {
    vec![
        Box::new(crate::compose::ComposeArea::default()),
        Box::new(crate::search::SearchArea::default()),
        Box::new(crate::attachments::AttachmentsArea::default()),
        Box::new(crate::settings::SettingsArea::default()),
        Box::new(crate::reader::ReaderArea::default()),
        Box::new(crate::inbox::InboxArea::default()),
    ]
}
