//! The running integration: riffle-sync's `AccountSync` per account, the
//! rules `Pipeline` inside `riffle_triage::Triage`, and the label path back
//! from triage to sync's outbox.
//!
//! Two halves share one [`Hub`]:
//! - [`Integration`] owns the sync engines and runs on the async executor
//!   (`tick` does network I/O);
//! - the UI holds the `Arc<Hub>` and changes `Hub::triage` directly, so a
//!   triage action is applied in the same frame (REQ-USR-08). The hub's lock
//!   is only ever held for in-memory work, never across an await.

use super::item::{labels_of, mail_item, NoDns};
use super::tap::{RejectedOp, RejectionTap, Rejections};
use riffle_core::ids::{AccountId, MessageId, ThreadId};
use riffle_core::label::Label;
use riffle_core::triage::LabelDelta;
use riffle_mime::localauth::{LocalAuthResult, TxtSource};
use riffle_platform::badge::{BadgeController, MailClass as BadgeClass, UnreadCounts};
use riffle_provider::model::LabelOp;
use riffle_provider::Provider;
use riffle_sync::auth::{AccountAuth, Clock};
use riffle_sync::{AccountStatus, AccountSync, ReauthOutcome, SyncState, SyncStore};
use riffle_triage::queue::{LabelSink, ProviderError as QueueError, Rejection};
use riffle_triage::{AccountFilter, AccountHealth, AccountInfo, BadgeSource, NotificationRequest, ThreadKey, Triage, View};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Posts a system notification (REQ-TRI-42). riffle-platform has no
/// notification-posting call yet; the app installs one when it does.
pub trait Notifier: Send {
    fn post(&mut self, n: &NotificationRequest);
}

/// Records notifications (tests, and the app until the platform call exists).
#[derive(Default, Clone)]
pub struct RecordingNotifier(pub Arc<Mutex<Vec<NotificationRequest>>>);

impl Notifier for RecordingNotifier {
    fn post(&mut self, n: &NotificationRequest) {
        self.0.lock().unwrap().push(n.clone());
    }
}

/// Requests from the UI to the sync side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// `riffle.reauth_account` (REQ-PRV-10).
    Reauth(AccountId),
    /// Refresh: poll every account now.
    PollNow,
}

/// State both halves read. Lock order: `triage` before `badge`.
pub struct Hub {
    pub triage: Mutex<Triage>,
    pub badge: Mutex<Option<BadgeController>>,
    /// Each account's sync status, for the sidebar and banners (REQ-USR-14).
    pub status: Mutex<BTreeMap<AccountId, AccountStatus>>,
    /// Local DKIM/DMARC results stored at sync (shown by the metadata panel).
    pub local_auth: Mutex<HashMap<MessageId, LocalAuthResult>>,
    pub cmds: Mutex<Vec<Cmd>>,
    /// The outcome of each re-authentication, for the UI and tests.
    pub reauth_log: Mutex<Vec<(AccountId, ReauthOutcome)>>,
    /// Bumped whenever the model changes; the UI mirrors on change.
    pub generation: AtomicU64,
}

impl Hub {
    pub fn new(triage: Triage) -> Arc<Hub> {
        Arc::new(Hub {
            triage: Mutex::new(triage),
            badge: Mutex::new(None),
            status: Mutex::default(),
            local_auth: Mutex::default(),
            cmds: Mutex::default(),
            reauth_log: Mutex::default(),
            generation: AtomicU64::new(1),
        })
    }

