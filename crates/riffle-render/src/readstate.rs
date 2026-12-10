//! Marking read follows `inbox.mark_read` (REQ-RDR-29; 04 "Read state").
//!
//! Read state is Gmail's `UNREAD` label. This module decides *which* label
//! changes to make and when; the sync layer pushes them to Gmail.

use std::collections::HashSet;
use std::time::{Duration, Instant};

pub const UNREAD: &str = "UNREAD";
pub const MARK_READ_DELAY: Duration = Duration::from_millis(2000);

/// The Settings control `inbox.mark_read` (12-settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkRead {
    #[default]
    WhenOpened,
    After2s,
    Manually,
}

/// A label change on one message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelChange {
    pub message_id: String,
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

impl LabelChange {
    fn mark_read(id: &str) -> Self {
        Self { message_id: id.into(), add: vec![], remove: vec![UNREAD.into()] }
    }
    fn mark_unread(id: &str) -> Self {
        Self { message_id: id.into(), add: vec![UNREAD.into()], remove: vec![] }
    }
    /// The inverse change, for undo.
    pub fn inverse(&self) -> Self {
        Self { message_id: self.message_id.clone(), add: self.remove.clone(), remove: self.add.clone() }
    }
}

struct Open {
    thread: String,
    since: Instant,
    expanded_unread: Vec<String>,
    done: bool,
}

/// Tracks the reader and emits label changes.
pub struct ReadTracker {
    pub setting: MarkRead,
    open: Option<Open>,
    undo: Vec<Vec<LabelChange>>,
    /// Threads marked unread with Shift-U: not re-marked read until opened again.
    held_unread: HashSet<String>,
}

impl ReadTracker {
    pub fn new(setting: MarkRead) -> Self {
        Self { setting, open: None, undo: vec![], held_unread: HashSet::new() }
    }

    /// The reader shows `thread`, with these unread messages expanded.
    pub fn thread_opened(&mut self, thread: &str, expanded_unread: &[String], now: Instant) -> Vec<LabelChange> {
        self.held_unread.remove(thread);
        self.open = Some(Open { thread: thread.into(), since: now, expanded_unread: expanded_unread.to_vec(), done: false });
        match self.setting {
            MarkRead::WhenOpened => self.fire(),
            _ => vec![],
        }
    }

    /// Time passes with the thread still in the reader.
    pub fn tick(&mut self, now: Instant) -> Vec<LabelChange> {
        if self.setting != MarkRead::After2s {
            return vec![];
        }
        match &self.open {
            Some(o) if !o.done && now.duration_since(o.since) >= MARK_READ_DELAY => self.fire(),
            _ => vec![],
        }
    }

    /// The reader moved away from the thread.
    pub fn thread_closed(&mut self) {
        self.open = None;
    }

    fn fire(&mut self) -> Vec<LabelChange> {
        let Some(o) = self.open.as_mut() else { return vec![] };
        if o.done || self.held_unread.contains(&o.thread) {
            return vec![];
        }
        o.done = true;
        let changes: Vec<LabelChange> = o.expanded_unread.iter().map(|id| LabelChange::mark_read(id)).collect();
        if !changes.is_empty() {
            self.undo.push(changes.clone());
        }
        changes
    }

    /// `U`: undo the last change (restores `UNREAD` after a mark-read).
    pub fn undo(&mut self) -> Option<Vec<LabelChange>> {
        self.undo.pop().map(|v| v.iter().map(LabelChange::inverse).collect())
    }

    /// `Shift-U` on a thread: add `UNREAD` to its newest message only.
    pub fn mark_thread_unread(&mut self, thread: &str, newest_message: &str) -> LabelChange {
        self.held_unread.insert(thread.into());
        if let Some(o) = self.open.as_mut() {
            if o.thread == thread {
                o.done = true;
            }
        }
        let c = LabelChange::mark_unread(newest_message);
        self.undo.push(vec![c.clone()]);
        c
    }
}
