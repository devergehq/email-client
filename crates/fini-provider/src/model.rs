//! The unified, label-shaped model (02 D5, "Unified data model").

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub use fini_core::{AccountId, ProviderKind};

/// Whether an account's mailboxes behave like labels (a message has many) or folders
/// (a message has exactly one). REQ-PRV-19.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MailboxShape {
    Label,
    Folder,
}

/// Label-shaped (Gmail, JMAP) or folder-shaped (Graph, IMAP) (02 D5).
pub fn mailbox_shape(kind: ProviderKind) -> MailboxShape {
    match kind {
        ProviderKind::Gmail | ProviderKind::Jmap => MailboxShape::Label,
        ProviderKind::Microsoft | ProviderKind::Imap => MailboxShape::Folder,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MailboxRole {
    Inbox,
    Sent,
    Drafts,
    Archive,
    Trash,
    Spam,
    Starred,
    Important,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MailboxKind {
    System,
    User,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mailbox {
    pub provider_mailbox_id: String,
    pub name: String,
    pub kind: MailboxKind,
    pub role: Option<MailboxRole>,
    pub shape: MailboxShape,
}

/// A message's mailbox memberships: a set for label-shaped accounts, at most one element
/// for folder-shaped accounts (REQ-PRV-19).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memberships {
    shape: MailboxShape,
    ids: BTreeSet<String>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("a folder-shaped account allows at most one mailbox per message (had {existing}, adding {adding})")]
pub struct FolderMembershipViolation {
    pub existing: String,
    pub adding: String,
}

impl Memberships {
    pub fn new(shape: MailboxShape) -> Self {
        Self { shape, ids: BTreeSet::new() }
    }

    pub fn from_ids<I, S>(shape: MailboxShape, ids: I) -> Result<Self, FolderMembershipViolation>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut m = Self::new(shape);
        for id in ids {
            m.insert(id)?;
        }
        Ok(m)
    }

    pub fn insert(&mut self, id: impl Into<String>) -> Result<(), FolderMembershipViolation> {
        let id = id.into();
        if self.shape == MailboxShape::Folder {
            if let Some(existing) = self.ids.iter().next() {
                if *existing != id {
                    return Err(FolderMembershipViolation { existing: existing.clone(), adding: id });
                }
            }
        }
        self.ids.insert(id);
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> bool {
        self.ids.remove(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.ids.contains(id)
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn shape(&self) -> MailboxShape {
        self.shape
    }

    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.ids.iter()
    }

    /// One row per membership, as the store persists them.
    pub fn rows(&self) -> Vec<(String,)> {
        self.ids.iter().map(|i| (i.clone(),)).collect()
    }
}

/// A reference returned by paged listing during full sync.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageRef {
    pub provider_message_id: String,
    pub provider_thread_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}

/// Metadata for one message (bodies are fetched on demand).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageMeta {
    pub provider_message_id: String,
    pub provider_thread_id: String,
    /// RFC 5322 `Message-ID`, used for cross-account de-duplication (REQ-PRV-22).
    pub rfc822_message_id: Option<String>,
    pub mailboxes: Memberships,
    pub from: Option<Address>,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    /// `Delivered-To` values, used to pick a reply's From (REQ-PRV-24).
    pub delivered_to: Vec<String>,
    pub subject: Option<String>,
    pub snippet: String,
    pub internal_date_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_page_token: Option<String>,
}

/// An opaque incremental-sync cursor (Gmail `historyId`, Graph delta link, IMAP modseq, JMAP state).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncCursor(pub String);

/// One change reported by incremental sync.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Change {
    MessageAdded(MessageRef),
    MessageDeleted { provider_message_id: String },
    LabelsAdded { provider_message_id: String, mailbox_ids: Vec<String> },
    LabelsRemoved { provider_message_id: String, mailbox_ids: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeSet {
    pub changes: Vec<Change>,
    pub new_cursor: SyncCursor,
}

/// Fini's triage verbs, defined on the internal model and translated per provider
/// (02 D5 mapping table, REQ-PRV-20).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriageVerb {
    Done,
    Undone,
    Star,
    Unstar,
    AddLabel(String),
    RemoveLabel(String),
}

/// A provider-level mailbox membership change on a set of messages. Label-shaped
/// providers apply it as one bulk call (Gmail `batchModify`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelOp {
    pub message_ids: Vec<String>,
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftContent {
    /// The complete RFC 5322 message. Building it is `fini-mime`'s job.
    pub rfc822: Vec<u8>,
    pub thread_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub provider_draft_id: String,
    pub provider_message_id: String,
    pub thread_id: Option<String>,
}

/// A send-as identity (REQ-PRV-23).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendAsAlias {
    pub email: String,
    pub display_name: Option<String>,
    pub reply_to: Option<String>,
    pub signature_html: Option<String>,
    pub is_primary: bool,
    pub is_default: bool,
    pub verified: bool,
}

/// Maps provider metadata onto `fini-core`'s `Message` (14: "`fini-provider` maps
/// providers onto it"). `label_name` resolves a provider label id to its name (Gmail user
/// labels have ids like `Label_12`); system ids resolve to themselves.
pub fn to_core_message(
    meta: &MessageMeta,
    account: &AccountId,
    label_name: impl Fn(&str) -> Option<String>,
) -> fini_core::Message {
    let addr = |a: &Address| fini_core::Address { name: a.name.clone(), email: a.email.clone() };
    fini_core::Message {
        id: meta.provider_message_id.as_str().into(),
        thread_id: meta.provider_thread_id.as_str().into(),
        account_id: account.clone(),
        rfc822_id: meta.rfc822_message_id.clone(),
        from: meta.from.as_ref().map(addr).unwrap_or_default(),
        reply_to: vec![],
        to: meta.to.iter().map(addr).collect(),
        cc: meta.cc.iter().map(addr).collect(),
        subject: meta.subject.clone().unwrap_or_default(),
        snippet: meta.snippet.clone(),
        date_ms: meta.internal_date_ms,
        labels: meta
            .mailboxes
            .iter()
            .map(|id| fini_core::Label::parse(&label_name(id).unwrap_or_else(|| id.clone())))
            .collect(),
        history_id: None,
    }
}

/// One attachment or inline part of a message, without its bytes (06 "Model", REQ-ATT-01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartMeta {
    /// The MIME part id (`1`, `1.2`, …).
    pub part_id: String,
    /// The provider's handle for fetching the bytes (Gmail `attachmentId`).
    pub attachment_id: String,
    pub filename: String,
    pub mime_type: String,
    pub size: u64,
    /// `Content-Disposition: inline`, or no disposition with a `Content-ID`.
    pub inline: bool,
    /// Without angle brackets.
    pub content_id: Option<String>,
}

/// A message's structure: headers, the HTML body and every attachment part,
/// with no attachment bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MessageParts {
    pub provider_message_id: String,
    pub provider_thread_id: String,
    /// The raw `From` header.
    pub from: String,
    pub subject: String,
    pub internal_date_ms: i64,
    pub html: Option<String>,
    pub parts: Vec<PartMeta>,
}

/// Why an attachment download stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttachmentFetchError {
    /// The connection dropped or the server failed; worth retrying.
    Interrupted(String),
    Cancelled,
    Failed(String),
}

/// Provider API use in the last minute (REQ-PRV-39), for the sync log and Sync Activity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiUsage {
    pub calls: u32,
    /// Quota units (Gmail: 5 per `messages.get`, 50 per `batchModify`, …).
    pub units: u32,
}