    pub fn bump(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    pub fn request(&self, c: Cmd) {
        self.cmds.lock().unwrap().push(c);
    }

    /// Push the Dock badge for the current model (REQ-TRI-29).
    pub fn update_badge(&self) {
        let t = self.triage.lock().unwrap();
        let mut b = self.badge.lock().unwrap();
        if let Some(b) = b.as_mut() {
            let (classes, counts) = badge_inputs(&t);
            let _ = b.set_classes(&classes, counts);
        }
    }
}

/// The badge classes for `general.badge` and the counts to feed them, so the
/// controller's label equals `Inbox::badge(source)` (REQ-TRI-29, REQ-TRI-40).
pub fn badge_inputs(t: &Triage) -> (Vec<BadgeClass>, UnreadCounts) {
    let c = t.inbox.sidebar_counts(&AccountFilter::All);
    let classes = match t.settings.badge {
        BadgeSource::None => vec![],
        BadgeSource::CriticalOnly => vec![BadgeClass::Critical],
        BadgeSource::CriticalAndImportant => vec![BadgeClass::Critical, BadgeClass::Important],
        BadgeSource::AllInbox => vec![BadgeClass::Critical, BadgeClass::Important, BadgeClass::Notification, BadgeClass::Marketing],
    };
    let counts = UnreadCounts {
        critical: (c.critical + t.inbox.screener_possibly_critical()) as u32,
        important: c.view(&View::Important) as u32,
        notification: c.view(&View::OtherNotifications) as u32,
        marketing: c.view(&View::OtherMarketing) as u32,
    };
    (classes, counts)
}

/// One local change sent to the outbox, kept until sync acknowledges it so a
/// refusal can be reverted.
#[derive(Clone, Debug)]
struct Pending {
    message: MessageId,
    add: BTreeSet<Label>,
    remove: BTreeSet<Label>,
}

/// One account: its sync engine and what the integration remembers about it.
pub struct Linked {
    pub sync: AccountSync,
    provider: Arc<dyn Provider>,
    store: Arc<dyn SyncStore>,
    rejections: Rejections,
    /// Provider labels last mirrored into triage, per provider message id.
    seen: HashMap<String, BTreeSet<Label>>,
    pending: Vec<Pending>,
    connected: bool,
    own: Vec<String>,
}

impl Linked {
    fn names(&self) -> HashMap<String, String> {
        self.store.label_names(&self.sync.account)
    }

    fn refresh_seen(&mut self, ids: &[String]) {
        let names = self.names();
        for id in ids {
            if let Some(m) = self.store.message(&self.sync.account, id) {
                self.seen.insert(id.clone(), labels_of(&m, &names));
            }
        }
    }
}

/// riffle-triage's queue drains into this: every batch becomes one label
/// operation in riffle-sync's durable outbox (REQ-PLT-16), applied to the
/// local cache at once. The provider's answer comes back later through
/// [`RejectionTap`]; a refusal reverts the change (REQ-TRI-24).
pub struct OutboxSink<'a> {
    pub accounts: &'a mut BTreeMap<AccountId, Linked>,
}

impl LabelSink for OutboxSink<'_> {
    fn batch_modify(&mut self, account: &AccountId, ids: &[MessageId], add: &BTreeSet<Label>, remove: &BTreeSet<Label>) -> Result<(), QueueError> {
        let Some(l) = self.accounts.get_mut(account) else {
            return Err(QueueError::Rejected { status: 404, message: format!("no account {account:?}") });
        };
        if ids.is_empty() {
            return Ok(());
        }
        let probe = LabelDelta { message: ids[0].clone(), add: add.clone(), remove: remove.clone() };
        let mut op = l.sync.op_for_delta(&probe);
        op.message_ids = ids.iter().map(|m| m.0.clone()).collect();
        l.sync.apply_local(vec![op]);
        for m in ids {
            l.pending.push(Pending { message: m.clone(), add: add.clone(), remove: remove.clone() });
        }
        let ids: Vec<String> = ids.iter().map(|m| m.0.clone()).collect();
        l.refresh_seen(&ids);
        Ok(())
    }
}

/// Map a sync state to the inbox's health line (REQ-TRI-30, REQ-USR-14).
pub fn health_of(s: &SyncState) -> AccountHealth {
    match s {
        SyncState::NeedsReauth { .. } => AccountHealth::AuthNeeded,
        SyncState::BlockedByAdmin { .. } => AccountHealth::Error("blocked by admin".into()),
        SyncState::ClientInvalid { .. } => AccountHealth::Error("OAuth client invalid".into()),
        SyncState::Error { reason } => AccountHealth::Error(reason.clone()),
        _ => AccountHealth::Healthy,
    }
}

pub struct Integration {
    pub hub: Arc<Hub>,
    pub accounts: BTreeMap<AccountId, Linked>,
    dns: Box<dyn TxtSource + Send>,
    notifier: Box<dyn Notifier>,
}

impl Integration {
    pub fn new(triage: Triage) -> Self {
        Integration { hub: Hub::new(triage), accounts: BTreeMap::new(), dns: Box::new(NoDns), notifier: Box::new(RecordingNotifier::default()) }
    }

    pub fn with_dns(mut self, dns: Box<dyn TxtSource + Send>) -> Self {
        self.dns = dns;
        self
    }

    pub fn with_notifier(mut self, n: Box<dyn Notifier>) -> Self {
        self.notifier = n;
        self
    }

