//! Raw source view (REQ-RDR-25): Gmail `format=raw` decoding, exact and decoded modes, search.

use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use mail_parser::{Encoding, MessageParser};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawError {
    /// The `raw` field is not valid base64url.
    Base64(String),
}

/// Decode the base64url `raw` field of a Gmail `users.messages.get?format=raw` response.
/// Gmail pads; tolerate unpadded input too.
pub fn decode_gmail_raw(field: &str) -> Result<Vec<u8>, RawError> {
    let f = field.trim();
    URL_SAFE
        .decode(f)
        .or_else(|_| URL_SAFE_NO_PAD.decode(f.trim_end_matches('=')))
        .map_err(|e| RawError::Base64(e.to_string()))
}

/// Which bytes the view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawMode {
    /// The decoded `raw` bytes, unchanged.
    Exact,
    /// Quoted-printable and base64 text parts shown decoded.
    Decoded,
}

/// The raw source of one message, as fetched on demand.
#[derive(Debug, Clone)]
pub struct RawSource {
    bytes: Vec<u8>,
}

impl RawSource {
    pub fn from_gmail_raw(field: &str) -> Result<Self, RawError> {
        Ok(Self {
            bytes: decode_gmail_raw(field)?,
        })
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    /// The exact bytes; also what "Save as .eml" writes.
    pub fn exact(&self) -> &[u8] {
        &self.bytes
    }

    /// The text shown for `mode`.
    pub fn view(&self, mode: RawMode) -> String {
        match mode {
            RawMode::Exact => String::from_utf8_lossy(&self.bytes).into_owned(),
            RawMode::Decoded => self.decoded(),
        }
    }

    fn decoded(&self) -> String {
        let Some(msg) = MessageParser::new().parse(&self.bytes) else {
            return String::from_utf8_lossy(&self.bytes).into_owned();
        };
        // Replace each encoded text leaf's body bytes with its decoded text.
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for part in msg.parts() {
            if !part.is_text() || part.encoding() == Encoding::None {
                continue;
            }
            if let Some(t) = part.text() {
                edits.push((part.offset_body() as usize, part.offset_end() as usize, t.into_owned()));
            }
        }
        edits.sort_by_key(|e| e.0);
        let mut out = String::new();
        let mut pos = 0;
        for (s, e, t) in edits {
            if s < pos || e > self.bytes.len() {
                continue;
            }
            out.push_str(&String::from_utf8_lossy(&self.bytes[pos..s]));
            out.push_str(&t);
            if !t.ends_with('\n') {
                out.push_str("\r\n");
            }
            pos = e;
        }
        out.push_str(&String::from_utf8_lossy(&self.bytes[pos..]));
        out
    }

    /// Case-insensitive search; byte offsets of each match in the mode's text.
    pub fn search(&self, mode: RawMode, needle: &str) -> Vec<usize> {
        if needle.is_empty() {
            return vec![];
        }
        let hay = self.view(mode).to_lowercase();
        let n = needle.to_lowercase();
        hay.match_indices(&n).map(|(i, _)| i).collect()
    }
}
