//! Compose (CMP): editor, recipients, send, signatures, drafts.
//! Logic without GPUI lives here; drawing lives in `crate::views::compose`.
//! Owned by the compose area worker: the shell does not edit this module.

use crate::areas::Area;

#[derive(Default)]
pub struct ComposeArea {}

impl Area for ComposeArea {
    fn name(&self) -> &'static str {
        "compose"
    }
}
