//! How Fini talks to Gmail (REQ-PRV-39, REQ-PRV-40, REQ-PRV-43), against the local mock
//! Gmail (127.0.0.1:0). Every request the mock receives is logged, so these count calls
//! and quota units. No network, no real credentials.

use fini_gmail::mock::{fixtures, MockGmail};
use fini_gmail::pace::{units_for, with_priority, Pacer, Priority, DEFAULT_UNITS_PER_SEC, GMAIL_QUOTA_UNITS_PER_SEC};
use fini_gmail::provider::plan_batch_modify;
use fini_gmail::{http_client, GmailProvider, GoogleCredentials, GoogleOAuthClient};
use fini_core::secret::MemorySecretStore;
use fini_core::{SecretStore, SecretValue};
use fini_provider::model::{AccountId, LabelOp};
use fini_provider::{Provider, ProviderError};
use std::sync::Arc;
use std::time::{Duration, Instant};

const CLIENT_ID: &str = "000000000000-test.example";
const SECRET: &str = "test-secret";

fn provider(mock: &Arc<MockGmail>) -> GmailProvider {
    mock.register_client(CLIENT_ID, SECRET);
    let secrets = Arc::new(MemorySecretStore::new());
    let key = fini_gmail::onboarding::refresh_token_key(&AccountId::new("acct-1"));
    let rt = mock.issue_refresh_token(CLIENT_ID);
    secrets.put(&key, &SecretValue::from(rt.as_str())).unwrap();
    let creds = Arc::new(GoogleCredentials::new(GoogleOAuthClient::new(CLIENT_ID, SECRET).unwrap(), secrets, key));
    GmailProvider::new(http_client(), mock.endpoints(), creds, "pat@example.com")
}

/// Quota units of the Gmail API calls the mock saw (token requests are not Gmail calls).
fn api_calls(mock: &MockGmail) -> Vec<(tokio::time::Instant, u32)> {
    mock.requests()
        .into_iter()
        .filter_map(|r| r.path.strip_prefix("/gmail/v1/users/me/").map(|p| (r.at, units_for(&r.method, p))))
        .collect()
}

#[test]
fn prv_39_production_budget_is_60_percent_of_quota() {
    assert_eq!(DEFAULT_UNITS_PER_SEC, 150);
    assert_eq!(fini_gmail::GoogleEndpoints::default().units_per_sec, 150);
    assert_eq!(GMAIL_QUOTA_UNITS_PER_SEC, 250);
}

/// The pacer keeps the account under Gmail's quota: 100 `messages.get` (500 units) at the
/// production budget take the time the budget says, and no second ever carries more
/// than Gmail's 250 units.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prv_39_pacer_keeps_quota_units_under_budget() {
    let mock = MockGmail::start_empty().await;
    let ids = mock.add_synthetic(100, "example.org");
    let p = provider(&mock).with_pacer(Arc::new(Pacer::new(DEFAULT_UNITS_PER_SEC)));
    mock.clear_requests();
    let t0 = Instant::now();
    let metas = p.get_messages(&ids).await.unwrap();
    let took = t0.elapsed().as_secs_f64();
    assert_eq!(metas.len(), 100);
    // 500 units, 75 of them from the bucket's burst: ≥ 425 / 150 s.
    assert!(took >= 2.7, "500 units in {took:.2}s: faster than 150 units/s");
    let calls = api_calls(&mock);
    let units: u32 = calls.iter().map(|(_, u)| *u).sum();
    assert_eq!(units, 500);
    // Every sliding one-second window stays under Gmail's quota.
    for (i, (start, _)) in calls.iter().enumerate() {
        let window: u32 = calls[i..].iter().take_while(|(t, _)| t.duration_since(*start) < Duration::from_secs(1)).map(|(_, u)| *u).sum();
        assert!(window <= GMAIL_QUOTA_UNITS_PER_SEC, "{window} units in one second");
    }
    // Counted for the sync log (REQ-PRV-39).
    let usage = p.api_usage().unwrap();
    assert_eq!((usage.calls, usage.units), (100, 500));
}

