//! Where the reader gets a message's raw RFC 5322 bytes.
//!
//! The shell's mailbox carries headers and a snippet, not bodies. Until the
//! store hands the reader cached raw source, [`synthesise`] builds a plain-text
//! message from the mailbox fields so every thread still opens. The integration
//! worker installs a real [`BodySource`] with [`crate::reader::configure`].

use riffle_core::ids::MessageId;
use riffle_core::mail::{Address, Message};
use riffle_mime::localauth::LocalAuthResult;
use riffle_mime::metadata::ProviderFacts;
use std::collections::HashMap;

/// A message's raw bytes, plus the facts the metadata panel needs.
pub trait BodySource {
    /// The raw message (Gmail `format=raw`, base64url-decoded), if cached.
    fn raw(&self, id: &MessageId) -> Option<Vec<u8>>;
    /// Provider facts that are not headers (labels, ids, size, internal date).
    fn facts(&self, _id: &MessageId) -> ProviderFacts {
        ProviderFacts::default()
    }
    /// The local DKIM/DMARC result stored at sync time (REQ-RDR-20: no lookup on open).
    fn local_auth(&self, _id: &MessageId) -> LocalAuthResult {
        LocalAuthResult::default()
    }
}

/// Raw messages held in memory, keyed by message id.
#[derive(Default)]
pub struct MemorySource {
    pub raw: HashMap<MessageId, Vec<u8>>,
    pub facts: HashMap<MessageId, ProviderFacts>,
    pub local: HashMap<MessageId, LocalAuthResult>,
}

impl MemorySource {
    pub fn insert(&mut self, id: MessageId, raw: impl Into<Vec<u8>>) {
        self.raw.insert(id, raw.into());
    }
}

impl BodySource for MemorySource {
    fn raw(&self, id: &MessageId) -> Option<Vec<u8>> {
        self.raw.get(id).cloned()
    }
    fn facts(&self, id: &MessageId) -> ProviderFacts {
        self.facts.get(id).cloned().unwrap_or_default()
    }
    fn local_auth(&self, id: &MessageId) -> LocalAuthResult {
        self.local.get(id).cloned().unwrap_or_default()
    }
}

fn addr(a: &Address) -> String {
    match &a.name {
        Some(n) if !n.is_empty() => format!("{n} <{}>", a.email),
        _ => a.email.clone(),
    }
}

/// A text/plain message built from the mailbox's fields (no cached body yet).
pub fn synthesise(m: &Message) -> Vec<u8> {
    let mut out = format!("From: {}\r\n", addr(&m.from));
    if !m.to.is_empty() {
        out.push_str(&format!("To: {}\r\n", m.to.iter().map(addr).collect::<Vec<_>>().join(", ")));
    }
    if let Some(r) = m.reply_to.first() {
        out.push_str(&format!("Reply-To: {}\r\n", addr(r)));
    }
    out.push_str(&format!("Subject: {}\r\n", m.subject));
    if let Some(id) = &m.rfc822_id {
        out.push_str(&format!("Message-ID: {id}\r\n"));
    }
    out.push_str("MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n");
    out.push_str(&m.snippet);
    out.push_str("\r\n");
    out.into_bytes()
}
