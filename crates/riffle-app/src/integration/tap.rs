//! A `Provider` decorator that turns riffle-sync's all-or-nothing outbox
//! flush into per-operation results.
//!
//! riffle-sync replays the outbox as one `apply_label_ops` call and keeps
//! every entry on any error, so one operation Gmail refuses (a 4xx) would
//! block the queue forever and never reach triage. This tap applies the
//! batch; when it fails with a client error it applies the operations one by
//! one, records each refused one in [`Rejections`] and reports success for
//! it, so sync acknowledges it and moves on. Transient errors (429, 5xx,
//! offline, auth) pass through unchanged and sync keeps retrying.

use async_trait::async_trait;
use riffle_provider::model::{ChangeSet, Draft, DraftContent, LabelOp, Mailbox, MessageMeta, MessageRef, Page, SendAsAlias, SyncCursor, TriageVerb};
use riffle_provider::{Provider, ProviderError, ProviderKind, ProviderResult};
use std::sync::{Arc, Mutex};

/// One operation the provider refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectedOp {
    pub op: LabelOp,
    pub status: u16,
    pub message: String,
}

/// Shared log of refused operations, drained by the integration each tick.
pub type Rejections = Arc<Mutex<Vec<RejectedOp>>>;

/// A client error that will never succeed on retry.
pub fn is_rejection(e: &ProviderError) -> Option<(u16, String)> {
    match e {
        ProviderError::Http { status, message } if (400..500).contains(status) && *status != 429 => Some((*status, message.clone())),
        ProviderError::NotFound => Some((404, "not found".into())),
        _ => None,
    }
}

pub struct RejectionTap {
    inner: Arc<dyn Provider>,
    rejections: Rejections,
}

impl RejectionTap {
    pub fn new(inner: Arc<dyn Provider>) -> (Arc<Self>, Rejections) {
        let r: Rejections = Arc::default();
        (Arc::new(RejectionTap { inner, rejections: r.clone() }), r)
    }
}

#[async_trait]
impl Provider for RejectionTap {
    fn kind(&self) -> ProviderKind {
        self.inner.kind()
    }
    async fn list_mailboxes(&self) -> ProviderResult<Vec<Mailbox>> {
        self.inner.list_mailboxes().await
    }
    async fn list_messages(&self, page_token: Option<&str>) -> ProviderResult<Page<MessageRef>> {
        self.inner.list_messages(page_token).await
    }
    async fn get_messages(&self, ids: &[String]) -> ProviderResult<Vec<MessageMeta>> {
        self.inner.get_messages(ids).await
    }
    async fn get_raw(&self, id: &str) -> ProviderResult<Vec<u8>> {
        self.inner.get_raw(id).await
    }
    async fn current_cursor(&self) -> ProviderResult<SyncCursor> {
        self.inner.current_cursor().await
    }
    async fn changes_since(&self, cursor: &SyncCursor) -> ProviderResult<ChangeSet> {
        self.inner.changes_since(cursor).await
    }
    fn translate(&self, message_id: &str, verb: &TriageVerb) -> LabelOp {
        self.inner.translate(message_id, verb)
    }
    async fn apply_label_ops(&self, ops: &[LabelOp]) -> ProviderResult<()> {
        match self.inner.apply_label_ops(ops).await {
            Ok(()) => Ok(()),
            Err(e) if is_rejection(&e).is_some() => {
                // Find the refused ones: apply in order, one at a time.
                for op in ops {
                    match self.inner.apply_label_ops(std::slice::from_ref(op)).await {
                        Ok(()) => {}
                        Err(e) => match is_rejection(&e) {
                            Some((status, message)) => {
                                self.rejections.lock().unwrap().push(RejectedOp { op: op.clone(), status, message })
                            }
                            None => return Err(e),
                        },
                    }
                }
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
    async fn ensure_label(&self, name: &str) -> ProviderResult<String> {
        self.inner.ensure_label(name).await
    }
    async fn list_drafts(&self) -> ProviderResult<Vec<Draft>> {
        self.inner.list_drafts().await
    }
    async fn create_draft(&self, content: &DraftContent) -> ProviderResult<Draft> {
        self.inner.create_draft(content).await
    }
    async fn update_draft(&self, draft_id: &str, content: &DraftContent) -> ProviderResult<Draft> {
        self.inner.update_draft(draft_id, content).await
    }
    async fn delete_draft(&self, draft_id: &str) -> ProviderResult<()> {
        self.inner.delete_draft(draft_id).await
    }
    async fn list_send_as(&self) -> ProviderResult<Vec<SendAsAlias>> {
        self.inner.list_send_as().await
    }
    async fn read_state_record(&self) -> ProviderResult<Option<serde_json::Value>> {
        self.inner.read_state_record().await
    }
    async fn write_state_record(&self, body: &serde_json::Value) -> ProviderResult<()> {
        self.inner.write_state_record(body).await
    }
}