    /// Add an account. The provider is wrapped in a [`RejectionTap`] so the
    /// sync engine reports refused label changes back.
    pub fn add_account(&mut self, info: AccountInfo, provider: Arc<dyn Provider>, store: Arc<dyn SyncStore>, auth: Arc<dyn AccountAuth>, clock: Arc<dyn Clock>) {
        let id = info.account.id.clone();
        let own = vec![info.account.email.clone()];
        let (tap, rejections) = RejectionTap::new(provider);
        let tap: Arc<dyn Provider> = tap;
        let sync = AccountSync::new(id.clone(), info.account.display_name.clone(), tap.clone(), store.clone(), auth, clock);
        self.hub.status.lock().unwrap().insert(id.clone(), sync.status().clone());
        self.hub.triage.lock().unwrap().add_account(info);
        self.accounts.insert(id, Linked { sync, provider: tap, store, rejections, seen: HashMap::new(), pending: vec![], connected: false, own });
        self.hub.bump();
    }

    /// One pass: run UI requests, drain triage's queue into the outboxes,
    /// tick every account's sync, revert refused changes, mirror remote label
    /// changes and ingest new mail through the rules pipeline.
    pub async fn tick(&mut self, now_ms: i64) {
        let cmds = std::mem::take(&mut *self.hub.cmds.lock().unwrap());
        for c in cmds {
            match c {
                Cmd::Reauth(a) => self.reauthenticate(&a).await,
                Cmd::PollNow => self.accounts.values_mut().for_each(|l| l.sync.poll_now()),
            }
        }
        self.flush(now_ms);
        let ids: Vec<AccountId> = self.accounts.keys().cloned().collect();
        for id in ids {
            let l = self.accounts.get_mut(&id).unwrap();
            l.sync.tick().await;
            self.after_sync(&id, now_ms).await;
        }
        self.hub.update_badge();
        self.hub.bump();
    }

    /// Drain triage's provider queue into sync's outboxes.
    pub fn flush(&mut self, now_ms: i64) {
        let mut t = self.hub.triage.lock().unwrap();
        let mut sink = OutboxSink { accounts: &mut self.accounts };
        let r = t.sync_queue(now_ms, &mut sink, usize::MAX);
        if !r.rejections.is_empty() {
            drop(t);
            self.hub.bump();
        }
    }

    /// `riffle.reauth_account`: the sync engine's interactive sign-in, after
    /// which queued writes replay at once (REQ-PRV-10).
    pub async fn reauthenticate(&mut self, account: &AccountId) {
        let Some(l) = self.accounts.get_mut(account) else { return };
        let outcome = l.sync.reauthenticate().await;
        self.hub.reauth_log.lock().unwrap().push((account.clone(), outcome));
        self.after_sync(account, 0).await;
    }

    async fn after_sync(&mut self, id: &AccountId, now_ms: i64) {
        let l = self.accounts.get_mut(id).unwrap();
        // 1. Refused changes: revert locally and in the cache, raise a banner.
        let refused: Vec<RejectedOp> = std::mem::take(&mut *l.rejections.lock().unwrap());
        if !refused.is_empty() {
            Self::revert(&self.hub, l, refused);
        }
        if l.sync.status().pending == 0 {
            l.pending.clear();
        }
        // 2. Status for the sidebar and the inbox-zero state.
        let status = l.sync.status().clone();
        {
            let mut t = self.hub.triage.lock().unwrap();
            if let Some(a) = t.inbox.account_mut(id) {
                a.health = health_of(&status.state);
                if status.state == SyncState::Ok {
                    a.last_sync_ms = Some(now_ms);
                }
            }
        }
        self.hub.status.lock().unwrap().insert(id.clone(), status);
        // 3. New mail and remote label changes.
        let names = l.names();
        let cached = l.store.messages(id);
        let mut fresh = vec![];
        let mut changed: Vec<(MessageId, BTreeSet<Label>, BTreeSet<Label>)> = vec![];
        for m in &cached {
            let now = labels_of(m, &names);
            match l.seen.get(&m.provider_message_id) {
                None => fresh.push(m.clone()),
                Some(before) if *before != now => {
                    let add = now.difference(before).cloned().collect();
                    let remove = before.difference(&now).cloned().collect();
                    changed.push((MessageId::new(m.provider_message_id.clone()), add, remove));
                    l.seen.insert(m.provider_message_id.clone(), now);
                }
                _ => {}
            }
        }
        let mut items = vec![];
        for m in &fresh {
            let raw = l.provider.get_raw(&m.provider_message_id).await.ok();
            items.push(mail_item(id, m, &names, raw.as_deref(), self.dns.as_ref()));
            l.seen.insert(m.provider_message_id.clone(), labels_of(m, &names));
        }
        let mut posted: Vec<NotificationRequest> = vec![];
        {
            let mut t = self.hub.triage.lock().unwrap();
            for (message, add, remove) in changed {
                t.inbox.apply_delta(id, &LabelDelta { message, add, remove });
            }
            let mut auth = self.hub.local_auth.lock().unwrap();
            for it in &items {
                if let Some(a) = &it.local_auth {
                    auth.insert(it.item.message.id.clone(), a.clone());
                }
            }
            drop(auth);
            if !l.connected && !items.is_empty() {
                // First connection: seed the Screener from history, classify
                // what is already in the inbox without screening it (REQ-TRI-17).
                let history: Vec<_> = items.iter().map(|i| i.item.message.clone()).collect();
                let all: Vec<_> = items.into_iter().map(|i| i.item).collect();
                t.connect_account(id, &history, all, &l.own, now_ms);
            } else {
                for it in items {
                    let out = t.ingest(it.item, now_ms);
                    posted.extend(out.notification);
                }
            }
            if !cached.is_empty() {
                l.connected = true;
            }
        }
        for n in &posted {
            self.notifier.post(n);
        }
    }

