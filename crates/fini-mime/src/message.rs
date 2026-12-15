//! A parsed message: raw bytes, the top-down header list, and the RFC 8621 body split.

use crate::headers::{address_domain, first, parse_header_section, RawHeader};
use mail_parser::MessageParser;

/// A text/plain body with its `format=flowed` parameters (RFC 3676).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextBody {
    pub text: String,
    pub flowed: bool,
    pub delsp: bool,
}

/// An inline MIME part addressable by `cid:`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlinePart {
    /// Content-ID without angle brackets.
    pub content_id: String,
    /// `type/subtype`, lower case.
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

/// Owned parse of one RFC 5322 message.
#[derive(Debug, Clone)]
pub struct ParsedMessage {
    pub raw: Vec<u8>,
    pub headers: Vec<RawHeader>,
    pub text_bodies: Vec<TextBody>,
    pub html_bodies: Vec<String>,
    pub inline_parts: Vec<InlinePart>,
    pub subject: Option<String>,
}

impl ParsedMessage {
    pub fn parse(raw: &[u8]) -> Self {
        let headers = parse_header_section(raw);
        let mut text_bodies = Vec::new();
        let mut html_bodies = Vec::new();
        let mut inline_parts = Vec::new();
        let mut subject = None;
        if let Some(msg) = MessageParser::new().parse(raw) {
            let root = msg.root();
            subject = root.subject().map(str::to_string);
            for part in root.text_body() {
                if part.is_content_type("text", "html") {
                    continue;
                }
                let ct = part.content_type();
                let flowed = ct
                    .as_ref()
                    .and_then(|c| c.attribute("format"))
                    .is_some_and(|f| f.eq_ignore_ascii_case("flowed"));
                let delsp = ct
                    .as_ref()
                    .and_then(|c| c.attribute("delsp"))
                    .is_some_and(|f| f.eq_ignore_ascii_case("yes"));
                if let Some(t) = part.text() {
                    text_bodies.push(TextBody {
                        text: t.into_owned(),
                        flowed,
                        delsp,
                    });
                }
            }
            for part in root.html_body() {
                if part.is_content_type("text", "html") {
                    if let Some(t) = part.text() {
                        html_bodies.push(t.into_owned());
                    }
                }
            }
            for part in msg.parts() {
                if let Some(cid) = part.content_id() {
                    let mime_type = part
                        .content_type()
                        .map(|c| {
                            format!(
                                "{}/{}",
                                c.ctype().to_ascii_lowercase(),
                                c.subtype().unwrap_or("octet-stream").to_ascii_lowercase()
                            )
                        })
                        .unwrap_or_else(|| "application/octet-stream".into());
                    inline_parts.push(InlinePart {
                        content_id: cid.trim().trim_start_matches('<').trim_end_matches('>').to_string(),
                        mime_type,
                        bytes: part.decoded().into_owned(),
                    });
                }
            }
        }
        Self {
            raw: raw.to_vec(),
            headers,
            text_bodies,
            html_bodies,
            inline_parts,
            subject,
        }
    }

    pub fn header(&self, name: &str) -> Option<&RawHeader> {
        first(&self.headers, name)
    }

    pub fn from_domain(&self) -> Option<String> {
        self.header("From").and_then(|h| address_domain(&h.value))
    }

    /// The sender address (lower case), for the remote-content allow list.
    pub fn from_address(&self) -> Option<String> {
        let v = &self.header("From")?.value;
        let addr = match (v.rfind('<'), v.rfind('>')) {
            (Some(a), Some(b)) if b > a => &v[a + 1..b],
            _ => v.as_str(),
        };
        addr.contains('@').then(|| addr.trim().to_ascii_lowercase())
    }

    /// Inline part for a `cid:` reference (with or without the scheme and brackets).
    pub fn inline_part(&self, cid: &str) -> Option<&InlinePart> {
        let c = cid.trim().trim_start_matches("cid:").trim_start_matches('<').trim_end_matches('>');
        self.inline_parts.iter().find(|p| p.content_id.eq_ignore_ascii_case(c))
    }

    /// Plain-text rendition of the HTML body (fallback renderer, search, previews).
    pub fn html_as_text(&self) -> Option<String> {
        self.html_bodies.first().map(|h| crate::text::html_to_text(h))
    }
}

/// The message's attachments: file name and decoded size in bytes.
pub fn attachments(raw: &[u8]) -> Vec<(String, usize)> {
    MessageParser::new()
        .parse(raw)
        .map(|m| m.attachments().map(|p| (p.attachment_name().unwrap_or("attachment").to_string(), p.decoded_len())).collect())
        .unwrap_or_default()
}
