//! Merging and paging across accounts (07 "Merging and paging"):
//! the watermark (REQ-SRC-26), Load more (REQ-SRC-27), and a list that keeps
//! the selected row and the row under the pointer still while late results
//! arrive (REQ-SRC-28).

use super::source::{Hit, Page, SearchError};
use riffle_core::ids::{AccountId, ThreadId};
use std::collections::{BTreeMap, BTreeSet};

/// One account's progress through its result pages.
#[derive(Clone, Debug, Default)]
pub struct AccountState {
    pub hits: Vec<Hit>,
    pub next: Option<String>,
    /// At least one page has arrived.
    pub answered: bool,
    /// Waiting on a request (the loading chip).
    pub pending: bool,
    pub error: Option<SearchError>,
    /// How many pages were requested (for the tests' request accounting).
    pub pages: usize,
}

impl AccountState {
    pub fn exhausted(&self) -> bool {
        self.answered && self.next.is_none()
    }
    pub fn oldest(&self) -> Option<i64> {
        self.hits.iter().map(|h| h.date_ms).min()
    }
    /// Answered, no error, and more pages to come: such an account limits
    /// the watermark.
    pub fn limits(&self) -> bool {
        self.answered && self.error.is_none() && self.next.is_some()
    }
}

/// The k-way merge of every account's pages.
#[derive(Clone, Debug, Default)]
pub struct Merge {
    pub accounts: BTreeMap<AccountId, AccountState>,
    /// Extra rows merged in from outside the provider pages (recently synced
    /// local messages, REQ-SRC-23), never limiting the watermark.
    pub local: Vec<Hit>,
}

impl Merge {
    pub fn new(accounts: impl IntoIterator<Item = AccountId>) -> Self {
        Merge { accounts: accounts.into_iter().map(|a| (a, AccountState::default())).collect(), local: vec![] }
    }

    pub fn state(&mut self, a: &AccountId) -> &mut AccountState {
        self.accounts.entry(a.clone()).or_default()
    }

    pub fn page(&mut self, a: &AccountId, p: Page) {
        let st = self.state(a);
        st.answered = true;
        st.pending = false;
        st.error = None;
        st.hits.extend(p.hits);
        st.next = p.next;
    }

    pub fn fail(&mut self, a: &AccountId, e: SearchError) {
        let st = self.state(a);
        st.pending = false;
        st.error = Some(e);
    }

    /// The newest of the oldest dates returned by each answered account that
    /// still has more pages. `None` when no account limits the list.
    pub fn watermark(&self) -> Option<i64> {
        self.accounts.values().filter(|s| s.limits()).filter_map(|s| s.oldest()).max()
    }

    /// The rows to show: every account's rows, newest first, without
    /// duplicates, at or after the watermark.
    pub fn shown(&self) -> Vec<Hit> {
        let w = self.watermark();
        let mut seen = BTreeSet::new();
        let mut all: Vec<&Hit> = self.accounts.values().flat_map(|s| s.hits.iter()).chain(self.local.iter()).collect();
        all.sort_by(|a, b| b.date_ms.cmp(&a.date_ms).then_with(|| a.account.cmp(&b.account)).then_with(|| a.thread.cmp(&b.thread)));
        all.into_iter().filter(|h| w.is_none_or(|w| h.date_ms >= w)).filter(|h| seen.insert(h.key())).cloned().collect()
    }

    /// The accounts Load more asks: those whose oldest returned date equals
    /// the watermark (REQ-SRC-27).
    pub fn load_more_targets(&self) -> Vec<AccountId> {
        let Some(w) = self.watermark() else { return vec![] };
        self.accounts.iter().filter(|(_, s)| s.limits() && s.oldest() == Some(w)).map(|(a, _)| a.clone()).collect()
    }

    pub fn all_exhausted(&self) -> bool {
        self.accounts.values().all(|s| s.exhausted() || s.error.is_some())
    }
}

/// The key of a row in the list.
pub type RowKey = (AccountId, ThreadId);

/// The visible list: rows, the selection, the scroll position and the row
/// under the pointer. Replacing the rows never changes the selection and
/// keeps the selected (else the pointed-at) row at the same screen position.
#[derive(Clone, Debug, Default)]
pub struct ResultList {
    pub rows: Vec<Hit>,
    pub cursor: usize,
    /// Index of the first visible row.
    pub scroll_top: usize,
    pub pointer: Option<RowKey>,
}

impl ResultList {
    pub fn selected(&self) -> Option<RowKey> {
        self.rows.get(self.cursor).map(|h| h.key())
    }

    fn index_of(&self, k: &RowKey) -> Option<usize> {
        self.rows.iter().position(|h| &h.key() == k)
    }

    /// Install a new merged row set.
    pub fn replace(&mut self, rows: Vec<Hit>) {
        let anchor = self.selected().or_else(|| self.pointer.clone());
        let before = anchor.as_ref().and_then(|k| self.index_of(k));
        let sel = self.selected();
        self.rows = rows;
        if let Some(k) = &sel {
            if let Some(i) = self.index_of(k) {
                self.cursor = i;
            }
        }
        if let (Some(k), Some(b)) = (anchor, before) {
            if let Some(a) = self.index_of(&k) {
                // Keep the anchor's screen row: shift the scroll by what was inserted above it.
                self.scroll_top = (self.scroll_top as isize + a as isize - b as isize).max(0) as usize;
            }
        }
        self.cursor = self.cursor.min(self.rows.len().saturating_sub(1));
    }

    /// The anchor row's position on screen (rows from the top of the viewport).
    pub fn screen_row(&self, k: &RowKey) -> Option<isize> {
        self.index_of(k).map(|i| i as isize - self.scroll_top as isize)
    }
}
