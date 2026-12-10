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

    /// Refresh `name`'s count on the given accounts if each is due, then
    /// return the summed count. Never reads `resultSizeEstimate`.
    pub async fn refresh(&mut self, name: &str, accounts: &[(AccountId, Arc<dyn SearchSource>)], _why: Trigger, now_ms: i64) -> Option<Count> {
        if !self.counted(name) {
            return None;
        }
        let q = format!("{} is:unread", self.get(name)?.query);
        for (a, src) in accounts {
            let key = (name.to_string(), a.clone());
            if let Some((_, _, at)) = self.counts.get(&key) {
                if now_ms - at < COUNT_INTERVAL_MS {
                    continue;
                }
            }
            if let Ok(p) = src.threads(&q, None, COUNT_PAGE).await {
                self.counts.insert(key, (p.hits.len() as u32, p.next.is_some(), now_ms));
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
