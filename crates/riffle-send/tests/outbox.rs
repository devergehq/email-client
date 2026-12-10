//! REQ-PLT-17: offline sends wait in a visible, cancellable Outbox and are sent on reconnect
//! only when less than 24 hours old. Gmail is a local mock server; nothing leaves the machine.

use std::sync::Arc;

use riffle_core::{HumanCaller, OutgoingMessage, SendError};
use riffle_send::mock::{offline_url, MockGmail, StaticTokens};
use riffle_send::{GmailSendProvider, Outbox, OutboxState};

const HOUR_MS: i64 = 60 * 60 * 1000;

fn msg(subject: &str) -> OutgoingMessage {
    OutgoingMessage {
        account: "acct-gmail".into(),
        draft: None,
        thread: None,
        rfc822: format!("From: me@example.com\r\nTo: you@example.com\r\nSubject: {subject}\r\n\r\nbody\r\n").into_bytes(),
    }
}

#[tokio::test]
async fn plt_17_offline_send_waits_in_outbox_cancellable_then_sent_on_reconnect() {
    let human = HumanCaller::for_tests();
    let tokens = Arc::new(StaticTokens("ya29.fake"));
    let offline = GmailSendProvider::with_base_url(offline_url(), tokens.clone());
    let t0 = 1_800_000_000_000i64;

    // Sent while offline: the send fails transiently, so it is queued and visible.
    let first = riffle_core::send(&human, &offline, msg("one")).await;
    assert!(matches!(first, Err(SendError::Transient(_))));
    let mut outbox = Outbox::default();
    let a = outbox.enqueue(&human, msg("one"), t0);
    let b = outbox.enqueue(&human, msg("two"), t0 + 1);
    let c = outbox.enqueue(&human, msg("three"), t0 + 2);
    assert_eq!(outbox.items().len(), 3);
    assert!(outbox.items().iter().all(|i| i.state == OutboxState::Pending));

    // Still offline: a flush keeps everything, in order.
    let r = outbox.flush(&human, &offline, t0 + HOUR_MS).await;
    assert_eq!(r.retry, vec![a]);
    assert!(r.sent.is_empty());
    assert_eq!(outbox.len(), 3);

    // Cancelled from the Outbox before it was sent.
    assert!(outbox.cancel(b).is_some());
    assert_eq!(outbox.len(), 2);

    // Reconnect within 24 hours: the remaining two go to Gmail Sent; the cancelled one never does.
    let gmail = MockGmail::start();
    let online = GmailSendProvider::with_base_url(gmail.url.clone(), tokens);
    let r = outbox.flush(&human, &online, t0 + 2 * HOUR_MS).await;
    assert_eq!(r.sent.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![a, c]);
    assert!(outbox.is_empty());
    let raws: Vec<String> = gmail.sent_raw().into_iter().map(|b| String::from_utf8(b).unwrap()).collect();
    assert_eq!(raws.len(), 2);
    assert!(raws[0].contains("Subject: one"));
    assert!(raws[1].contains("Subject: three"));
    assert!(gmail.sent().iter().all(|s| s.authorization == "Bearer ya29.fake"));
}

#[tokio::test]
async fn plt_17_send_queued_over_24_hours_asks_send_now_instead_of_sending() {
    let human = HumanCaller::for_tests();
    let gmail = MockGmail::start();
    let online = GmailSendProvider::with_base_url(gmail.url.clone(), Arc::new(StaticTokens("ya29.fake")));
    let t0 = 1_800_000_000_000i64;
    let mut outbox = Outbox::default();
    let stale = outbox.enqueue(&human, msg("stale"), t0);
    let fresh = outbox.enqueue(&human, msg("fresh"), t0 + 2 * HOUR_MS);

    let r = outbox.flush(&human, &online, t0 + 25 * HOUR_MS).await;
    assert_eq!(r.awaiting_confirmation, vec![stale]);
    assert_eq!(r.sent.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![fresh]);
    assert_eq!(gmail.sent().len(), 1, "the stale message was not sent");
    assert_eq!(outbox.items()[0].state, OutboxState::AwaitingConfirmation);
    assert_eq!(outbox.items()[0].label(), "Send now?");

    // Later flushes do not send it on their own either.
    outbox.flush(&human, &online, t0 + 26 * HOUR_MS).await;
    assert_eq!(gmail.sent().len(), 1);

    // The user confirms: it is sent.
    assert!(outbox.confirm(&human, stale));
    let r = outbox.flush(&human, &online, t0 + 26 * HOUR_MS).await;
    assert_eq!(r.sent.len(), 1);
    assert_eq!(gmail.sent().len(), 2);
    assert!(outbox.is_empty());
}

#[tokio::test]
async fn plt_17_gmail_send_maps_draft_thread_and_errors() {
    let human = HumanCaller::for_tests();
    let gmail = MockGmail::start();
    let p = GmailSendProvider::with_base_url(gmail.url.clone(), Arc::new(StaticTokens("ya29.fake")));
    let mut reply = msg("re");
    reply.thread = Some("thread-9".into());
    let receipt = riffle_core::send(&human, &p, reply).await.unwrap();
    assert_eq!(receipt.thread.as_str(), "thread-9");
    let mut draft = msg("draft");
    draft.draft = Some("r-123".into());
    riffle_core::send(&human, &p, draft).await.unwrap();
    let sent = gmail.sent();
    assert_eq!(sent[1].path, "/gmail/v1/users/me/drafts/send");
    assert_eq!(sent[1].body["id"], "r-123");

    *gmail.fail_status.lock().unwrap() = Some(401);
    assert_eq!(riffle_core::send(&human, &p, msg("x")).await, Err(SendError::AuthExpired));
    *gmail.fail_status.lock().unwrap() = Some(400);
    assert!(matches!(riffle_core::send(&human, &p, msg("x")).await, Err(SendError::Rejected(m)) if m.contains("mock failure")));
    *gmail.fail_status.lock().unwrap() = Some(503);
    assert!(matches!(riffle_core::send(&human, &p, msg("x")).await, Err(SendError::Transient(_))));
}
