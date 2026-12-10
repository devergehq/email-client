//! Attachments (ATT): strip, Quick Look, library, saving.
//! Logic without GPUI lives here; drawing lives in `crate::views::attachments`.
//! Owned by the attachments area worker: the shell does not edit this module.

use crate::areas::Area;

#[derive(Default)]
pub struct AttachmentsArea {}

impl Area for AttachmentsArea {
    fn name(&self) -> &'static str {
        "attachments"
    }
}
