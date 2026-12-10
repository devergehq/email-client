//! The Gmail adapter for the search and attachment source traits, over
//! Gmail's REST API through `GmailProvider`'s credentials and endpoints.
//! It lives with the tests because riffle-app may not depend on a provider
//! crate (D120, REQ-PRV-01); the app wires the same traits to the provider
//! layer. Tests include it with `#[path = "support/gmail.rs"] mod gmail;`.
#![allow(dead_code)]

use async_trait::async_trait;
use base64::Engine as _;
use riffle_app::attachments::download::{AttachmentSource, FetchError};
use riffle_app::search::source::{ErrorKind, Hit, Page, SearchError, SearchSource};
use riffle_core::ids::{AccountId, MessageId, ThreadId};
use riffle_gmail::GmailProvider;
use serde::Deserialize;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Gmail over its REST API.
pub struct GmailSource {
    pub account: AccountId,
    pub provider: Arc<GmailProvider>,
    pub http: reqwest::Client,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ThreadsList {
    #[serde(default)]
    threads: Vec<ThreadRef>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct ThreadRef {
    id: String,
}

#[derive(Deserialize, Default)]
struct ThreadGet {
    #[serde(default)]
    messages: Vec<Msg>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
struct Msg {
    id: String,
    thread_id: String,
    #[serde(default)]
    snippet: String,
    internal_date: Option<String>,
    payload: Option<Payload>,
}

#[derive(Deserialize, Default, Clone)]
struct Payload {
    #[serde(default)]
    headers: Vec<Header>,
}

#[derive(Deserialize, Default, Clone)]
struct Header {
    name: String,
    value: String,
}

impl GmailSource {
    pub fn new(account: AccountId, provider: Arc<GmailProvider>) -> Self {
        Self { account, provider, http: riffle_gmail::http_client() }
    }

    fn hit(&self, m: &Msg) -> Hit {
        let h = |n: &str| m.payload.as_ref().and_then(|p| p.headers.iter().find(|x| x.name.eq_ignore_ascii_case(n))).map(|x| x.value.clone()).unwrap_or_default();
        Hit {
            account: self.account.clone(),
            thread: ThreadId::new(m.thread_id.clone()),
            message: MessageId::new(m.id.clone()),
            date_ms: m.internal_date.as_deref().and_then(|d| d.parse().ok()).unwrap_or(0),
            subject: h("Subject"),
            from: h("From"),
            snippet: m.snippet.clone(),
        }
    }

    /// A bearer token for the account (refreshing as needed).
    pub async fn token(&self) -> Result<String, SearchError> {
        self.provider.credentials().access_token(&self.http, self.provider.endpoints()).await.map_err(|e| match e {
            riffle_gmail::oauth::TokenError::Auth(f) => SearchError { kind: ErrorKind::Auth, reason: format!("{f:?}") },
            riffle_gmail::oauth::TokenError::Offline(s) => SearchError { kind: ErrorKind::Offline, reason: s },
            other => SearchError { kind: ErrorKind::Other, reason: format!("{other:?}") },
        })
    }

    pub async fn get(&self, path: &str, query: &[(&str, String)]) -> Result<String, SearchError> {
        let mut retried = false;
        loop {
            let token = self
                .provider
                .credentials()
                .access_token(&self.http, self.provider.endpoints())
                .await
                .map_err(|e| match e {
                    riffle_gmail::oauth::TokenError::Auth(f) => SearchError { kind: ErrorKind::Auth, reason: format!("{f:?}") },
                    riffle_gmail::oauth::TokenError::Offline(s) => SearchError { kind: ErrorKind::Offline, reason: s },
                    other => SearchError { kind: ErrorKind::Other, reason: format!("{other:?}") },
                })?;
            let url = self.provider.endpoints().api.join(&format!("/gmail/v1/users/me/{path}")).map_err(|e| SearchError { kind: ErrorKind::Other, reason: e.to_string() })?;
            let resp = self
                .http
                .get(url)
                .bearer_auth(token)
                .query(query)
                .send()
                .await
                .map_err(|e| SearchError { kind: ErrorKind::Offline, reason: e.to_string() })?;
            let status = resp.status();
            let body = resp.text().await.map_err(|e| SearchError { kind: ErrorKind::Offline, reason: e.to_string() })?;
            if status.is_success() {
                return Ok(body);
            }
            if status.as_u16() == 401 {
                self.provider.credentials().invalidate().await;
                if !retried {
                    retried = true;
                    continue;
                }
                return Err(SearchError { kind: ErrorKind::Auth, reason: "the account's access was revoked".into() });
            }
            return Err(SearchError { kind: ErrorKind::Other, reason: format!("HTTP {}", status.as_u16()) });
        }
    }

    fn metadata_query() -> Vec<(&'static str, String)> {
        vec![
            ("format", "metadata".to_string()),
            ("metadataHeaders", "Subject".into()),
            ("metadataHeaders", "From".into()),
            ("metadataHeaders", "Date".into()),
        ]
    }
}

fn protocol(e: serde_json::Error) -> SearchError {
    SearchError { kind: ErrorKind::Other, reason: format!("unexpected response: {e}") }
}

#[async_trait]
impl SearchSource for GmailSource {
    async fn threads(&self, q: &str, page_token: Option<&str>, max: u32) -> Result<Page, SearchError> {
        let mut query = vec![("q", q.to_string()), ("maxResults", max.to_string())];
        if let Some(t) = page_token {
            query.push(("pageToken", t.to_string()));
        }
        let list: ThreadsList = serde_json::from_str(&self.get("threads", &query).await?).map_err(protocol)?;
        let gets = list.threads.iter().map(|t| async move {
            let body = self.get(&format!("threads/{}", t.id), &Self::metadata_query()).await?;
            let th: ThreadGet = serde_json::from_str(&body).map_err(protocol)?;
            Ok::<_, SearchError>(th.messages.iter().max_by_key(|m| m.internal_date.as_deref().and_then(|d| d.parse::<i64>().ok()).unwrap_or(0)).map(|m| self.hit(m)))
        });
        let mut hits = vec![];
        for r in futures::future::join_all(gets).await {
            if let Some(h) = r? {
                hits.push(h);
            }
        }
        Ok(Page { hits, next: list.next_page_token })
    }

    async fn messages(&self, ids: &[String]) -> Result<Vec<Hit>, SearchError> {
        let mut out = vec![];
        for chunk in ids.chunks(50) {
            let gets = chunk.iter().map(|id| async move {
                let body = self.get(&format!("messages/{id}"), &Self::metadata_query()).await?;
                let m: Msg = serde_json::from_str(&body).map_err(protocol)?;
                Ok::<_, SearchError>(self.hit(&m))
            });
            for r in futures::future::join_all(gets).await {
                out.push(r?);
            }
        }
        Ok(out)
    }
}


#[async_trait]
impl AttachmentSource for GmailSource {
    fn ranged(&self) -> bool {
        false
    }

    async fn message_full(&self, id: &str) -> Result<Value, SearchError> {
        let body = self.get(&format!("messages/{id}"), &[("format", "full".to_string())]).await?;
        serde_json::from_str(&body).map_err(|e| SearchError { kind: ErrorKind::Other, reason: e.to_string() })
    }

    async fn fetch(&self, message: &str, part: &str, _offset: u64, progress: &(dyn Fn(u64) + Send + Sync), cancel: &AtomicBool) -> Result<Vec<u8>, FetchError> {
        let token = self.token().await.map_err(|e| FetchError::Failed(e.reason))?;
        let url = self
            .provider
            .endpoints()
            .api
            .join(&format!("/gmail/v1/users/me/messages/{message}/attachments/{part}"))
            .map_err(|e| FetchError::Failed(e.to_string()))?;
        let mut resp = self.http.get(url).bearer_auth(token).send().await.map_err(|e| FetchError::Interrupted(e.to_string()))?;
        let status = resp.status();
        if status.is_server_error() {
            return Err(FetchError::Interrupted(format!("HTTP {}", status.as_u16())));
        }
        if !status.is_success() {
            return Err(FetchError::Failed(format!("HTTP {}", status.as_u16())));
        }
        let mut json = Vec::new();
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(FetchError::Cancelled);
            }
            match resp.chunk().await {
                Ok(Some(c)) => {
                    json.extend_from_slice(&c);
                    // base64 carries 3 bytes per 4 characters.
                    progress(json.len() as u64 * 3 / 4);
                }
                Ok(None) => break,
                Err(e) => return Err(FetchError::Interrupted(e.to_string())),
            }
        }
        let v: Value = serde_json::from_slice(&json).map_err(|e| FetchError::Interrupted(format!("truncated body: {e}")))?;
        let data = v.get("data").and_then(Value::as_str).ok_or_else(|| FetchError::Interrupted("no data".into()))?;
        base64::engine::general_purpose::URL_SAFE
            .decode(data)
            .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(data))
            .map_err(|e| FetchError::Failed(e.to_string()))
    }
}

