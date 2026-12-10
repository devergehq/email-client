//! Snooze presets and due times (REQ-TRI-21). Due times live in the local
//! store and the account's `riffle/state` record (03 Limitations); a due
//! thread returns while Riffle runs, or at the next launch after its due
//! time.

use crate::model::ThreadKey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
const DAY: i64 = 24 * HOUR;

/// The Snooze… menu (03 command table, Superhuman's presets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnoozePreset {
    /// Three hours from now, on the hour.
    LaterToday,
    /// 8:00 tomorrow, local time.
    TomorrowMorning,
    /// 8:00 next Monday, local time.
    NextWeek,
    /// A time the user picked.
    Custom(i64),
}

pub const MORNING_HOUR: i64 = 8;

impl SnoozePreset {
    pub const MENU: [SnoozePreset; 3] = [SnoozePreset::LaterToday, SnoozePreset::TomorrowMorning, SnoozePreset::NextWeek];

    pub fn label(&self) -> &'static str {
        match self {
            SnoozePreset::LaterToday => "Later today",
            SnoozePreset::TomorrowMorning => "Tomorrow morning",
            SnoozePreset::NextWeek => "Next week",
            SnoozePreset::Custom(_) => "Custom…",
        }
    }

    /// The due time in ms since the epoch, for a user whose local time is
    /// UTC + `tz_offset_min` minutes.
    pub fn due_ms(&self, now_ms: i64, tz_offset_min: i32) -> i64 {
        let off = tz_offset_min as i64 * MIN;
        let local = now_ms + off;
        let local_midnight = local.div_euclid(DAY) * DAY;
        match *self {
            SnoozePreset::LaterToday => {
                let t = local + 3 * HOUR;
                (t + HOUR - 1).div_euclid(HOUR) * HOUR - off
            }
            SnoozePreset::TomorrowMorning => local_midnight + DAY + MORNING_HOUR * HOUR - off,
            SnoozePreset::NextWeek => {
                // 1970-01-01 was a Thursday: weekday 0 = Monday.
                let weekday = (local.div_euclid(DAY) + 3).rem_euclid(7);
                let days = 7 - weekday;
                local_midnight + days * DAY + MORNING_HOUR * HOUR - off
            }
            SnoozePreset::Custom(t) => t,
        }
    }
}

/// Snooze due times by thread.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snoozes {
    pub due: BTreeMap<String, (ThreadKey, i64)>,
}

fn key(k: &ThreadKey) -> String {
    format!("{}\u{1f}{}", k.account, k.thread)
}

impl Snoozes {
    pub fn set(&mut self, k: &ThreadKey, due: Option<i64>) -> Option<i64> {
        match due {
            Some(d) => self.due.insert(key(k), (k.clone(), d)).map(|(_, d)| d),
            None => self.due.remove(&key(k)).map(|(_, d)| d),
        }
    }

    pub fn get(&self, k: &ThreadKey) -> Option<i64> {
        self.due.get(&key(k)).map(|(_, d)| *d)
    }

    /// Threads due at `now_ms`, earliest first.
    pub fn due_at(&self, now_ms: i64) -> Vec<ThreadKey> {
        let mut v: Vec<(i64, ThreadKey)> = self.due.values().filter(|(_, d)| *d <= now_ms).map(|(k, d)| (*d, k.clone())).collect();
        v.sort();
        v.into_iter().map(|(_, k)| k).collect()
    }

    pub fn next_due(&self) -> Option<i64> {
        self.due.values().map(|(_, d)| *d).min()
    }
}
