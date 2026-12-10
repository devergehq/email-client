//! Key dispatch with chords (09 "Chords", REQ-KEY-07/08).
//!
//! `G` and `Shift-C` start chords. The second key must come within 1,500 ms;
//! after 300 ms the footer shows the continuations. `Esc`, the timeout or a
//! key with no continuation cancels the chord, and the cancelling key is
//! discarded, never passed on.

use super::{Keymap, Resolution, Stroke};
use std::time::{Duration, Instant};

pub const CHORD_TIMEOUT: Duration = Duration::from_millis(1500);
pub const CHORD_HINT_AFTER: Duration = Duration::from_millis(300);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum KeyOutcome {
    /// Run a command.
    Run { command: String, context: String, keys: Vec<Stroke> },
    /// A chord prefix is pending.
    Pending,
    /// The key cancelled a chord and is discarded.
    Swallowed,
    /// Nothing bound: let a focused text field take it.
    Unhandled,
}

#[derive(Default, Debug, Clone)]
pub struct ChordState {
    pending: Vec<Stroke>,
    since: Option<Instant>,
}

impl ChordState {
    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn prefix(&self) -> &[Stroke] {
        &self.pending
    }

    pub fn since(&self) -> Option<Instant> {
        self.since
    }

    /// Whether the continuation hint should show at `now`.
    pub fn hint_visible(&self, now: Instant) -> bool {
        self.since.is_some_and(|t| now.duration_since(t) >= CHORD_HINT_AFTER)
    }

    /// Drop a chord whose time has run out. Returns true if one was dropped.
    pub fn expire(&mut self, now: Instant) -> bool {
        if self.since.is_some_and(|t| now.duration_since(t) >= CHORD_TIMEOUT) {
            self.cancel();
            return true;
        }
        false
    }

    pub fn cancel(&mut self) {
        self.pending.clear();
        self.since = None;
    }

    pub fn press(&mut self, keymap: &Keymap, ctx: &str, stroke: Stroke, now: Instant) -> KeyOutcome {
        self.expire(now);
        if self.is_pending() {
            if stroke.key == "escape" && !stroke.has_command_modifier() {
                self.cancel();
                return KeyOutcome::Swallowed;
            }
            let mut keys = self.pending.clone();
            keys.push(stroke);
            return match keymap.resolve(ctx, &keys) {
                Resolution::Command { command, context } => {
                    self.cancel();
                    KeyOutcome::Run { command, context, keys }
                }
                Resolution::Pending => {
                    self.pending = keys;
                    KeyOutcome::Pending
                }
                Resolution::Unbound => {
                    self.cancel();
                    KeyOutcome::Swallowed
                }
            };
        }
        let keys = vec![stroke];
        match keymap.resolve(ctx, &keys) {
            Resolution::Command { command, context } => KeyOutcome::Run { command, context, keys },
            Resolution::Pending => {
                self.pending = keys;
                self.since = Some(now);
                KeyOutcome::Pending
            }
            Resolution::Unbound => KeyOutcome::Unhandled,
        }
    }
}
