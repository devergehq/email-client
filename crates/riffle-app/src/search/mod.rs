//! Search (SRC): query parsing, results, saved searches.
//! Logic without GPUI lives here; drawing lives in `crate::views::search`.
//! Owned by the search area worker: the shell does not edit this module.

use crate::areas::Area;

#[derive(Default)]
pub struct SearchArea {}

impl Area for SearchArea {
    fn name(&self) -> &'static str {
        "search"
    }
}
