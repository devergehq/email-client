//! Where one account's provider results come from. The Gmail source calls
//! `users.threads.list` with `q` (07 "Provider-native search") and
//! `users.threads.get` / `users.messages.get` with `format=metadata`, through
//! the account's [`riffle_gmail::GmailProvider`] credentials.

use async_trait::async_trait;
use riffle_core::ids::{AccountId, MessageId, ThreadId};
use riffle_gmail::GmailProvider;
use serde::Deserialize;
use std::sync::Arc;

/// Each provider request asks for 50 threads (REQ-SRC-26).
pub const PAGE_SIZE: u32 = 50;

/// One result row: a thread, described by its newest matching message.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub account: AccountId,
    pub thread: ThreadId,
    pub message: MessageId,
    pub date_ms: i64,
    pub subject: String,
    pub from: String,
    pub snippet: String,
}

impl Hit {
    /// The de-duplication key: provider ids are unique per account.
    pub fn key(&self) -> (AccountId, ThreadId) {
        (self.account.clone(), self.thread.clone())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub hits: Vec<Hit>,
    pub next: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Auth,
    Offline,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchError {
    pub kind: ErrorKind,
    pub reason: String,
}

impl SearchError {
    /// The text of the error chip (REQ-SRC-05).
    pub fn chip(&self) -> String {
        match self.kind {
            ErrorKind::Auth => format!("Sign-in failed: {}", self.reason),
            ErrorKind::Offline => format!("Offline: {}", self.reason),
            ErrorKind::Other => self.reason.clone(),
        }
    }
}

#[async_trait]
pub trait SearchSource: Send + Sync {
    /// One page of threads matching `q`, newest first.
    async fn threads(&self, q: &str, page_token: Option<&str>, max: u32) -> Result<Page, SearchError>;
    /// Metadata for specific messages (the `agent:` path), batched by 50.
    async fn messages(&self, ids: &[String]) -> Result<Vec<Hit>, SearchError>;
}

/// Gmail over its REST API.
pub struct GmailSource {
    pub account: AccountId,
    pub(crate) provider: Arc<GmailProvider>,
    pub(crate) http: reqwest::Client,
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
    pub(crate) async fn token(&self) -> Result<String, SearchError> {
        self.provider.credentials().access_token(&self.http, self.provider.endpoints()).await.map_err(|e| match e {
            riffle_gmail::oauth::TokenError::Auth(f) => SearchError { kind: ErrorKind::Auth, reason: format!("{f:?}") },
            riffle_gmail::oauth::TokenError::Offline(s) => SearchError { kind: ErrorKind::Offline, reason: s },
            other => SearchError { kind: ErrorKind::Other, reason: format!("{other:?}") },
        })
    }

    pub(crate) async fn get(&self, path: &str, query: &[(&str, String)]) -> Result<String, SearchError> {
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
