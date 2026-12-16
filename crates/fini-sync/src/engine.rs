//! One account's sync engine: the poll scheduler (REQ-PRV-12), resumable full sync
//! (REQ-PRV-13), `history.list` incremental sync, the label-operation outbox (REQ-PLT-16),
//! backoff (REQ-PRV-28) and the account states (REQ-PRV-11, REQ-PLT-18).
//!
//! The engine is driven by `tick()`. It does nothing until the account is due, so a
//! caller can tick every second; `run()` does that on a tokio interval. Time comes from
//! an injected `Clock`, so tests advance it by hand.

use crate::auth::{AccountAuth, Clock, ReauthError};
use crate::backoff::Backoff;
use crate::status::{banner_for, likely_testing_expiry, state_for_auth_failure, AccountStatus, Banner, SyncState};
use crate::store::{FullSyncProgress, FullSyncReason, SyncStore};
use fini_provider::model::{Change, LabelOp, MailboxShape, Memberships, MessageMeta, SendAsAlias};
use fini_provider::{AccountId, Provider, ProviderError};
use fini_mime::localauth::TxtSource;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A `TxtSource` the engine can hand to a blocking thread.
pub type SharedTxtSource = Arc<dyn TxtSource + Send + Sync>;

/// One queued label operation the provider refused with a client error (4xx other than 429).
/// It will never succeed on retry, so it is acknowledged and reported for triage to revert.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectedOp {
    pub op: LabelOp,
    pub status: u16,
    pub message: String,
}

/// A client error that will never succeed on retry; `None` for transient errors (429, 5xx,
/// offline, auth), which keep the operation queued.
pub fn is_rejection(e: &ProviderError) -> Option<(u16, String)> {
    match e {
        ProviderError::Http { status, message } if (400..500).contains(status) && *status != 429 => Some((*status, message.clone())),
        ProviderError::NotFound => Some((404, "not found".into())),
        _ => None,
    }
}

/// Poll interval with the window focused (REQ-PRV-12).
pub const FOCUSED_POLL_MS: u64 = 30_000;
/// Poll interval otherwise, until the user chooses one (Settings → General, REQ-SET-21).
pub const UNFOCUSED_POLL_MS: u64 = 60_000;
/// Send-as refresh interval (REQ-PRV-23).
pub const SEND_AS_REFRESH_MS: u64 = 24 * 3600 * 1000;

