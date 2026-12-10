//! Persisted triage state: the UI filter and view (REQ-TRI-03), snooze due
//! times, Screener decisions, sender memory, thread overrides, and for
//! Local-only accounts the `riffle/*` labels that never reach the provider
//! (REQ-TRI-47). riffle-store keeps the JSON; this crate defines it.

use crate::engine::Triage;
use crate::model::{MessageMeta, ThreadKey};
use crate::screener::ScreenerBook;
use crate::snooze::Snoozes;
use crate::view::{AccountFilter, View};
use riffle_core::{Label, MailClass};
use riffle_rules::{classname, ClassifyContext, MailItem, MemoryEntry, SenderKey, SenderMemory};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiPersist {
    pub view: View,
    pub filter: AccountFilter,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadOverride {
    pub thread: ThreadKey,
    #[serde(with = "classname::one")]
    pub class: MailClass,
}

/// A Local-only message's `riffle/*` labels, kept only here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalLabels {
    pub account: String,
    pub message: String,
    pub labels: Vec<String>,
    /// Labels the provider no longer has because of local-only triage
    /// (none today: system labels always reach the provider).
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriageState {
    pub ui: UiPersist,
    pub snoozes: Snoozes,
    pub screener: ScreenerBook,
    pub memory: Vec<MemoryEntry>,
    pub overrides: Vec<ThreadOverride>,
    pub local_labels: Vec<LocalLabels>,
}

impl Triage {
    pub fn snapshot(&self) -> TriageState {
        let mut overrides = vec![];
        for k in self.inbox.thread_keys() {
            if let Some(c) = self.inbox.thread(k).and_then(|t| t.class_override) {
                overrides.push(ThreadOverride { thread: k.clone(), class: c });
            }
        }
        let mut local_labels: Vec<LocalLabels> = self
            .inbox
            .messages()
            .filter(|(k, _)| self.inbox.account(&k.account).is_some_and(|a| a.local_only()))
            .map(|(k, m)| LocalLabels {
                account: k.account.0.clone(),
                message: k.message.0.clone(),
                labels: m.labels.iter().filter(|l| l.name().starts_with("riffle/")).map(Label::name).collect(),
                note: None,
            })
            .filter(|l| !l.labels.is_empty())
            .collect();
        local_labels.sort_by(|a, b| (&a.account, &a.message).cmp(&(&b.account, &b.message)));
        TriageState {
            ui: UiPersist { view: self.ui.view.clone(), filter: self.ui.filter.clone() },
            snoozes: self.snoozes.clone(),
            screener: self.screener.clone(),
            memory: self.pipeline.memory.entries(),
            overrides,
            local_labels,
        }
    }

    /// Restore persisted state at launch, before cached mail is hydrated.
    pub fn restore(&mut self, s: TriageState) {
        self.ui.view = s.ui.view;
        self.ui.filter = s.ui.filter;
        self.snoozes = s.snoozes;
        self.screener = s.screener;
        self.pipeline.memory = SenderMemory::from_entries(s.memory);
        self.pending_overrides = s.overrides;
        self.pending_local = s.local_labels;
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(&self.snapshot()).map_err(std::io::Error::other)?;
        std::fs::write(path, json)
    }

    pub fn load(&mut self, path: &Path) -> std::io::Result<()> {
        let s: TriageState = serde_json::from_str(&std::fs::read_to_string(path)?).map_err(std::io::Error::other)?;
        self.restore(s);
        Ok(())
    }

    /// Re-load a cached message at launch: no new classification side
    /// effects, no provider writes, no screening. Local-only `riffle/*`
    /// labels and thread overrides come back from the restored state.
    pub fn hydrate(&mut self, mut it: MailItem) {
        let acct = it.message.account_id.clone();
        let key = ThreadKey { account: acct.clone(), thread: it.message.thread_id.clone() };
        if let Some(i) = self.pending_local.iter().position(|l| l.account == acct.0 && l.message == it.message.id.0) {
            let l = self.pending_local.remove(i);
            for name in l.labels {
                it.message.labels.insert(Label::parse(&name));
            }
        }
        let thread_override = self.pending_overrides.iter().find(|o| o.thread == key).map(|o| o.class);
        let ctx = ClassifyContext { thread_override, screened_in: true, screener_on: false };
        let mut c = self.pipeline.classify(&it, &ctx);
        match riffle_core::class::class_of(&it.message.labels) {
            Some(existing) => c.class = existing, // the stored class is the record
            None => c.class_delta(&it.message).apply(&mut it.message.labels),
        }
        let possibly_critical = self.keywords.scan(&it, &c).unwrap_or_default();
        let meta = MessageMeta { sender_key: SenderKey::for_item(&it), classification: c, possibly_critical, new_sender: false };
        self.inbox.insert_classified(it.message, meta);
        if let Some(c) = thread_override {
            if let Some(t) = self.inbox.thread_mut(&key) {
                t.class_override = Some(c);
            }
        }
    }
}
