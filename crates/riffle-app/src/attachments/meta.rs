//! Attachment metadata at sync time, from the message structure only
//! (REQ-ATT-01): Gmail's `format=full` payload names every part, its size and
//! `attachmentId` without the bytes. Also the inline rule (REQ-ATT-05):
//! inline parts the HTML references by `cid:` are drawn in the body; inline
//! parts it does not reference go in the strip; referenced logos under 10 KB
//! are never in the strip or the library.

use super::names::sanitise;
use super::risk;
use riffle_core::ids::{AccountId, MessageId, ThreadId};
use riffle_store::attachments::{AttachmentRecord, AttachmentState, Disposition};
use serde_json::Value;

pub const LOGO_MAX: u64 = 10 * 1024;

fn header<'a>(part: &'a Value, name: &str) -> Option<&'a str> {
    part.get("headers")?.as_array()?.iter().find(|h| h.get("name").and_then(Value::as_str).is_some_and(|n| n.eq_ignore_ascii_case(name)))?.get("value")?.as_str()
}

/// The message-level facts copied onto each record.
#[derive(Clone, Debug)]
pub struct MessageFacts {
    pub account: AccountId,
    pub message: MessageId,
    pub thread: ThreadId,
    pub sender: String,
    pub subject: String,
    pub date_ms: i64,
}

impl MessageFacts {
    pub fn from_gmail(account: &AccountId, m: &Value) -> MessageFacts {
        let p = m.get("payload").unwrap_or(&Value::Null);
        MessageFacts {
            account: account.clone(),
            message: MessageId::new(m.get("id").and_then(Value::as_str).unwrap_or_default()),
            thread: ThreadId::new(m.get("threadId").and_then(Value::as_str).unwrap_or_default()),
            sender: header(p, "From").unwrap_or_default().to_string(),
            subject: header(p, "Subject").unwrap_or_default().to_string(),
            date_ms: m.get("internalDate").and_then(Value::as_str).and_then(|d| d.parse().ok()).unwrap_or(0),
        }
    }
}

/// Every attachment and inline part of a Gmail `format=full` message.
pub fn from_gmail(account: &AccountId, m: &Value) -> Vec<AttachmentRecord> {
    let facts = MessageFacts::from_gmail(account, m);
    let mut out = vec![];
    fn walk(p: &Value, facts: &MessageFacts, out: &mut Vec<AttachmentRecord>) {
        let filename = p.get("filename").and_then(Value::as_str).unwrap_or("");
        let body = p.get("body").unwrap_or(&Value::Null);
        let cid = header(p, "Content-ID").map(|c| c.trim().trim_start_matches('<').trim_end_matches('>').to_string());
        let disp = header(p, "Content-Disposition").unwrap_or("").to_ascii_lowercase();
        let att_id = body.get("attachmentId").and_then(Value::as_str);
        let is_part = !filename.is_empty() || (cid.is_some() && att_id.is_some());
        if is_part {
            let part_id = att_id.map(str::to_string).or_else(|| p.get("partId").and_then(Value::as_str).map(str::to_string)).unwrap_or_default();
            let declared = p.get("mimeType").and_then(Value::as_str).unwrap_or("application/octet-stream").to_ascii_lowercase();
            let name = sanitise(if filename.is_empty() { "inline" } else { filename });
            let inline = disp.starts_with("inline") || (disp.is_empty() && cid.is_some());
            out.push(AttachmentRecord {
                id: format!("{}:{}:{}", facts.account, facts.message, p.get("partId").and_then(Value::as_str).unwrap_or(&part_id)),
                account: facts.account.clone(),
                message: facts.message.clone(),
                thread: facts.thread.clone(),
                part_id,
                filename: name.clone(),
                declared_type: declared.clone(),
                sniffed_type: None,
                size: body.get("size").and_then(Value::as_u64).unwrap_or(0),
                sha256: None,
                disposition: if inline { Disposition::Inline } else { Disposition::Attachment },
                content_id: cid,
                sender: facts.sender.clone(),
                date_ms: facts.date_ms,
                subject: facts.subject.clone(),
                state: AttachmentState::MetadataOnly,
                risk: risk::assess(&name, &declared, None).level,
                pinned: false,
                last_used_ms: None,
            });
        }
        if let Some(parts) = p.get("parts").and_then(Value::as_array) {
            for c in parts {
                walk(c, facts, out);
            }
        }
    }
    if let Some(p) = m.get("payload") {
        walk(p, &facts, &mut out);
    }
    out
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

/// The message's HTML body, decoded from the `format=full` payload.
pub fn html_body(m: &Value) -> String {
    fn walk(p: &Value) -> Option<String> {
        if p.get("mimeType").and_then(Value::as_str) == Some("text/html") {
            let data = p.get("body")?.get("data")?.as_str()?;
            use base64::Engine as _;
            let bytes = base64::engine::general_purpose::URL_SAFE.decode(data).or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(data)).ok()?;
            return Some(String::from_utf8_lossy(&bytes).into_owned());
        }
        p.get("parts")?.as_array()?.iter().find_map(walk)
    }
    m.get("payload").and_then(walk).unwrap_or_default()
}

/// Cloud-link records for the library (REQ-ATT-20): one per file-share link in the body.
pub fn cloud_records(account: &AccountId, m: &Value) -> Vec<AttachmentRecord> {
    let facts = MessageFacts::from_gmail(account, m);
    super::cloud::from_html(&html_body(m))
        .into_iter()
        .enumerate()
        .map(|(i, l)| AttachmentRecord {
            id: format!("{}:{}:cloud{i}", facts.account, facts.message),
            account: facts.account.clone(),
            message: facts.message.clone(),
            thread: facts.thread.clone(),
            part_id: l.url.clone(),
            filename: l.name.clone().unwrap_or_else(|| l.service.clone()),
            declared_type: "text/uri-list".into(),
            sniffed_type: None,
            size: 0,
            sha256: None,
            disposition: Disposition::CloudLink,
            content_id: None,
            sender: facts.sender.clone(),
            date_ms: facts.date_ms,
            subject: facts.subject.clone(),
            state: AttachmentState::MetadataOnly,
            risk: riffle_store::attachments::Risk::None,
            pinned: false,
            last_used_ms: None,
        })
        .collect()
}
