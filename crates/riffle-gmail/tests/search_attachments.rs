//! GmailProvider's search and attachment methods (07, 06) against the local
//! mock Gmail server (127.0.0.1:0), with scripted `threads.list`,
//! `threads.get`, `messages.get format=full` and `attachments.get` answers.
//! The request log is the evidence. No network.

use base64::Engine as _;
use riffle_core::secret::MemorySecretStore;
use riffle_core::{SecretStore, SecretValue};
use riffle_gmail::mock::MockGmail;
use riffle_gmail::{http_client, onboarding, GmailProvider, GoogleCredentials, GoogleOAuthClient};
use riffle_provider::model::{AccountId, AttachmentFetchError};
use riffle_provider::Provider;
use serde_json::json;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

const CLIENT_ID: &str = "000000000000-test.example";
const SECRET: &str = "test-secret";

async fn provider() -> (Arc<MockGmail>, GmailProvider) {
    let mock = MockGmail::start_empty().await;
    mock.register_client(CLIENT_ID, SECRET);
    let secrets = Arc::new(MemorySecretStore::new());
    let key = onboarding::refresh_token_key(&AccountId::new("acct-1"));
    secrets.put(&key, &SecretValue::from(mock.issue_refresh_token(CLIENT_ID).as_str())).unwrap();
    let creds = Arc::new(GoogleCredentials::new(GoogleOAuthClient::new(CLIENT_ID, SECRET).unwrap(), secrets, key));
    let p = GmailProvider::new(http_client(), mock.endpoints(), creds, "pat@example.com");
    (mock, p)
}

fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE.encode(b)
}

fn api(mock: &MockGmail, needle: &str) -> Vec<(String, String)> {
    mock.requests().into_iter().filter(|r| r.path.contains(needle)).map(|r| (r.path, r.query)).collect()
}

#[tokio::test]
async fn src_03_search_threads_sends_q_and_pages() {
    let (mock, p) = provider().await;
    let body = json!({"threads": [{"id": "t2"}, {"id": "t1"}], "nextPageToken": "NEXT"}).to_string();
    mock.script(Some("GET"), "/threads", 200, &body, None, 1);
    let page = p.search_threads("from:alice has:attachment", None, 50).await.unwrap();
    assert_eq!(page.items, vec!["t2", "t1"]);
    assert_eq!(page.next_page_token.as_deref(), Some("NEXT"));
    mock.script(Some("GET"), "/threads", 200, &json!({"resultSizeEstimate": 0}).to_string(), None, 1);
    let last = p.search_threads("from:alice has:attachment", Some("NEXT"), 50).await.unwrap();
    assert!(last.items.is_empty() && last.next_page_token.is_none());
    let reqs = api(&mock, "/gmail/v1/users/me/threads");
    assert_eq!(reqs.len(), 2);
    let q0 = url::form_urlencoded::parse(reqs[0].1.as_bytes()).into_owned().collect::<Vec<_>>();
    assert!(q0.contains(&("q".into(), "from:alice has:attachment".into())), "{q0:?}");
    assert!(q0.contains(&("maxResults".into(), "50".into())));
    assert!(reqs[1].1.contains("pageToken=NEXT"));
}

#[tokio::test]
async fn src_02_thread_meta_reads_every_message_of_a_thread() {
    let (mock, p) = provider().await;
    let msg = |id: &str, date: i64, subj: &str| {
        json!({"id": id, "threadId": "t1", "labelIds": ["INBOX", "UNREAD"], "snippet": format!("snip {id}"), "internalDate": date.to_string(),
               "payload": {"headers": [{"name": "From", "value": "Alice <alice@example.com>"}, {"name": "Subject", "value": subj}]}})
    };
    let body = json!({"id": "t1", "messages": [msg("m1", 1_000, "Plan"), msg("m2", 2_000, "Re: Plan")]}).to_string();
    mock.script(Some("GET"), "/threads/t1", 200, &body, None, 1);
    let metas = p.thread_meta("t1").await.unwrap();
    assert_eq!(metas.len(), 2);
    assert_eq!(metas[1].provider_message_id, "m2");
    assert_eq!(metas[1].provider_thread_id, "t1");
    assert_eq!(metas[1].subject.as_deref(), Some("Re: Plan"));
    assert_eq!(metas[1].from.as_ref().unwrap().email, "alice@example.com");
    assert_eq!(metas[1].internal_date_ms, 2_000);
    let reqs = api(&mock, "/threads/t1");
    assert!(reqs[0].1.contains("format=metadata"), "{:?}", reqs[0]);
}