    fn revert(hub: &Hub, l: &mut Linked, refused: Vec<RejectedOp>) {
        let account = l.sync.account.clone();
        let mut t = hub.triage.lock().unwrap();
        for r in refused {
            let mut threads: BTreeSet<ThreadKey> = BTreeSet::new();
            let mut revert = vec![];
            for id in &r.op.message_ids {
                let mid = MessageId::new(id.clone());
                let Some(pos) = l.pending.iter().rposition(|p| p.message == mid) else { continue };
                let p = l.pending.remove(pos);
                let inverse = LabelDelta { message: mid.clone(), add: p.remove.clone(), remove: p.add.clone() };
                t.inbox.apply_delta(&account, &inverse);
                if let Some(m) = t.inbox.message(&riffle_triage::MessageKey { account: account.clone(), message: mid.clone() }) {
                    threads.insert(ThreadKey { account: account.clone(), thread: m.thread_id.clone() });
                }
                // The cache took the change optimistically; put it back.
                if let Some(mut cached) = l.store.message(&account, id) {
                    for x in &p.add {
                        cached.mailboxes.remove(&x.name());
                        if let Some(lid) = id_for(&l.store.label_names(&account), x) {
                            cached.mailboxes.remove(&lid);
                        }
                    }
                    for x in &p.remove {
                        let lid = id_for(&l.store.label_names(&account), x).unwrap_or_else(|| x.name());
                        let _ = cached.mailboxes.insert(lid);
                    }
                    l.store.put_message(&account, cached);
                }
                revert.push((account.clone(), inverse));
            }
            l.refresh_seen(&r.op.message_ids);
            if !threads.is_empty() {
                let rej = Rejection { op: 0, label: "the change".into(), status: r.status, message: r.message.clone(), threads: threads.into_iter().collect(), revert };
                t.banners.push(rej.banner());
            }
        }
        drop(t);
        hub.bump();
    }

    /// Cached provider labels of one message (tests).
    pub fn cached_labels(&self, account: &AccountId, id: &str) -> BTreeSet<Label> {
        let Some(l) = self.accounts.get(account) else { return BTreeSet::new() };
        l.store.message(account, id).map(|m| labels_of(&m, &l.names())).unwrap_or_default()
    }

    /// Outbox entries still waiting for the provider.
    pub fn outbox_len(&self, account: &AccountId) -> usize {
        self.accounts.get(account).map(|l| l.store.outbox(account).len()).unwrap_or(0)
    }
}

fn id_for(names: &HashMap<String, String>, l: &Label) -> Option<String> {
    let n = l.name();
    names.iter().find(|(_, v)| **v == n).map(|(k, _)| k.clone())
}

/// The thread key for a shell thread id, if triage knows it.
pub fn key_for(t: &Triage, thread: &ThreadId) -> Option<ThreadKey> {
    t.inbox.thread_keys().find(|k| &k.thread == thread).cloned()
}

#[allow(dead_code)]
fn _assert_send() {
    fn s<T: Send>() {}
    s::<Integration>();
    s::<LabelOp>();
}
