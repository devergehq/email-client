//! Mirror the triage model into the shell's `Mailbox`, which every shell
//! view (reader, menus, palette, sidebar, footer) reads. The shell's list
//! fixture is replaced by this: after a mirror, `Mailbox::rows` lists the
//! synced, classified threads (REQ-USR-01, REQ-USR-02).

use super::engine::Hub;
use crate::state::mailbox::{AccountEntry, Health, Mailbox};
use riffle_core::mail::Thread;
use riffle_sync::SyncState;
use riffle_triage::Triage;

/// The shell's health for a sync state (10 "States", REQ-USR-14).
pub fn shell_health(s: &SyncState) -> Health {
    match s {
        SyncState::Ok | SyncState::Syncing => Health::Ok,
        SyncState::FullResync { pages_done, messages_fetched } => Health::FirstSync { done: *messages_fetched, total: *messages_fetched + *pages_done },
        SyncState::NeedsReauth { .. } => Health::AuthExpired,
        SyncState::BlockedByAdmin { .. } | SyncState::ClientInvalid { .. } => Health::ProviderError { status: 403, retry_in: 0 },
        SyncState::Error { reason } => Health::ProviderError { status: reason.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0), retry_in: 0 },
        SyncState::Offline => Health::Paused,
    }
}

/// Rebuild the mailbox's accounts, threads and messages from the hub.
pub fn mirror(hub: &Hub, mb: &mut Mailbox) {
    let t = hub.triage.lock().unwrap();
    let status = hub.status.lock().unwrap().clone();
    for id in hub.removed.lock().unwrap().iter() {
        mb.accounts.retain(|a| a.id() != id);
        let _ = mb.registry.remove(id);
    }
    mirror_triage(&t, mb);
    for a in &mut mb.accounts {
        if let Some(s) = status.get(a.id()) {
            a.health = shell_health(&s.state);
        }
    }
    mb.online = status.is_empty() || status.values().any(|s| s.state != SyncState::Offline);
}

/// The triage half of [`mirror`] (no sync status).
pub fn mirror_triage(t: &Triage, mb: &mut Mailbox) {
    for info in t.inbox.accounts.values() {
        let id = &info.account.id;
        if mb.registry.get(id).is_none() {
            mb.registry.add(id.clone(), info.account.provider, info.account.email.clone(), info.short_name.clone());
        }
        let last_sync = info.last_sync_ms.map(|_| "now".to_string());
        match mb.account_mut(id) {
            Some(e) => {
                e.account = info.account.clone();
                e.short_label = info.short_name.clone();
                if last_sync.is_some() {
                    e.last_sync = last_sync;
                }
                e.health = match info.health {
                    riffle_triage::AccountHealth::AuthNeeded => Health::AuthExpired,
                    _ => e.health.clone(),
                };
            }
            None => mb.accounts.push(AccountEntry {
                account: info.account.clone(),
                short_label: info.short_name.clone(),
                color: 0,
                health: Health::Ok,
                last_sync,
                labels: vec![],
                trash: 0,
                spam: 0,
            }),
        }
    }
    mb.screener_allowed = t.inbox.accounts.values().map(|i| (i.account.id.clone(), t.screener.allowed_count(&i.account.id))).collect();
    mb.threads.clear();
    mb.messages.clear();
    mb.possibly_critical.clear();
    for k in t.inbox.thread_keys() {
        let Some(st) = t.inbox.thread(k) else { continue };
        let msgs = t.inbox.thread_messages(k);
        let Some(latest) = msgs.iter().max_by_key(|m| m.date_ms) else { continue };
        mb.threads.push(Thread {
            id: k.thread.clone(),
            account_id: k.account.clone(),
            subject: latest.subject.clone(),
            messages: st.messages.clone(),
            class_override: st.class_override,
            last_date_ms: t.inbox.sort_time(k),
        });
        for m in msgs {
            mb.messages.insert(m.id.clone(), m.clone());
        }
        if t.inbox.possibly_critical(k) {
            mb.possibly_critical.insert(k.thread.clone());
        }
    }
    // The shell keeps no undo of its own while triage owns the loop.
    mb.redo.clear();
    mb.reindex();
}