/// Backfill never starves interactive work: while a backfill saturates the budget, a
/// message the user opens is fetched at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prv_39_backfill_never_starves_an_interactive_fetch() {
    let mock = MockGmail::start_empty().await;
    let ids = mock.add_synthetic(300, "example.org");
    let p = Arc::new(provider(&mock).with_pacer(Arc::new(Pacer::new(500))));
    let bp = p.clone();
    let backfill_ids = ids[1..].to_vec();
    let backfill = tokio::spawn(async move {
        let t0 = Instant::now();
        with_priority(Priority::Backfill, bp.get_messages(&backfill_ids)).await.unwrap();
        t0.elapsed()
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    let t0 = Instant::now();
    let raw = p.get_raw(&ids[0]).await.unwrap();
    let waited = t0.elapsed();
    assert!(!raw.is_empty());
    let backfill_took = backfill.await.unwrap();
    // 1,495 backfill units at 500/s take ~3 s; the interactive fetch waited for at most
    // the refill of its own 5 units plus the backfill's call in flight.
    assert!(backfill_took >= Duration::from_secs(2), "{backfill_took:?}");
    assert!(waited < Duration::from_millis(500), "interactive fetch waited {waited:?} behind the backfill");
}

/// A 429 with Retry-After stops every call of the account for that long.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prv_39_429_with_retry_after_waits_that_long() {
    let mock = MockGmail::start_empty().await;
    let ids = mock.add_synthetic(2, "example.org");
    let p = provider(&mock);
    p.get_raw(&ids[0]).await.unwrap(); // sign in first
    mock.script(Some("GET"), &format!("messages/{}", ids[0]), 429, fixtures::ERROR_429, Some(2), 1);
    let e = p.get_raw(&ids[0]).await.unwrap_err();
    assert_eq!(e, ProviderError::RateLimited { retry_after_ms: Some(2000) });
    mock.clear_requests();
    let t0 = Instant::now();
    p.get_raw(&ids[1]).await.unwrap();
    assert!(t0.elapsed() >= Duration::from_millis(1900), "next call went after {:?}", t0.elapsed());
}

/// `ensure_label` reads the cached label list; `labels.list` runs once, and again only
/// for a label the cache does not know (REQ-PRV-43).
#[tokio::test]
async fn prv_43_ensure_label_lists_labels_once() {
    let mock = MockGmail::start().await;
    let p = provider(&mock);
    let names: Vec<String> = p.list_mailboxes().await.unwrap().into_iter().filter(|m| m.kind == fini_provider::model::MailboxKind::User).map(|m| m.name).collect();
    assert!(!names.is_empty());
    mock.clear_requests();
    for _ in 0..3 {
        for n in &names {
            p.ensure_label(n).await.unwrap();
        }
    }
    assert_eq!(mock.count("GET", "/labels"), 0, "known labels come from the cache");
    // A new label: one list on the miss, then its `Fini` parent and the label are
    // created (REQ-TRI-14), and both are cached.
    p.ensure_label("fini/class/critical").await.unwrap();
    p.ensure_label("fini/class/critical").await.unwrap();
    assert_eq!(mock.count("GET", "/labels"), 1);
    assert_eq!(mock.count("POST", "/labels"), 2);
}

/// A first sync's classification writes, one per message and alternating classes,
/// become one `batchModify` per class (50 units each), not one per message (REQ-PRV-40).
#[test]
fn prv_40_classification_writes_coalesce_per_class() {
    let classes = ["fini/class/critical", "fini/class/important", "fini/class/notification", "fini/class/marketing"];
    let ops: Vec<LabelOp> = (0..400)
        .map(|i| LabelOp { message_ids: vec![format!("m{i}")], add: vec![classes[i % 4].into()], remove: vec![] })
        .collect();
    let reqs = plan_batch_modify(&ops);
    assert_eq!(reqs.len(), 4, "one batchModify per class");
    assert!(reqs.iter().all(|r| r.ids.len() == 100));
}

/// Coalescing never reorders one message's changes: Done, Undone, Done ends archived.
#[test]
fn prv_40_coalescing_keeps_each_message_in_order() {
    let done = |id: &str| LabelOp { message_ids: vec![id.into()], add: vec![], remove: vec!["INBOX".into()] };
    let undone = |id: &str| LabelOp { message_ids: vec![id.into()], add: vec!["INBOX".into()], remove: vec![] };
    let reqs = plan_batch_modify(&[done("a"), done("b"), undone("a"), done("c"), done("a")]);
    // Replaying the plan on one message's labels must end without INBOX.
    let mut inbox = true;
    for r in &reqs {
        if r.ids.contains(&"a".to_string()) {
            if r.add_label_ids.contains(&"INBOX".to_string()) {
                inbox = true;
            }
            if r.remove_label_ids.contains(&"INBOX".to_string()) {
                inbox = false;
            }
        }
    }
    assert!(!inbox, "{reqs:?}");
    // b and c still share one call with a's first Done.
    assert_eq!(reqs.len(), 3, "{reqs:?}");
}

/// A write Gmail refuses (a label deleted in Gmail web) clears the label cache, so the
/// next `ensure_label` lists again and recreates the label (REQ-PRV-43).
#[tokio::test]
async fn prv_43_refused_write_clears_the_label_cache() {
    let mock = MockGmail::start().await;
    let p = provider(&mock);
    let id = p.ensure_label("fini/class/critical").await.unwrap();
    mock.clear_requests();
    mock.script(Some("POST"), "batchModify", 400, r#"{"error":{"code":400,"message":"Invalid label","errors":[{"reason":"invalidArgument"}]}}"#, None, 1);
    let op = LabelOp { message_ids: vec!["18c1a0000000a001".into()], add: vec![id], remove: vec![] };
    assert!(p.apply_label_ops(&[op]).await.is_err());
    p.ensure_label("fini/class/critical").await.unwrap();
    assert_eq!(mock.count("GET", "/labels"), 1, "listed again after the refusal");
}
