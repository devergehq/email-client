//! Attachment downloads (06 "Download progress and resume", REQ-ATT-21):
//! progress and cancel for anything over 5 MB; on Gmail, which has no ranged
//! download, a dropped download restarts from zero automatically, up to 3
//! times with backoff, and the chip says "Restarted". Providers with ranged
//! download resume from the last offset. Bytes only ever reach the encrypted
//! cache once complete, so a cancel leaves no partial file anywhere.

use crate::search::source::{ErrorKind, GmailSource, SearchError};
use async_trait::async_trait;
use base64::Engine as _;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Downloads over this size show progress and a cancel control.
pub const PROGRESS_OVER: u64 = 5 * 1024 * 1024;
pub const MAX_RESTARTS: u32 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    /// The connection dropped or the server failed; worth retrying.
    Interrupted(String),
    Cancelled,
    Failed(String),
}

/// A provider's attachment bytes.
#[async_trait]
pub trait AttachmentSource: Send + Sync {
    /// Whether a dropped download can resume at an offset (Gmail: no).
    fn ranged(&self) -> bool;
    /// The full message structure (Gmail `format=full`), for metadata at sync.
    async fn message_full(&self, id: &str) -> Result<Value, SearchError>;
    /// Bytes from `offset` (always 0 when not ranged). `progress` receives the
    /// bytes received so far of this attempt.
    async fn fetch(&self, message: &str, part: &str, offset: u64, progress: &(dyn Fn(u64) + Send + Sync), cancel: &AtomicBool) -> Result<Vec<u8>, FetchError>;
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

/// What the chip shows while a download runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Progress { received: u64, total: u64 },
    /// A dropped Gmail download started again from zero.
    Restarted(u32),
    Resumed { from: u64 },
}

impl Event {
    pub fn chip_text(&self) -> String {
        match self {
            Event::Progress { received, total } => format!("{}%", if *total == 0 { 0 } else { received * 100 / total }),
            Event::Restarted(_) => "Restarted".into(),
            Event::Resumed { .. } => "Resumed".into(),
        }
    }
}

/// Whether a download of `size` shows progress and a cancel control.
pub fn shows_progress(size: u64) -> bool {
    size > PROGRESS_OVER
}

/// Download one attachment's bytes.
pub async fn download(
    src: &dyn AttachmentSource,
    message: &str,
    part: &str,
    size: u64,
    events: &(dyn Fn(Event) + Send + Sync),
    cancel: &AtomicBool,
    backoff: Duration,
) -> Result<Vec<u8>, FetchError> {
    let report = shows_progress(size);
    let mut have: Vec<u8> = vec![];
    let mut restarts = 0;
    loop {
        let offset = if src.ranged() { have.len() as u64 } else { 0 };
        let base = offset;
        let progress = |n: u64| {
            if report {
                events(Event::Progress { received: (base + n).min(size), total: size });
            }
        };
        match src.fetch(message, part, offset, &progress, cancel).await {
            Ok(bytes) => {
                if src.ranged() {
                    have.extend(bytes);
                    return Ok(have);
                }
                return Ok(bytes);
            }
            Err(FetchError::Interrupted(why)) => {
                if cancel.load(Ordering::SeqCst) {
                    return Err(FetchError::Cancelled);
                }
                if restarts >= MAX_RESTARTS {
                    return Err(FetchError::Failed(why));
                }
                restarts += 1;
                if src.ranged() {
                    events(Event::Resumed { from: have.len() as u64 });
                } else {
                    have.clear();
                    events(Event::Restarted(restarts));
                }
                tokio::time::sleep(backoff * restarts).await;
            }
            Err(e) => return Err(e),
        }
    }
}
