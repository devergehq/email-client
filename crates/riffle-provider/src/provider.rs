//! `trait Provider`: read, sync, labels and drafts. No send method (D32, REQ-PLT-24).

use crate::auth_errors::AuthFailure;
use crate::model::*;
use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    /// Token rejected or refresh failed; the classification decides the account state.
    #[error("auth: {0:?}")]
    Auth(AuthFailure),
    /// 429 / `rateLimitExceeded` / `userRateLimitExceeded` (REQ-PRV-28).
    #[error("rate limited")]
    RateLimited { retry_after_ms: Option<u64> },
    /// The incremental cursor is no longer valid (Gmail `history.list` 404) (REQ-PRV-13).
    #[error("sync cursor expired")]
    CursorExpired,
    #[error("not found")]
    NotFound,
    /// No connection could be made (the `offline` state, not an auth problem).
    #[error("offline: {0}")]
    Offline(String),
    #[error("http {status}: {message}")]
    Http { status: u16, message: String },
    #[error("protocol: {0}")]
    Protocol(String),
}

pub type ProviderResult<T> = Result<T, ProviderError>;

#[async_trait]
pub trait Provider: Send + Sync {
    fn kind(&self) -> ProviderKind;

    fn mailbox_shape(&self) -> MailboxShape {
        self.kind().mailbox_shape()
    }

    // ---- read ----
    async fn list_mailboxes(&self) -> ProviderResult<Vec<Mailbox>>;
    /// One page of message references, newest first (full sync).
    async fn list_messages(&self, page_token: Option<&str>) -> ProviderResult<Page<MessageRef>>;
    /// Metadata for the given messages (batched by the implementation).
    async fn get_messages(&self, ids: &[String]) -> ProviderResult<Vec<MessageMeta>>;
    /// The raw RFC 5322 bytes of one message, fetched on demand.
    async fn get_raw(&self, id: &str) -> ProviderResult<Vec<u8>>;

    // ---- sync ----
    /// The provider's current cursor, taken *before* a full sync starts.
    async fn current_cursor(&self) -> ProviderResult<SyncCursor>;
    /// Changes since `cursor`; `Err(CursorExpired)` when it has aged out.
    async fn changes_since(&self, cursor: &SyncCursor) -> ProviderResult<ChangeSet>;

    // ---- labels ----
    /// The provider operations for one triage verb (02 D5 table), without applying them.
    fn translate(&self, message_id: &str, verb: &TriageVerb) -> LabelOp;
    /// Applies label ops. Implementations batch (Gmail: `batchModify`, up to 1,000 ids per call).
    async fn apply_label_ops(&self, ops: &[LabelOp]) -> ProviderResult<()>;
    /// Ensures a user label exists, returning its provider id.
    async fn ensure_label(&self, name: &str) -> ProviderResult<String>;

    // ---- drafts ----
    async fn list_drafts(&self) -> ProviderResult<Vec<Draft>>;
    async fn create_draft(&self, content: &DraftContent) -> ProviderResult<Draft>;
    async fn update_draft(&self, draft_id: &str, content: &DraftContent) -> ProviderResult<Draft>;
    async fn delete_draft(&self, draft_id: &str) -> ProviderResult<()>;

    // ---- identities ----
    async fn list_send_as(&self) -> ProviderResult<Vec<SendAsAlias>>;

    // ---- triage state record (02 D6, REQ-PRV-34) ----
    /// The JSON body of the account's hidden state record, if one exists.
    async fn read_state_record(&self) -> ProviderResult<Option<serde_json::Value>>;
    /// Replaces the state record with `body`.
    async fn write_state_record(&self, body: &serde_json::Value) -> ProviderResult<()>;
}
