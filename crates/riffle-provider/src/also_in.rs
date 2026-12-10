//! "Also in <account>" markers (02 "Unified data model", REQ-PRV-22).
//!
//! Threads are never merged across accounts: each account keeps its own row, and a
//! message received by several accounts is marked by matching its RFC 5322 `Message-ID`.

use crate::model::AccountId;
use std::collections::{BTreeMap, BTreeSet};

/// Normalises a `Message-ID` for matching: trims whitespace and angle brackets, and
/// lowercases the domain part (the local part is case-sensitive per RFC 5322).
pub fn normalise_message_id(raw: &str) -> String {
    let t = raw.trim().trim_start_matches('<').trim_end_matches('>');
    match t.rsplit_once('@') {
        Some((local, domain)) => format!("{local}@{}", domain.to_ascii_lowercase()),
        None => t.to_string(),
    }
}

/// Index of which accounts hold each `Message-ID`.
#[derive(Default, Debug, Clone)]
pub struct AlsoInIndex {
    by_id: BTreeMap<String, BTreeSet<AccountId>>,
}

impl AlsoInIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, account: &AccountId, rfc822_message_id: &str) {
        self.by_id
            .entry(normalise_message_id(rfc822_message_id))
            .or_default()
            .insert(account.clone());
    }

    pub fn remove(&mut self, account: &AccountId, rfc822_message_id: &str) {
        let key = normalise_message_id(rfc822_message_id);
        if let Some(set) = self.by_id.get_mut(&key) {
            set.remove(account);
            if set.is_empty() {
                self.by_id.remove(&key);
            }
        }
    }

    /// The *other* accounts that also hold this message, for the row's marker.
    pub fn also_in(&self, account: &AccountId, rfc822_message_id: &str) -> Vec<AccountId> {
        self.by_id
            .get(&normalise_message_id(rfc822_message_id))
            .map(|s| s.iter().filter(|a| *a != account).cloned().collect())
            .unwrap_or_default()
    }
}
