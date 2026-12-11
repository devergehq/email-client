//! Attachment metadata at sync time, from the message structure only
//! (REQ-ATT-01): the provider's [`MessageParts`] names every part, its size and
//! attachment handle without the bytes. Also the inline rule (REQ-ATT-05):
//! inline parts the HTML references by `cid:` are drawn in the body; inline
//! parts it does not reference go in the strip; referenced logos under 10 KB
//! are never in the strip or the library.

use super::names::sanitise;
use super::risk;
use riffle_core::ids::{AccountId, MessageId, ThreadId};
use riffle_store::attachments::{AttachmentRecord, AttachmentState, Disposition};
use riffle_provider::model::MessageParts;

pub const LOGO_MAX: u64 = 10 * 1024;

/// Every attachment and inline part of a message, from its structure (no bytes).
pub fn from_parts(account: &AccountId, m: &MessageParts) -> Vec<AttachmentRecord> {
    m.parts
        .iter()
        .map(|p| {
            let declared = p.mime_type.to_ascii_lowercase();
            let name = sanitise(if p.filename.is_empty() { "inline" } else { &p.filename });
            AttachmentRecord {
                id: format!("{account}:{}:{}", m.provider_message_id, p.part_id),
                account: account.clone(),
                message: MessageId::new(m.provider_message_id.clone()),
                thread: ThreadId::new(m.provider_thread_id.clone()),
                part_id: p.attachment_id.clone(),
                filename: name.clone(),
                declared_type: declared.clone(),
                sniffed_type: None,
                size: p.size,
                sha256: None,
                disposition: if p.inline { Disposition::Inline } else { Disposition::Attachment },
                content_id: p.content_id.clone(),
                sender: m.from.clone(),
                date_ms: m.internal_date_ms,
                subject: m.subject.clone(),
                state: AttachmentState::MetadataOnly,
                risk: risk::assess(&name, &declared, None).level,
                pinned: false,
                last_used_ms: None,
            }
        })
        .collect()
}

/// The `cid:` references of an HTML body (lower-cased, without `cid:`).
pub fn cid_refs(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut out = vec![];
    let mut from = 0;
    while let Some(i) = lower[from..].find("cid:") {
        let s = from + i + 4;
        let e = lower[s..].find(|c: char| c == '"' || c == '\'' || c == ')' || c.is_whitespace() || c == '>').map(|e| s + e).unwrap_or(lower.len());
        out.push(lower[s..e].to_string());
        from = e;
    }
    out
}

fn referenced(r: &AttachmentRecord, refs: &[String]) -> bool {
    r.content_id.as_ref().is_some_and(|c| refs.contains(&c.to_ascii_lowercase()))
}

/// The chips of a message's attachment strip.
pub fn strip<'a>(records: &'a [AttachmentRecord], html: &str) -> Vec<&'a AttachmentRecord> {
    let refs = cid_refs(html);
    records.iter().filter(|r| r.disposition != Disposition::Inline || !referenced(r, &refs)).collect()
}

/// The inline images drawn in the body.
pub fn body_images<'a>(records: &'a [AttachmentRecord], html: &str) -> Vec<&'a AttachmentRecord> {
    let refs = cid_refs(html);
    records.iter().filter(|r| r.disposition == Disposition::Inline && referenced(r, &refs)).collect()
}

/// Whether a record appears in the library: not a referenced logo under 10 KB.
pub fn in_library(r: &AttachmentRecord, html: &str) -> bool {
    !(r.disposition == Disposition::Inline && r.size < LOGO_MAX && referenced(r, &cid_refs(html)))
}

/// Cloud-link records for the library (REQ-ATT-20): one per file-share link in the body.
pub fn cloud_records(account: &AccountId, m: &MessageParts) -> Vec<AttachmentRecord> {
    super::cloud::from_html(m.html.as_deref().unwrap_or(""))
        .into_iter()
        .enumerate()
        .map(|(i, l)| AttachmentRecord {
            id: format!("{account}:{}:cloud{i}", m.provider_message_id),
            account: account.clone(),
            message: MessageId::new(m.provider_message_id.clone()),
            thread: ThreadId::new(m.provider_thread_id.clone()),
            part_id: l.url.clone(),
            filename: l.name.clone().unwrap_or_else(|| l.service.clone()),
            declared_type: "text/uri-list".into(),
            sniffed_type: None,
            size: 0,
            sha256: None,
            disposition: Disposition::CloudLink,
            content_id: None,
            sender: m.from.clone(),
            date_ms: m.internal_date_ms,
            subject: m.subject.clone(),
            state: AttachmentState::MetadataOnly,
            risk: riffle_store::attachments::Risk::None,
            pinned: false,
            last_used_ms: None,
        })
        .collect()
}
