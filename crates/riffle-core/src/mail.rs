//! Messages, threads and addresses.

use crate::ids::{AccountId, MessageId, ThreadId};
use crate::label::Label;
use std::collections::BTreeSet;

/// A mailbox address with an optional display name.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}

impl Address {
    pub fn new(name: Option<&str>, email: &str) -> Self {
        Address { name: name.map(str::to_owned), email: email.to_owned() }
    }

    pub fn domain(&self) -> &str {
        crate::account::domain_of(&self.email)
    }
}

/// A message's synced metadata. Bodies live in the encrypted blob cache
/// (riffle-store), not here.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Message {
    pub id: MessageId,
    pub thread_id: ThreadId,
    pub account_id: AccountId,
    /// RFC 5322 `Message-ID`.
    pub rfc822_id: Option<String>,
    pub from: Address,
    pub reply_to: Vec<Address>,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub subject: String,
    pub snippet: String,
    /// Internal date, milliseconds since the Unix epoch.
    pub date_ms: i64,
    pub labels: BTreeSet<Label>,
    /// Provider history id at last sync (Gmail `historyId`).
    pub history_id: Option<u64>,
}

impl Message {
    pub fn is_unread(&self) -> bool {
        self.labels.contains(&Label::Unread)
    }
    pub fn in_inbox(&self) -> bool {
        self.labels.contains(&Label::Inbox)
    }
    pub fn is_starred(&self) -> bool {
        self.labels.contains(&Label::Starred)
    }

    /// A minimal inbox message for tests in this and other crates.
    pub fn fixture(id: &str, thread: &str, account: &str) -> Self {
        Message {
            id: id.into(),
            thread_id: thread.into(),
            account_id: account.into(),
            rfc822_id: Some(format!("<{id}@fixture.example>")),
            from: Address::new(Some("Sender"), "sender@example.com"),
            reply_to: vec![],
            to: vec![Address::new(None, "me@example.com")],
            cc: vec![],
            subject: format!("Subject {id}"),
            snippet: String::new(),
            date_ms: 0,
            labels: [Label::Inbox, Label::Unread].into_iter().collect(),
            history_id: None,
        }
    }
}

/// A thread: the unit every view lists (03).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Thread {
    pub id: ThreadId,
    pub account_id: AccountId,
    pub subject: String,
    /// Message ids, oldest first.
    pub messages: Vec<MessageId>,
    /// Stage-1 thread-level override set with Reclassify… (03).
    pub class_override: Option<crate::class::MailClass>,
    /// Latest message date, ms since epoch.
    pub last_date_ms: i64,
}
