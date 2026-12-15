//! `mailto:` URLs (RFC 6068) for the default-mail-handler path (REQ-PLT-10). The app receives
//! the URL through GPUI `App::on_open_urls` and opens compose with [`Mailto`]'s fields.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mailto {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: Option<String>,
    /// Line breaks normalised to `\n`.
    pub body: Option<String>,
    pub in_reply_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailtoError {
    NotMailto,
    BadEncoding,
}

impl Mailto {
    pub fn parse(url: &str) -> Result<Mailto, MailtoError> {
        let rest = strip_scheme(url.trim()).ok_or(MailtoError::NotMailto)?;
        let (path, query) = match rest.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (rest, None),
        };
        let mut m = Mailto { to: addresses(&decode(path)?), ..Default::default() };
        for field in query.into_iter().flat_map(|q| q.split('&')).filter(|f| !f.is_empty()) {
            let (name, value) = field.split_once('=').unwrap_or((field, ""));
            let value = decode(value)?;
            match decode(name)?.to_ascii_lowercase().as_str() {
                "to" => m.to.extend(addresses(&value)),
                "cc" => m.cc.extend(addresses(&value)),
                "bcc" => m.bcc.extend(addresses(&value)),
                "subject" => m.subject = Some(value),
                "body" => m.body = Some(value.replace("\r\n", "\n")),
                "in-reply-to" => m.in_reply_to = Some(value),
                // RFC 6068 §6: unknown and unsafe header fields are ignored.
                _ => {}
            }
        }
        Ok(m)
    }
}

fn strip_scheme(s: &str) -> Option<&str> {
    let (scheme, rest) = s.split_once(':')?;
    scheme.eq_ignore_ascii_case("mailto").then_some(rest)
}

fn addresses(s: &str) -> Vec<String> {
    s.split(',').map(str::trim).filter(|a| !a.is_empty()).map(str::to_string).collect()
}

/// Percent-decoding as UTF-8. `+` is literal in RFC 6068 (not a space).
fn decode(s: &str) -> Result<String, MailtoError> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3).ok_or(MailtoError::BadEncoding)?;
            let hex = std::str::from_utf8(hex).map_err(|_| MailtoError::BadEncoding)?;
            out.push(u8::from_str_radix(hex, 16).map_err(|_| MailtoError::BadEncoding)?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| MailtoError::BadEncoding)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plt_10_acceptance_mailto_fills_to_cc_subject_and_two_line_body() {
        let m = Mailto::parse("mailto:a@x.com?cc=b@x.com&subject=Hi%20there&body=Line1%0ALine2").unwrap();
        assert_eq!(m.to, ["a@x.com"]);
        assert_eq!(m.cc, ["b@x.com"]);
        assert_eq!(m.subject.as_deref(), Some("Hi there"));
        assert_eq!(m.body.as_deref(), Some("Line1\nLine2"));
        assert_eq!(m.body.unwrap().lines().count(), 2);
    }

    #[test]
    fn plt_10_rfc6068_fields_bcc_multiple_to_and_utf8() {
        let m = Mailto::parse(
            "MAILTO:a@x.com,%20c@x.com?to=d@x.com&bcc=e@x.com&body=caf%C3%A9%0D%0A1+1&X-Evil=1",
        )
        .unwrap();
        assert_eq!(m.to, ["a@x.com", "c@x.com", "d@x.com"]);
        assert_eq!(m.bcc, ["e@x.com"]);
        assert_eq!(m.body.as_deref(), Some("café\n1+1"));
        assert_eq!(Mailto::parse("http://x"), Err(MailtoError::NotMailto));
        assert_eq!(Mailto::parse("mailto:a?subject=%E9"), Err(MailtoError::BadEncoding));
    }
}
