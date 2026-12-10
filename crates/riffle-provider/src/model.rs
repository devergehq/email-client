//! The unified, label-shaped model (02 D5, "Unified data model").

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Riffle's account id (a UUID string, assigned when the account is added).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AccountId(pub String);

impl AccountId {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
}

impl std::fmt::Display for AccountId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    Gmail,
    Graph,
    Imap,
    Jmap,
}

/// Whether an account's mailboxes behave like labels (a message has many) or folders
/// (a message has exactly one). REQ-PRV-19.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MailboxShape {
    Label,
    Folder,
}

impl ProviderKind {
    pub fn mailbox_shape(self) -> MailboxShape {
        match self {
            ProviderKind::Gmail | ProviderKind::Jmap => MailboxShape::Label,
            ProviderKind::Graph | ProviderKind::Imap => MailboxShape::Folder,
        }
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

/// Riffle's triage verbs, defined on the internal model and translated per provider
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
    /// The complete RFC 5322 message. Building it is `riffle-mime`'s job.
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
