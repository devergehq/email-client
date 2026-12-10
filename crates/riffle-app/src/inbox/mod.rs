//! Inbox and triage views (TRI) over riffle_triage::Triage.
//! Logic without GPUI lives here; drawing lives in `crate::views::inbox`.
//! Owned by the inbox area worker: the shell does not edit this module.

use crate::areas::Area;

#[derive(Default)]
pub struct InboxArea {}

impl Area for InboxArea {
    fn name(&self) -> &'static str {
        "inbox"
    }
}