#[tokio::test]
async fn att_01_message_parts_lists_attachments_without_bytes() {
    let (mock, p) = provider().await;
    let html = "<p>Logo <img src=\"cid:logo1\"></p>";
    let m = json!({
        "id": "m1", "threadId": "t1", "internalDate": "1700000000000",
        "payload": {"mimeType": "multipart/mixed", "filename": "", "headers": [
            {"name": "From", "value": "Billing <billing@vendor.example>"}, {"name": "Subject", "value": "Invoice"}],
          "parts": [
            {"partId": "0", "mimeType": "multipart/related", "filename": "", "headers": [], "body": {"size": 0}, "parts": [
                {"partId": "0.0", "mimeType": "text/html", "filename": "", "headers": [], "body": {"size": html.len(), "data": b64(html.as_bytes())}},
                {"partId": "0.1", "mimeType": "image/png", "filename": "logo.png",
                 "headers": [{"name": "Content-ID", "value": "<logo1>"}, {"name": "Content-Disposition", "value": "inline"}],
                 "body": {"attachmentId": "ATT-logo", "size": 4000}}]},
            {"partId": "1", "mimeType": "application/pdf", "filename": "Q3 report.pdf",
             "headers": [{"name": "Content-Disposition", "value": "attachment; filename=\"Q3 report.pdf\""}],
             "body": {"attachmentId": "ATT-pdf", "size": 2097152}}]}
    });
    mock.script(Some("GET"), "/messages/m1", 200, &m.to_string(), None, 1);
    let parts = p.message_parts("m1").await.unwrap();
    assert_eq!(parts.provider_thread_id, "t1");
    assert_eq!(parts.from, "Billing <billing@vendor.example>");
    assert_eq!(parts.subject, "Invoice");
    assert_eq!(parts.internal_date_ms, 1_700_000_000_000);
    assert_eq!(parts.html.as_deref(), Some(html));
    assert_eq!(parts.parts.len(), 2);
    let logo = &parts.parts[0];
    assert_eq!((logo.filename.as_str(), logo.attachment_id.as_str(), logo.inline, logo.content_id.as_deref()), ("logo.png", "ATT-logo", true, Some("logo1")));
    let pdf = &parts.parts[1];
    assert_eq!((pdf.filename.as_str(), pdf.mime_type.as_str(), pdf.size, pdf.inline), ("Q3 report.pdf", "application/pdf", 2_097_152, false));
    assert!(api(&mock, "/attachments/").is_empty(), "no attachment bytes fetched");
    assert!(api(&mock, "/messages/m1")[0].1.contains("format=full"));
    assert!(!p.ranged_attachments(), "Gmail has no ranged download");
}

#[tokio::test]
async fn att_21_fetch_attachment_progress_cancel_and_interrupted() {
    let (mock, p) = provider().await;
    let bytes: Vec<u8> = (0..6 * 1024 * 1024).map(|i| (i * 7 % 253) as u8).collect();
    let full = json!({"size": bytes.len(), "data": b64(&bytes)}).to_string();
    let never = AtomicBool::new(false);

    // Complete, with progress.
    mock.script(Some("GET"), "/attachments/A1", 200, &full, None, 1);
    let seen = AtomicU64::new(0);
    let calls = AtomicU64::new(0);
    let got = p
        .fetch_attachment("m1", "A1", 0, &|n| {
            seen.store(n, Ordering::SeqCst);
            calls.fetch_add(1, Ordering::SeqCst);
        }, &never)
        .await
        .unwrap();
    assert_eq!(got, bytes);
    assert!(calls.load(Ordering::SeqCst) > 1, "progress reported as bytes arrive");
    assert!(seen.load(Ordering::SeqCst) >= bytes.len() as u64, "progress reaches the size");

    // Interrupted: a body cut off mid-way, and a server error.
    mock.script(Some("GET"), "/attachments/A1", 200, &full[..full.len() / 2], None, 1);
    assert!(matches!(p.fetch_attachment("m1", "A1", 0, &|_| {}, &never).await, Err(AttachmentFetchError::Interrupted(_))));
    mock.script(Some("GET"), "/attachments/A1", 503, "{}", None, 1);
    assert!(matches!(p.fetch_attachment("m1", "A1", 0, &|_| {}, &never).await, Err(AttachmentFetchError::Interrupted(_))));
    // A missing attachment is a failure, not worth retrying.
    mock.script(Some("GET"), "/attachments/A1", 404, "{}", None, 1);
    assert!(matches!(p.fetch_attachment("m1", "A1", 0, &|_| {}, &never).await, Err(AttachmentFetchError::Failed(_))));

    // Cancel mid-download.
    mock.script(Some("GET"), "/attachments/A1", 200, &full, None, 1);
    let cancel = AtomicBool::new(false);
    let r = p
        .fetch_attachment("m1", "A1", 0, &|n| {
            if n > 1024 * 1024 {
                cancel.store(true, Ordering::SeqCst);
            }
        }, &cancel)
        .await;
    assert_eq!(r, Err(AttachmentFetchError::Cancelled));
    assert_eq!(api(&mock, "/gmail/v1/users/me/messages/m1/attachments/A1").len(), 5);
}
