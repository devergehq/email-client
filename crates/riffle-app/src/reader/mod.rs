//! The reader view (RDR): message cards over riffle-render.
//! Logic without GPUI lives here; drawing lives in `crate::views::reader`.
//! Owned by the reader area worker: the shell does not edit this module.

use crate::areas::Area;

#[derive(Default)]
pub struct ReaderArea {}

impl Area for ReaderArea {
    fn name(&self) -> &'static str {
        "reader"
    }
}