/// Gmail system label ids (they are also their names).
const SYSTEM_LABELS: &[&str] =
    &["INBOX", "SENT", "DRAFT", "TRASH", "SPAM", "STARRED", "IMPORTANT", "UNREAD", "CHAT"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReauthOutcome {
    Completed,
    /// The state does not allow an auth flow (`client_invalid`): no browser was opened.
    Refused,
    /// The interactive attempt failed; the account's new state says why.
    Failed(SyncState),
}

pub struct AccountSync {
    pub account: AccountId,
    pub display_name: String,
    provider: Arc<dyn Provider>,
    store: Arc<dyn SyncStore>,
    auth: Arc<dyn AccountAuth>,
    clock: Arc<dyn Clock>,
    status: AccountStatus,
    focused: bool,
    next_due_ms: u64,
    backoff: Backoff,
    /// Pages a full sync processes per cycle (resumability is per page either way).
    pub pages_per_cycle: u32,
    /// Local DKIM/DMARC re-verification at sync (REQ-SEC-14); `None` turns it off.
    local_auth: Option<SharedTxtSource>,
    rejected: Vec<RejectedOp>,
    /// The user's chosen polling interval (REQ-SET-21): used whenever the window is not
    /// focused (hidden, closed, or in the background).
    poll_ms: u64,
}

impl AccountSync {
    pub fn new(
        account: AccountId,
        display_name: impl Into<String>,
        provider: Arc<dyn Provider>,
        store: Arc<dyn SyncStore>,
        auth: Arc<dyn AccountAuth>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let seed = account.0.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        let mut s = Self {
            account,
            display_name: display_name.into(),
            provider,
            store,
            auth,
            clock,
            status: AccountStatus::default(),
            focused: true,
            next_due_ms: 0,
            backoff: Backoff::new(1_000, 5 * 60_000, seed),
            pages_per_cycle: u32::MAX,
            local_auth: None,
            rejected: Vec::new(),
            poll_ms: UNFOCUSED_POLL_MS,
        };
        s.refresh_pending();
        if let Some(p) = s.store.full_sync(&s.account) {
            s.status.state = full_sync_state(&p);
        }
        s
    }

    /// Re-verify DKIM signatures and DMARC alignment of every newly synced message with
    /// `fini_mime::localauth::verify_at_sync`, asking `dns` for the TXT records **at sync
    /// time**, and store the result with the message (REQ-SEC-14, REQ-USR-10 (c)). Production
    /// passes `fini_mime::localauth::SystemTxtSource`; opening a message later reads the
    /// stored result and makes no lookup.
    pub fn with_local_auth(mut self, dns: SharedTxtSource) -> Self {
        self.local_auth = Some(dns);
        self
    }

    /// Operations the provider refused since the last call (oldest first). They have been
    /// removed from the outbox; the caller reverts them locally and tells the user.
    pub fn take_rejections(&mut self) -> Vec<RejectedOp> {
        std::mem::take(&mut self.rejected)
    }

    pub fn status(&self) -> &AccountStatus {
        &self.status
    }

    pub fn banner(&self) -> Option<Banner> {
        banner_for(&self.status.state, &self.display_name, &self.auth.client_id())
    }

    pub fn set_focused(&mut self, focused: bool) {
        if focused && !self.focused {
            // Pull the next poll in to the shorter interval.
            let now = self.clock.now_ms();
            self.next_due_ms = self.next_due_ms.min(now + FOCUSED_POLL_MS.min(self.poll_ms));
            self.status.next_due_ms = Some(self.next_due_ms);
        }
        self.focused = focused;
    }

    /// The interval between polls: the chosen interval (REQ-SET-21), or 30 s while the
    /// window is focused if that is sooner (REQ-PRV-12).
    pub fn poll_interval_ms(&self) -> u64 {
        if self.focused {
            FOCUSED_POLL_MS.min(self.poll_ms)
        } else {
            self.poll_ms
        }
    }

    /// Sets the chosen polling interval (fini-app passes
    /// `settings.general.poll_interval_ms()`). It applies whether the window is shown,
    /// hidden or closed (REQ-SET-21); a shorter interval pulls the next poll in.
    pub fn set_poll_interval_ms(&mut self, ms: u64) {
        self.poll_ms = ms.max(1_000);
        let now = self.clock.now_ms();
        self.next_due_ms = self.next_due_ms.min(now + self.poll_interval_ms());
        self.status.next_due_ms = Some(self.next_due_ms);
    }

    /// Builder form of [`AccountSync::set_poll_interval_ms`].
    pub fn with_poll_interval_ms(mut self, ms: u64) -> Self {
        self.set_poll_interval_ms(ms);
        self
    }

    pub fn next_due_ms(&self) -> u64 {
        self.next_due_ms
    }

    /// Makes the next `tick` run a cycle at once (Refresh, reconnect notification).
    pub fn poll_now(&mut self) {
        self.next_due_ms = 0;
    }

    fn refresh_pending(&mut self) {
        self.status.pending = self.store.outbox(&self.account).len();
    }

    // ---------------- local triage ----------------

    /// Applies label operations to the local cache at once and queues them for the
    /// provider (REQ-PLT-16). Works offline and in every auth state; nothing is dropped.
    pub fn apply_local(&mut self, ops: Vec<LabelOp>) {
        let shape = self.provider.mailbox_shape();
        for op in ops {
            for id in &op.message_ids {
                if let Some(mut m) = self.store.message(&self.account, id) {
                    for l in &op.remove {
                        m.mailboxes.remove(l);
                    }
                    for l in &op.add {
                        if shape == MailboxShape::Folder {
                            m.mailboxes = Memberships::new(shape);
                        }
                        let _ = m.mailboxes.insert(l.clone());
                    }
                    self.store.put_message(&self.account, m);
                }
            }
            self.store.enqueue(&self.account, op);
        }
        self.refresh_pending();
    }

    /// Plans a core triage delta into provider operations, resolving label names to ids
    /// from the last mailbox listing (unknown names are created at replay).
    pub fn op_for_delta(&self, d: &fini_core::LabelDelta) -> LabelOp {
        let names = self.store.label_names(&self.account);
        let by_name: HashMap<&str, &str> = names.iter().map(|(id, n)| (n.as_str(), id.as_str())).collect();
        let resolve = |l: &fini_core::Label| {
            let n = l.name();
            by_name.get(n.as_str()).map(|s| s.to_string()).unwrap_or(n)
        };
        LabelOp {
            message_ids: vec![d.message.0.clone()],
            add: d.add.iter().map(resolve).collect(),
            remove: d.remove.iter().map(resolve).collect(),
        }
    }

    /// The cached messages currently in `INBOX` (a read view served from the cache).
    pub fn inbox(&self) -> Vec<MessageMeta> {
        let mut v: Vec<_> =
            self.store.messages(&self.account).into_iter().filter(|m| m.mailboxes.contains("INBOX")).collect();
        v.sort_by(|a, b| b.internal_date_ms.cmp(&a.internal_date_ms));
        v
    }

    pub fn send_as(&self) -> Vec<SendAsAlias> {
        self.store.send_as(&self.account).0
    }

    // ---------------- the cycle ----------------

    /// Runs a cycle if one is due. Returns whether it ran.
    pub async fn tick(&mut self) -> bool {
        let now = self.clock.now_ms();
        if now < self.next_due_ms || !self.status.state.allows_network() {
            return false;
        }
        let started = now;
        let result = self.cycle().await;
        let now = self.clock.now_ms();
        match result {
            Ok(()) => {
                self.backoff.reset();
                self.status.catching_up = false;
                self.next_due_ms = now + self.poll_interval_ms();
                self.status.last_ok_ms = Some(now);
            }
            Err(e) => self.on_error(e, now),
        }
        self.refresh_pending();
        self.status.next_due_ms = Some(self.next_due_ms);
        // One line per cycle, so the log and the Sync Activity window show sync working,
        // not only failing (0.1.5 logged nothing while it worked).
        let full = self.store.full_sync(&self.account).map(|p| p.messages_fetched);
        tracing::info!(
            account = %self.account.as_str(),
            state = ?self.status.state,
            ms = now.saturating_sub(started),
            pending = self.status.pending,
            set_aside = self.status.set_aside,
            full_sync_fetched = ?full,
            next_in_s = self.next_due_ms.saturating_sub(now) / 1000,
            "sync: cycle"
        );
        true
    }

    async fn cycle(&mut self) -> Result<(), ProviderError> {
        if matches!(self.status.state, SyncState::Offline | SyncState::Error { .. }) {
            self.status.state = SyncState::Syncing;
        }
        self.flush_outbox().await?;
        let in_full_sync = self.store.full_sync(&self.account).is_some();
        if in_full_sync || self.store.cursor(&self.account).is_none() {
            self.full_sync_step().await?;
        } else {
            self.incremental().await?;
        }
        let now = self.clock.now_ms();
        let (_, at) = self.store.send_as(&self.account);
        if at.is_none_or(|t| now.saturating_sub(t) >= SEND_AS_REFRESH_MS) {
            self.refresh_send_as().await?;
        }
        if self.store.full_sync(&self.account).is_none() {
            self.status.state = SyncState::Ok;
        }
        Ok(())
    }

    fn on_error(&mut self, e: ProviderError, now: u64) {
        // Every sync failure reaches the log (REQ-PLT-23); the banner alone hid the cause.
        tracing::warn!(account = %self.account.as_str(), error = ?e, "sync: cycle failed");
        match e {
            ProviderError::Auth(f) => {
                let hint = likely_testing_expiry(now / 1000, self.auth.refresh_issued_at(), self.auth.refresh_token_expires_in());
                self.status.state = state_for_auth_failure(&f, hint);
                self.status.catching_up = false;
            }
            ProviderError::RateLimited { retry_after_ms } => {
                self.status.catching_up = true;
                if !matches!(self.status.state, SyncState::FullResync { .. }) {
                    self.status.state = SyncState::Syncing;
                }
                self.next_due_ms = now + self.backoff.next_delay(retry_after_ms);
            }
            ProviderError::Offline(_) => {
                self.status.state = SyncState::Offline;
                self.next_due_ms = now + self.poll_interval_ms();
            }
            ProviderError::CursorExpired | ProviderError::NotFound => {
                // Handled inside the cycle; reaching here means a retry is due.
                self.next_due_ms = now + self.poll_interval_ms();
            }
            ProviderError::Http { status, message } => {
                self.status.state = SyncState::Error { reason: format!("{status} {message}") };
                self.next_due_ms = now + self.backoff.next_delay(None).max(self.poll_interval_ms());
            }
            ProviderError::Protocol(m) => {
                self.status.state = SyncState::Error { reason: m };
                self.next_due_ms = now + self.backoff.next_delay(None).max(self.poll_interval_ms());
            }
        }
    }

    /// Replays the outbox in order. Consecutive identical operations go out as one bulk
    /// call (Gmail: `batchModify`, 1,000 ids each). Entries are removed only after the
    /// provider accepted them; label operations are idempotent, so a partial failure is
    /// replayed safely.
    async fn flush_outbox(&mut self) -> Result<(), ProviderError> {
        let entries = self.store.outbox(&self.account);
        let Some(last) = entries.last().map(|e| e.seq) else { return Ok(()) };
        let all: Vec<LabelOp> = entries.into_iter().map(|e| e.op).collect();
        // Resolve label names one operation at a time: a label Gmail refuses to create
        // (a permanent 4xx) sets that operation aside, like any other rejection. It must
        // not fail the cycle, or the same refusal repeats every cycle and no mail ever
        // syncs again (Patrick's 0.1.2: "Gmail returned an error (400)" forever).
        let mut originals = Vec::with_capacity(all.len());
        let mut ops = Vec::with_capacity(all.len());
        // A label Gmail refused once in this cycle is not asked for again: every change
        // that needs it is set aside at once. Patrick's 0.1.4 queue paid a label list and
        // a refused create per change, ~1.5 s each, before any mail was fetched.
        let mut refused: HashMap<String, (u16, String)> = HashMap::new();
        let total = all.len();
        for original in all {
            if let Some((status, message)) = original.add.iter().chain(original.remove.iter()).find_map(|l| refused.get(l)) {
                self.rejected.push(RejectedOp { op: original, status: *status, message: message.clone() });
                self.status.set_aside += 1;
                continue;
            }
            let mut op = vec![original.clone()];
            match self.resolve_label_names(&mut op).await {
                Ok(()) => {
                    originals.push(original);
                    ops.extend(op);
                }
                Err((label, e)) => match is_rejection(&e) {
                    Some((status, message)) => {
                        tracing::warn!(account = %self.account.as_str(), %label, status, %message, "sync: label refused, changes needing it set aside");
                        refused.insert(label, (status, message.clone()));
                        self.rejected.push(RejectedOp { op: original, status, message });
                        self.status.set_aside += 1;
                    }
                    None => return Err(e),
                },
            }
        }
        if !refused.is_empty() {
            let set_aside = total - ops.len();
            tracing::warn!(account = %self.account.as_str(), set_aside, of = total, labels = ?refused.keys().collect::<Vec<_>>(), "sync: outbox flushed with refusals");
        }
        if ops.is_empty() {
            self.store.ack(&self.account, last);
            self.refresh_pending();
            return Ok(());
        }
        match self.provider.apply_label_ops(&ops).await {
            Ok(()) => {}
            Err(e) if is_rejection(&e).is_some() => {
                // Something in the batch was refused: replay one at a time, in order, to find
                // which. A transient error part-way returns with nothing acknowledged; the
                // operations are idempotent, so the next replay is safe.
                for (op, original) in ops.iter().zip(originals) {
                    if let Err(e) = self.provider.apply_label_ops(std::slice::from_ref(op)).await {
                        match is_rejection(&e) {
                            Some((status, message)) => {
                                tracing::warn!(account = %self.account.as_str(), status, %message, "sync: change refused, set aside");
                                self.rejected.push(RejectedOp { op: original, status, message });
                                self.status.set_aside += 1;
                            }
                            None => return Err(e),
                        }
                    }
                }
            }
            Err(e) => return Err(e),
        }
        self.store.ack(&self.account, last);
        self.refresh_pending();
        Ok(())
    }

    /// REQ-SEC-14: verify the messages just synced (those with no stored result yet).
    /// The raw source is fetched for verification only and not kept here (the raw-source
    /// cache is the reader's). A fetch failure leaves the message unverified; the next sync
    /// that touches it tries again.
    async fn verify_new(&mut self, ids: &[String]) {
        let Some(dns) = self.local_auth.clone() else { return };
        for id in ids {
            if self.store.local_auth(&self.account, id).is_some() {
                continue;
            }
            let Ok(raw) = self.provider.get_raw(id).await else { continue };
            let dns = dns.clone();
            let verified = tokio::task::spawn_blocking(move || fini_mime::localauth::verify_at_sync(&raw, &*dns)).await;
            if let Ok(result) = verified {
                self.store.set_local_auth(&self.account, id, &result);
            }
        }
    }

    /// Replace label names with Gmail ids, creating labels that do not exist yet.
    /// On failure, names the label that failed.
    async fn resolve_label_names(&mut self, ops: &mut [LabelOp]) -> Result<(), (String, ProviderError)> {
        let names = self.store.label_names(&self.account);
        let mut created: HashMap<String, String> = HashMap::new();
        for op in ops.iter_mut() {
            for l in op.add.iter_mut().chain(op.remove.iter_mut()) {
                if SYSTEM_LABELS.contains(&l.as_str()) || l.starts_with("CATEGORY_") || names.contains_key(l.as_str()) {
                    continue;
                }
                if let Some(id) = created.get(l.as_str()) {
                    *l = id.clone();
                    continue;
                }
                let id = self.provider.ensure_label(l).await.map_err(|e| (l.clone(), e))?;
                created.insert(l.clone(), id.clone());
                *l = id;
            }
        }
        if !created.is_empty() {
            let mut names = names;
            names.extend(created.into_iter().map(|(n, id)| (id, n)));
            self.store.set_label_names(&self.account, names);
        }
        Ok(())
    }

    async fn refresh_labels(&mut self) -> Result<(), ProviderError> {
        let boxes = self.provider.list_mailboxes().await?;
        self.store
            .set_label_names(&self.account, boxes.into_iter().map(|b| (b.provider_mailbox_id, b.name)).collect());
        Ok(())
    }

    /// One step of a full sync: up to `pages_per_cycle` pages, saving progress after each.
    /// Messages already cached are not downloaded again.
    async fn full_sync_step(&mut self) -> Result<(), ProviderError> {
        let mut progress = match self.store.full_sync(&self.account) {
            Some(p) => p,
            None => {
                let reason = if self.store.cursor(&self.account).is_some() {
                    FullSyncReason::CursorExpired
                } else {
                    FullSyncReason::Initial
                };
                self.begin_full_sync(reason).await?
            }
        };
        self.status.state = full_sync_state(&progress);
        let mut pages = 0;
        loop {
            let page = self.provider.list_messages(progress.next_page_token.as_deref()).await?;
            // After an expired cursor, cached messages may have changed labels in the gap:
            // refetch their metadata (never bodies). An initial sync fetches only new ones.
            let refetch_cached = progress.reason == FullSyncReason::CursorExpired;
            let missing: Vec<String> = page
                .items
                .iter()
                .map(|r| r.provider_message_id.clone())
                .filter(|id| refetch_cached || self.store.message(&self.account, id).is_none())
                .collect();
            if !missing.is_empty() {
                for meta in self.provider.get_messages(&missing).await? {
                    self.store.put_message(&self.account, meta);
                }
                self.verify_new(&missing).await;
            }
            progress.pages_done += 1;
            progress.messages_fetched += missing.len() as u32;
            progress.next_page_token = page.next_page_token.clone();
            pages += 1;
            if page.next_page_token.is_none() {
                self.store.set_cursor(&self.account, Some(progress.cursor_at_start.clone()));
                self.store.set_full_sync(&self.account, None);
                return Ok(());
            }
            self.store.set_full_sync(&self.account, Some(progress.clone()));
            self.status.state = full_sync_state(&progress);
            if pages >= self.pages_per_cycle {
                return Ok(());
            }
        }
    }

    async fn begin_full_sync(&mut self, reason: FullSyncReason) -> Result<FullSyncProgress, ProviderError> {
        self.refresh_labels().await?;
        let cursor_at_start = self.provider.current_cursor().await?;
        let p = FullSyncProgress { reason, cursor_at_start, next_page_token: None, pages_done: 0, messages_fetched: 0 };
        self.store.set_full_sync(&self.account, Some(p.clone()));
        Ok(p)
    }

    async fn incremental(&mut self) -> Result<(), ProviderError> {
        let cursor = self.store.cursor(&self.account).expect("checked by caller");
        let cs = match self.provider.changes_since(&cursor).await {
            Err(ProviderError::CursorExpired) => {
                self.begin_full_sync(FullSyncReason::CursorExpired).await?;
                return self.full_sync_step().await;
            }
            other => other?,
        };
        let mut to_fetch: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut label_ids: HashSet<String> = HashSet::new();
        for ch in cs.changes {
            match ch {
                Change::MessageAdded(r) => {
                    if self.store.message(&self.account, &r.provider_message_id).is_none()
                        && seen.insert(r.provider_message_id.clone())
                    {
                        to_fetch.push(r.provider_message_id);
                    }
                }
                Change::MessageDeleted { provider_message_id } => {
                    self.store.remove_message(&self.account, &provider_message_id)
                }
                Change::LabelsAdded { provider_message_id, mailbox_ids } => {
                    label_ids.extend(mailbox_ids.iter().cloned());
                    if let Some(mut m) = self.store.message(&self.account, &provider_message_id) {
                        for l in mailbox_ids {
                            let _ = m.mailboxes.insert(l);
                        }
                        self.store.put_message(&self.account, m);
                    }
                }
                Change::LabelsRemoved { provider_message_id, mailbox_ids } => {
                    if let Some(mut m) = self.store.message(&self.account, &provider_message_id) {
                        for l in &mailbox_ids {
                            m.mailboxes.remove(l);
                        }
                        self.store.put_message(&self.account, m);
                    }
                }
            }
        }
        if !to_fetch.is_empty() {
            for meta in self.provider.get_messages(&to_fetch).await? {
                self.store.put_message(&self.account, meta);
            }
            self.verify_new(&to_fetch).await;
        }
        let known = self.store.label_names(&self.account);
        if label_ids.iter().any(|l| !known.contains_key(l) && !SYSTEM_LABELS.contains(&l.as_str())) {
            self.refresh_labels().await?;
        }
        self.store.set_cursor(&self.account, Some(cs.new_cursor));
        Ok(())
    }

    /// Imports the send-as list (on add, daily, and from the Refresh button).
    pub async fn refresh_send_as(&mut self) -> Result<(), ProviderError> {
        let aliases = self.provider.list_send_as().await?;
        self.store.set_send_as(&self.account, aliases, self.clock.now_ms());
        Ok(())
    }

    /// `fini.reauth_account`. Refused without opening a browser when the client itself
    /// is invalid (REQ-PRV-30). On success, queued writes replay at once (REQ-PRV-10).
    pub async fn reauthenticate(&mut self) -> ReauthOutcome {
        if matches!(self.status.state, SyncState::ClientInvalid { .. }) {
            return ReauthOutcome::Refused;
        }
        match self.auth.reauthenticate().await {
            Ok(()) => {
                self.status.state = SyncState::Syncing;
                self.backoff.reset();
                self.next_due_ms = 0;
                self.tick().await;
                ReauthOutcome::Completed
            }
            Err(ReauthError::Refused(f)) => {
                self.status.state = state_for_auth_failure(&f, false);
                ReauthOutcome::Failed(self.status.state.clone())
            }
            Err(ReauthError::NotCompleted(_)) => ReauthOutcome::Failed(self.status.state.clone()),
        }
    }
}

fn full_sync_state(p: &FullSyncProgress) -> SyncState {
    match p.reason {
        FullSyncReason::CursorExpired => {
            SyncState::FullResync { pages_done: p.pages_done, messages_fetched: p.messages_fetched }
        }
        FullSyncReason::Initial => SyncState::Syncing,
    }
}

/// All accounts. Each account syncs independently: one account's failure never stops
/// another's (REQ-PLT-18).
#[derive(Default)]
pub struct SyncManager {
    pub accounts: Vec<AccountSync>,
}

impl SyncManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, a: AccountSync) {
        self.accounts.push(a);
    }

    pub fn get_mut(&mut self, id: &AccountId) -> Option<&mut AccountSync> {
        self.accounts.iter_mut().find(|a| &a.account == id)
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.accounts.iter_mut().for_each(|a| a.set_focused(focused));
    }

    /// The chosen polling interval for every account (REQ-SET-21).
    pub fn set_poll_interval_ms(&mut self, ms: u64) {
        self.accounts.iter_mut().for_each(|a| a.set_poll_interval_ms(ms));
    }

    pub async fn tick_all(&mut self) {
        for a in &mut self.accounts {
            a.tick().await;
        }
    }
}

/// Drives a manager in real time: a tick every second.
pub async fn run(manager: Arc<tokio::sync::Mutex<SyncManager>>) {
    let mut iv = tokio::time::interval(std::time::Duration::from_secs(1));
    loop {
        iv.tick().await;
        manager.lock().await.tick_all().await;
    }
}
