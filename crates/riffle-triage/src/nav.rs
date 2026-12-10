//! Go to commands, selection and thread navigation (REQ-TRI-44, 45, 20).
//! Keys are 09's; these are the command handlers.

use crate::engine::{Toast, Triage};
use crate::model::ThreadKey;
use crate::view::{AccountFilter, ListModel, View};
use riffle_core::TriageAction;

/// 03's Go to commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoTo {
    Important,
    /// Repeating cycles Other › Notifications › Marketing.
    Other,
    Screener,
    Starred,
    Snoozed,
    Muted,
    AllMail,
    ScreenedOut,
    PossiblyCritical,
}

impl Triage {
    /// The list for the current view and filter.
    pub fn list(&self) -> ListModel {
        self.inbox.list(&self.ui.view, &self.ui.filter)
    }

    /// Threads in display order: the Critical band, then the view.
    pub fn display_order(&self) -> Vec<ThreadKey> {
        let l = self.list();
        l.band.iter().flat_map(|b| b.rows.iter()).chain(l.rows.iter()).map(|r| r.key.clone()).collect()
    }

    /// Run a Go to command; returns the view now shown (toolbar name is
    /// `View::name`).
    pub fn go_to(&mut self, g: GoTo) -> View {
        let next = match g {
            GoTo::Important => View::Important,
            GoTo::Other => match self.ui.view {
                View::Other => View::OtherNotifications,
                View::OtherNotifications => View::OtherMarketing,
                View::OtherMarketing => View::Other,
                _ => View::Other,
            },
            GoTo::Screener => View::Screener,
            GoTo::Starred => View::Starred,
            GoTo::Snoozed => View::Snoozed,
            GoTo::Muted => View::Muted,
            GoTo::AllMail => View::AllMail,
            GoTo::ScreenedOut => View::ScreenedOut,
            GoTo::PossiblyCritical => View::PossiblyCritical,
        };
        self.ui.view = next.clone();
        self.ui.reading = false;
        self.ui.selected = self.display_order().into_iter().next();
        next
    }

    pub fn set_filter(&mut self, f: AccountFilter) {
        self.ui.filter = f;
        let order = self.display_order();
        if self.ui.selected.as_ref().is_none_or(|s| !order.contains(s)) {
            self.ui.selected = order.into_iter().next();
        }
    }

    pub fn select(&mut self, k: &ThreadKey) {
        self.ui.selected = Some(k.clone());
    }

    fn step(&mut self, delta: isize) -> Option<ThreadKey> {
        let order = self.display_order();
        if order.is_empty() {
            self.ui.selected = None;
            return None;
        }
        let i = self.ui.selected.as_ref().and_then(|s| order.iter().position(|k| k == s));
        let j = match i {
            None => 0,
            Some(i) => (i as isize + delta).clamp(0, order.len() as isize - 1) as usize,
        };
        self.ui.selected = Some(order[j].clone());
        self.ui.selected.clone()
    }

    /// Next thread: moves the selection; while reading, opens it in place.
    pub fn next_thread(&mut self) -> Option<ThreadKey> {
        self.step(1)
    }

    pub fn previous_thread(&mut self) -> Option<ThreadKey> {
        self.step(-1)
    }

    /// Open thread: the reader shows the selected thread.
    pub fn open_thread(&mut self) -> Option<ThreadKey> {
        if self.ui.selected.is_some() {
            self.ui.reading = true;
        }
        self.ui.selected.clone()
    }

    pub fn close_reader(&mut self) {
        self.ui.reading = false;
    }

    /// The thread open in the reader, if any.
    pub fn open(&self) -> Option<&ThreadKey> {
        self.ui.reading.then_some(()).and(self.ui.selected.as_ref())
    }

    /// Done on the selected thread (REQ-TRI-20): `INBOX` off for the whole
    /// thread, then the next older thread (the one below) is selected.
    pub fn done_selected(&mut self, now_ms: i64) -> Option<Toast> {
        let k = self.ui.selected.clone()?;
        let before = self.display_order();
        let i = before.iter().position(|x| *x == k)?;
        let toast = self.act(TriageAction::Done, std::slice::from_ref(&k), now_ms);
        let after = self.display_order();
        let below = before[i + 1..].iter().find(|x| after.contains(x));
        let above = before[..i].iter().rev().find(|x| after.contains(x));
        self.ui.selected = below.or(above).cloned();
        if self.ui.selected.is_none() {
            self.ui.reading = false;
        }
        Some(toast)
    }
}
