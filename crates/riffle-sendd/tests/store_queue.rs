//! REQ-PLT-25 over the real store: the app schedules a send into the SQLCipher queue and
//! quits; `riffle-sendd`'s run takes writer.lock, opens the store on that lock
//! (`StoreQueue`), refreshes an access token from the Keychain's refresh token, sends the due
//! message through riffle-send, records the result in the store, and releases the lock.

use std::sync::Arc;

use riffle_core::secret::MemorySecretStore;
use riffle_core::{HumanCaller, OutgoingMessage, SecretStore, SecretValue};
use riffle_gmail::mock::MockGmail as GoogleMock;
use riffle_gmail::onboarding::{refresh_token_key, GoogleClientRegistry};
use riffle_gmail::GoogleOAuthClient;
use riffle_platform::fake::FakePlatform;
use riffle_platform::lock::WriterLock;
use riffle_platform::ServiceStatus;
use riffle_send::mock::MockGmail as SendMock;
use riffle_send::GmailSendProvider;
use riffle_sendd::{run, GoogleTokens, RunOutcome, StoreQueue};
use riffle_store::queue::ScheduledRow;
use riffle_store::{Store, StorePaths};

const MIN_MS: i64 = 60_000;

#[tokio::test]
async fn plt_25_sendd_sends_due_send_from_the_store_queue_and_records_it() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = StorePaths { data_dir: tmp.path().join("Application Support/Riffle"), cache_dir: tmp.path().join("Caches/Riffle") };
    let secrets = Arc::new(MemorySecretStore::new());
    let google = GoogleMock::start().await;
    google.register_client("cid.example", "csecret");
    GoogleClientRegistry::new(&*secrets).set_shared(&GoogleOAuthClient::new("cid.example", "csecret").unwrap());
    secrets.put(&refresh_token_key(&"acct-gmail".into()), &SecretValue::from(google.issue_refresh_token("cid.example").as_str())).unwrap();

    let now = 1_800_000_000_000i64;
    // The app schedules three sends and quits.
    {
        let app = Store::open(paths.clone(), &*secrets).unwrap();
        for (id, due) in [("s1", now - MIN_MS), ("late", now - 20 * MIN_MS), ("future", now + 60 * MIN_MS)] {
            app.schedule_send(&ScheduledRow {
                id: id.into(),
                provider: "gmail".into(),
                message: OutgoingMessage { account: "acct-gmail".into(), draft: Some(format!("draft-{id}").as_str().into()), thread: None, rfc822: vec![] },
                due_at_ms: due,
            })
            .unwrap();
        }
    }

    let send = SendMock::start();
    let provider = GmailSendProvider::with_base_url(send.url.clone(), Arc::new(GoogleTokens::with_endpoints(secrets.clone(), google.endpoints())));
    let platform = FakePlatform::default();
    platform.state.lock().unwrap().send_agent = ServiceStatus::Enabled;
    let human = HumanCaller::for_tests();
    let dyn_secrets: Arc<dyn SecretStore> = secrets.clone();
    let r = run(&paths.data_dir, |lock| StoreQueue::open(paths.clone(), &*dyn_secrets, lock), &human, &provider, &platform, now).await.unwrap();
    assert_eq!(r, RunOutcome::Ran { sent: vec!["s1".into()], overdue: vec!["late".into()], failed: vec![], retry: vec![], remaining: 2 });
    let sent = send.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].body["id"], "draft-s1");
    // The access token came from a refresh against Google's token endpoint.
    assert!(google.requests().iter().any(|q| q.path == "/token"));
    // The lock was released with the run; the app reopens and sees the results.
    assert!(WriterLock::try_acquire(&paths.data_dir).unwrap().is_some());
    let app = Store::open(paths.clone(), &*secrets).unwrap();
    assert!(app.due_sends(now).unwrap().is_empty(), "s1 sent, late left overdue for the app");
    assert_eq!(app.remaining_scheduled("gmail").unwrap(), 2);
    let events = app.events().unwrap();
    assert!(events.iter().any(|(k, d)| k == "scheduled_sent" && d.starts_with("s1: ")), "{events:?}");
    assert!(events.iter().any(|(k, d)| k == "scheduled_overdue" && d == "late"), "{events:?}");
    // A send remains (the future one and the overdue one): the agent stays registered.
    assert_eq!(platform.state.lock().unwrap().send_agent, ServiceStatus::Enabled);
}
