//! The header section as written: every field, top-down, with its exact value.
//!
//! mail-parser decodes bodies; this module keeps the raw header order and the
//! exact value bytes, which the trust-boundary rule (REQ-SEC-13, REQ-RDR-21)
//! and the copy buttons (REQ-RDR-23) depend on.

/// One header field, in message order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawHeader {
    /// Field name as written.
    pub name: String,
    /// Value exactly as written after the colon (folding kept, leading space and final CRLF removed).
    pub raw_value: String,
    /// Value unfolded: CRLF + WSP collapsed to the WSP, trimmed.
    pub value: String,
}

impl RawHeader {
    /// Case-insensitive name comparison.
    pub fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }
}

/// Split the header section of `raw` into fields, top-down.
pub fn parse_header_section(raw: &[u8]) -> Vec<RawHeader> {
    let text = String::from_utf8_lossy(raw);
    let mut out: Vec<RawHeader> = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in split_lines(&text) {
        if line.is_empty() {
            break;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some((_, v)) = current.as_mut() {
                v.push_str("\r\n");
                v.push_str(line);
            }
            continue;
        }
        if let Some((n, v)) = current.take() {
            out.push(make(n, v));
        }
        match line.find(':') {
            Some(i) => {
                let name = line[..i].trim_end().to_string();
                let rest = &line[i + 1..];
                let rest = rest.strip_prefix(' ').unwrap_or(rest);
                current = Some((name, rest.to_string()));
            }
            None => {
                // Not a header line: the body starts here (malformed message).
                break;
            }
        }
    }
    if let Some((n, v)) = current.take() {
        out.push(make(n, v));
    }
    out
}

fn make(name: String, raw_value: String) -> RawHeader {
    let value = unfold(&raw_value);
    RawHeader { name, raw_value, value }
}

/// RFC 5322 unfolding, then collapse runs of whitespace introduced by folding.
pub fn unfold(v: &str) -> String {
    let mut s = String::with_capacity(v.len());
    let mut chars = v.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' && chars.peek() == Some(&'\n') {
            chars.next();
            continue;
        }
        if c == '\n' {
            continue;
        }
        s.push(c);
    }
    s.trim().to_string()
}

fn split_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l))
}

/// Byte offset where the body starts (after the blank line), or the length.
pub fn body_offset(raw: &[u8]) -> usize {
    let mut i = 0;
    while i < raw.len() {
        if raw[i..].starts_with(b"\r\n\r\n") {
            return i + 4;
        }
        if raw[i..].starts_with(b"\n\n") {
            return i + 2;
        }
        i += 1;
    }
    raw.len()
}

/// First header with `name`.
pub fn first<'a>(headers: &'a [RawHeader], name: &str) -> Option<&'a RawHeader> {
    headers.iter().find(|h| h.is(name))
}

/// Domain part of the first address in an address header value.
pub fn address_domain(value: &str) -> Option<String> {
    let addr = match (value.rfind('<'), value.rfind('>')) {
        (Some(a), Some(b)) if b > a => &value[a + 1..b],
        _ => value.split(',').next().unwrap_or(value),
    };
    let at = addr.rfind('@')?;
    let d = addr[at + 1..].trim().trim_end_matches('>').to_ascii_lowercase();
    if d.is_empty() {
        None
    } else {
        Some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfolds_and_keeps_order() {
        let raw = b"Received: from a\r\n by b; Tue, 8 Dec 2026 09:00:00 +0000\r\nSubject: Hi\r\n\r\nbody";
        let h = parse_header_section(raw);
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].value, "from a by b; Tue, 8 Dec 2026 09:00:00 +0000");
        assert_eq!(h[0].raw_value, "from a\r\n by b; Tue, 8 Dec 2026 09:00:00 +0000");
        assert_eq!(&raw[body_offset(raw)..], b"body");
    }

    #[test]
    fn address_domain_reads_angle_form() {
        assert_eq!(address_domain("Bill <billing@Vendor.com>").as_deref(), Some("vendor.com"));
        assert_eq!(address_domain("pay@other.net").as_deref(), Some("other.net"));
        assert_eq!(address_domain("undisclosed"), None);
    }
}
