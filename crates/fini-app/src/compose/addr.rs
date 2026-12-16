//! RFC 5322 address lists as people paste them (REQ-CMP-26), and the small
//! helpers compose needs to compare addresses.

use fini_core::mail::Address;

/// One recipient token: valid, or the text that failed to parse (shown red).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token {
    Valid(Address),
    Invalid(String),
}

impl Token {
    pub fn is_valid(&self) -> bool {
        matches!(self, Token::Valid(_))
    }
    pub fn text(&self) -> String {
        match self {
            Token::Valid(a) => display(a),
            Token::Invalid(s) => s.clone(),
        }
    }
}

/// `Name <email>` or the bare address.
pub fn display(a: &Address) -> String {
    match &a.name {
        Some(n) if !n.is_empty() => format!("{n} <{}>", a.email),
        _ => a.email.clone(),
    }
}

/// Split on `,`, `;` and newlines outside quotes and angle brackets.
fn split(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut q, mut angle) = (vec![], String::new(), false, false);
    for c in s.chars() {
        match c {
            '"' => {
                q = !q;
                cur.push(c)
            }
            '<' if !q => {
                angle = true;
                cur.push(c)
            }
            '>' if !q => {
                angle = false;
                cur.push(c)
            }
            ',' | ';' | '\n' | '\r' if !q && !angle => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()
}

/// A plausible addr-spec: one `@`, a non-empty local part, a dotted domain, no spaces.
pub fn valid_email(e: &str) -> bool {
    let Some((local, domain)) = e.split_once('@') else { return false };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !e.chars().any(|c| c.is_whitespace() || c == '<' || c == '>' || c == '"' || c == ',')
}

fn parse_one(t: &str) -> Token {
    let t = t.trim();
    if let (Some(a), Some(b)) = (t.rfind('<'), t.rfind('>')) {
        if a < b {
            let email = t[a + 1..b].trim().to_string();
            let name = t[..a].trim().trim_matches('"').trim().to_string();
            if valid_email(&email) {
                return Token::Valid(Address { name: (!name.is_empty()).then_some(name), email });
            }
            return Token::Invalid(t.to_string());
        }
    }
    if valid_email(t) {
        Token::Valid(Address { name: None, email: t.to_string() })
    } else {
        Token::Invalid(t.to_string())
    }
}

/// Byte index just past the last separator outside quotes and angle brackets.
fn pending_start(s: &str) -> usize {
    let (mut q, mut angle, mut at) = (false, false, 0);
    for (i, c) in s.char_indices() {
        match c {
            '"' => q = !q,
            '<' if !q => angle = true,
            '>' if !q => angle = false,
            ',' | ';' | '\n' | '\r' if !q && !angle => at = i + c.len_utf8(),
            _ => {}
        }
    }
    at
}

/// A recipient field as it is edited: the committed list (tokens) and the
/// text still being typed after it, which is never judged until committed.
pub fn split_pending(s: &str) -> (&str, &str) {
    s.split_at(pending_start(s))
}

/// Commit what is being typed (comma, Enter, Tab or leaving the field): the
/// field then ends in a separator, so every address in it is a token.
pub fn commit(s: &str) -> String {
    let (_, pending) = split_pending(s);
    if pending.trim().is_empty() {
        return s.to_string();
    }
    format!("{}, ", s.trim_end())
}

/// Backspace with nothing typed: the field without its last token, or None
/// when there is typed text (Backspace edits it) or no token to remove.
pub fn drop_last_token(s: &str) -> Option<String> {
    let (committed, pending) = split_pending(s);
    if !pending.trim().is_empty() {
        return None;
    }
    let mut tokens = split(committed);
    tokens.pop()?;
    Some(if tokens.is_empty() { String::new() } else { format!("{}, ", tokens.join(", ")) })
}

/// Parse a pasted or typed recipient list into tokens.
pub fn parse_list(s: &str) -> Vec<Token> {
    split(s).iter().map(|t| parse_one(t)).collect()
}

/// The valid addresses of a field.
pub fn addresses(s: &str) -> Vec<Address> {
    parse_list(s)
        .into_iter()
        .filter_map(|t| match t {
            Token::Valid(a) => Some(a),
            Token::Invalid(_) => None,
        })
        .collect()
}

/// Back to field text, one token per comma.
pub fn join(addrs: &[Address]) -> String {
    addrs.iter().map(display).collect::<Vec<_>>().join(", ")
}

pub fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// Remove duplicates (case-insensitive), keeping the first.
pub fn dedupe(v: Vec<Address>) -> Vec<Address> {
    let mut out: Vec<Address> = vec![];
    for a in v {
        if !out.iter().any(|b| same(&a.email, &b.email)) {
            out.push(a);
        }
    }
    out
}
