//! Where one account's provider results come from: the provider-neutral
//! [`SearchSource`] trait. The Gmail adapter (`users.threads.list` with `q`,
//! 07 "Provider-native search", then `threads.get` / `messages.get` with
//! `format=metadata`) is wired by the provider layer, not this crate (D120).

use async_trait::async_trait;
use riffle_core::ids::{AccountId, MessageId, ThreadId};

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
