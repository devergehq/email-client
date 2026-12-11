//! Saved searches (07 "Saved searches"): stored in Riffle's settings, listed
//! in the sidebar and the palette, optionally pinned as an inbox split
//! (REQ-SRC-20, REQ-SRC-21), with MVP unread counts from one `threads.list`
//! page of 100 per account, "99+" above 99, at most every 5 minutes per saved
//! search per account, for the first 10 only.

use super::query::parse;
use super::source::SearchSource;
use riffle_core::ids::AccountId;
use std::collections::BTreeMap;
use std::sync::Arc;

pub const COUNT_PAGE: u32 = 100;
pub const COUNT_INTERVAL_MS: i64 = 5 * 60 * 1000;
pub const COUNTED: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedSearch {
    pub name: String,
    pub query: String,
    #[serde(default)]
    pub pinned: bool,
}

/// An unread-thread count as the sidebar shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Exact(u32),
    /// Over 99, or a provider had a further page.
    Many,
}

impl Count {
    pub fn label(&self) -> String {
        match self {
            Count::Exact(n) => n.to_string(),
            Count::Many => "99+".into(),
        }
    }
}

/// Why a count is being asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// A sync cycle brought changes to the account.
    Sync,
    /// The user opened the saved search.
    Opened,
    /// Riffle changed labels on a message in its results.
    OwnChange,
}

#[derive(Default)]
pub struct SavedSearches {
    pub list: Vec<SavedSearch>,
    /// Per (search, account): the last count and when it was fetched.
    counts: BTreeMap<(String, AccountId), (u32, bool, i64)>,
    /// Counts being fetched by the live path (`search::live`), and since when.
    in_flight: BTreeMap<(String, AccountId), i64>,
}

impl SavedSearches {
    pub fn save(&mut self, name: &str, query: &str) -> Result<(), super::query::ParseError> {
        parse(query)?;
        if let Some(s) = self.list.iter_mut().find(|s| s.name == name) {
            s.query = query.to_string();
        } else {
            self.list.push(SavedSearch { name: name.into(), query: query.into(), pinned: false });
        }
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&SavedSearch> {
        self.list.iter().find(|s| s.name == name)
    }

    pub fn pin(&mut self, name: &str, pinned: bool) -> bool {
        match self.list.iter_mut().find(|s| s.name == name) {
            Some(s) => {
                s.pinned = pinned;
                true
            }
            None => false,
        }
    }

    /// Pinned searches, shown as inbox split tabs in sidebar order.
    pub fn splits(&self) -> Vec<&SavedSearch> {
        self.list.iter().filter(|s| s.pinned).collect()
    }

    /// Whether `name` gets a count: only the first 10 in sidebar order.
    pub fn counted(&self, name: &str) -> bool {
        self.list.iter().take(COUNTED).any(|s| s.name == name)
    }

    /// The query a count of `name` sends: its query and `is:unread`.
    /// `None` past the first 10 saved searches.
    pub fn count_query(&self, name: &str) -> Option<String> {
        if !self.counted(name) {
            return None;
        }
        Some(format!("{} is:unread", self.get(name)?.query))
    }

    /// Whether `name`'s count on `account` is due: never fetched, or fetched
    /// at least 5 minutes before `now_ms`.
    pub fn due(&self, name: &str, account: &AccountId, now_ms: i64) -> bool {
        let key = (name.to_string(), account.clone());
        self.counted(name) && self.counts.get(&key).is_none_or(|(_, _, at)| now_ms - at >= COUNT_INTERVAL_MS)
    }

    /// Claim a due fetch for the live path, so a second refresh while it is
    /// in flight does not ask again. False when not due or already claimed.
    pub fn claim(&mut self, name: &str, account: &AccountId, now_ms: i64) -> bool {
        let key = (name.to_string(), account.clone());
        if !self.due(name, account, now_ms) || self.in_flight.get(&key).is_some_and(|at| now_ms - at < COUNT_INTERVAL_MS) {
            return false;
        }
        self.in_flight.insert(key, now_ms);
        true
    }

    /// A fetched page: `n` unread threads on one page of 100, `more` when the
    /// provider had a further page.
    pub fn record(&mut self, name: &str, account: &AccountId, n: u32, more: bool, at_ms: i64) {
        let key = (name.to_string(), account.clone());
        self.in_flight.remove(&key);
        self.counts.insert(key, (n, more, at_ms));
    }

    /// A claimed fetch failed: the next refresh may try again.
    pub fn release(&mut self, name: &str, account: &AccountId) {
        self.in_flight.remove(&(name.to_string(), account.clone()));
    }

    /// Refresh `name`'s count on the given accounts if each is due, then
    /// return the summed count. Never reads `resultSizeEstimate`.
    pub async fn refresh(&mut self, name: &str, accounts: &[(AccountId, Arc<dyn SearchSource>)], _why: Trigger, now_ms: i64) -> Option<Count> {
        let q = self.count_query(name)?;
        for (a, src) in accounts {
            if !self.due(name, a, now_ms) {
                continue;
            }
            if let Ok(p) = src.threads(&q, None, COUNT_PAGE).await {
                self.record(name, a, p.hits.len() as u32, p.next.is_some(), now_ms);
            }
        }
        self.count(name)
    }

    /// The current summed count, from what was last fetched.
    pub fn count(&self, name: &str) -> Option<Count> {
        if !self.counted(name) {
            return None;
        }
        let mut sum = 0;
        let mut more = false;
        let mut any = false;
        for ((n, _), (c, m, _)) in &self.counts {
            if n == name {
                any = true;
                sum += c;
                more |= m;
            }
        }
        any.then(|| if more || sum > 99 { Count::Many } else { Count::Exact(sum) })
    }
}
