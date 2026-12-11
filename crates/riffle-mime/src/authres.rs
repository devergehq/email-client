//! RFC 8601 `Authentication-Results` and RFC 8617 `ARC-Authentication-Results` parsing.
//!
//! Lenient on purpose: Exchange Online omits the `authserv-id` (an RFC 8601
//! deviation, 02 "Provider trust boundaries"), and writes `;` without spaces.

use serde::{Deserialize, Serialize};

/// The result keyword of one method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthStatus {
    Pass,
    Fail,
    SoftFail,
    Neutral,
    None,
    TempError,
    PermError,
    Policy,
    BestGuessPass,
    Other,
}

impl AuthStatus {
    pub fn parse(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "pass" => Self::Pass,
            "fail" | "hardfail" => Self::Fail,
            "softfail" => Self::SoftFail,
            "neutral" => Self::Neutral,
            "none" => Self::None,
            "temperror" => Self::TempError,
            "permerror" => Self::PermError,
            "policy" => Self::Policy,
            "bestguesspass" => Self::BestGuessPass,
            _ => Self::Other,
        }
    }

    /// The text shown beside the colour (REQ-RDR-19: colour plus text).
    pub fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::SoftFail => "softfail",
            Self::Neutral => "neutral",
            Self::None => "none",
            Self::TempError => "temperror",
            Self::PermError => "permerror",
            Self::Policy => "policy",
            Self::BestGuessPass => "bestguesspass",
            Self::Other => "other",
        }
    }
}

/// One `method=result` entry with its properties.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodResult {
    /// Lower-case method name: `spf`, `dkim`, `dmarc`, `arc`, `compauth`, …
    pub method: String,
    pub status: AuthStatus,
    /// `ptype.property=value` and bare `key=value` pairs, in order.
    pub props: Vec<(String, String)>,
    /// The comment text, if any (e.g. Gmail's `(p=QUARANTINE …)`).
    pub comment: Option<String>,
}

impl MethodResult {
    pub fn prop(&self, key: &str) -> Option<&str> {
        self.props
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// DKIM signing domain: `header.d`, else the domain of `header.i`.
    pub fn dkim_domain(&self) -> Option<String> {
        if let Some(d) = self.prop("header.d") {
            return Some(d.to_ascii_lowercase());
        }
        self.prop("header.i")
            .and_then(|i| i.rsplit('@').next())
            .map(|d| d.to_ascii_lowercase())
    }

    /// DMARC policy, from Gmail's comment `p=…` or Microsoft's `action=`.
    pub fn dmarc_policy(&self) -> Option<String> {
        if let Some(c) = &self.comment {
            for tok in c.split_whitespace() {
                if let Some(p) = tok.strip_prefix("p=") {
                    return Some(p.to_ascii_lowercase());
                }
            }
        }
        self.prop("action").map(|a| a.to_ascii_lowercase())
    }
}

/// A parsed `Authentication-Results` or `ARC-Authentication-Results` value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthResults {
    /// `None` when the writer omitted it (Exchange Online).
    pub authserv_id: Option<String>,
    /// ARC instance (`i=`), for `ARC-Authentication-Results`.
    pub arc_instance: Option<u32>,
    pub results: Vec<MethodResult>,
}

impl AuthResults {
    pub fn methods<'a>(&'a self, m: &'a str) -> impl Iterator<Item = &'a MethodResult> + 'a {
        self.results.iter().filter(move |r| r.method == m)
    }

    pub fn first<'a>(&'a self, m: &'a str) -> Option<&'a MethodResult> {
        self.methods(m).next()
    }
}

/// Parse an `Authentication-Results` value (unfolded).
pub fn parse_auth_results(value: &str) -> AuthResults {
    parse_inner(value, false)
}

/// Parse an `ARC-Authentication-Results` value: `i=N; authserv-id; …`.
pub fn parse_arc_auth_results(value: &str) -> AuthResults {
    parse_inner(value, true)
}

fn parse_inner(value: &str, arc: bool) -> AuthResults {
    let segments = split_segments(value);
    let mut iter = segments.into_iter().peekable();
    let mut arc_instance = None;
    if arc {
        if let Some((seg, _)) = iter.peek() {
            let t = seg.trim();
            if let Some(n) = t.strip_prefix("i=").or_else(|| t.strip_prefix("I=")) {
                arc_instance = n.trim().parse().ok();
                iter.next();
            }
        }
    }
    let mut authserv_id = None;
    if let Some((seg, _)) = iter.peek() {
        let t = seg.trim();
        if !t.is_empty() && !t.contains('=') {
            // authserv-id [version]
            authserv_id = t.split_whitespace().next().map(|s| s.to_ascii_lowercase());
            iter.next();
        } else if t.eq_ignore_ascii_case("none") {
            iter.next();
        }
    }
    let mut results = Vec::new();
    for (seg, comment) in iter {
        let t = seg.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("none") {
            continue;
        }
        let mut toks = t.split_whitespace();
        let Some(first) = toks.next() else { continue };
        let Some((m, r)) = first.split_once('=') else {
            continue;
        };
        let mut props = Vec::new();
        for tok in toks {
            if let Some((k, v)) = tok.split_once('=') {
                props.push((k.to_ascii_lowercase(), v.trim_matches('"').to_string()));
            }
        }
        results.push(MethodResult {
            method: m.to_ascii_lowercase(),
            status: AuthStatus::parse(r),
            props,
            comment,
        });
    }
    AuthResults {
        authserv_id,
        arc_instance,
        results,
    }
}

/// Split on `;` outside comments and quotes. Each segment has its comment
/// text removed and returned beside it.
fn split_segments(value: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut seg = String::new();
    let mut comment = String::new();
    let mut depth = 0usize;
    let mut quoted = false;
    let mut has_comment = false;
    for c in value.chars() {
        match c {
            '"' if depth == 0 => {
                quoted = !quoted;
                seg.push(c);
            }
            '(' if !quoted => {
                if depth > 0 {
                    comment.push(c);
                }
                depth += 1;
                has_comment = true;
                seg.push(' ');
            }
            ')' if !quoted && depth > 0 => {
                depth -= 1;
                if depth > 0 {
                    comment.push(c);
                } else {
                    comment.push(' ');
                }
            }
            ';' if depth == 0 && !quoted => {
                out.push((
                    std::mem::take(&mut seg),
                    has_comment.then(|| comment.trim().to_string()),
                ));
                comment.clear();
                has_comment = false;
            }
            _ if depth > 0 => comment.push(c),
            _ => seg.push(c),
        }
    }
    if !seg.trim().is_empty() {
        out.push((seg, has_comment.then(|| comment.trim().to_string())));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gmail_header() {
        let v = "mx.provider.test; dkim=pass header.i=@example.com header.s=s1 header.b=abc; spf=fail (google.com: domain of a@b does not designate 1.2.3.4) smtp.mailfrom=bounce@example.com; dmarc=fail (p=QUARANTINE sp=QUARANTINE dis=QUARANTINE) header.from=example.com";
        let r = parse_auth_results(v);
        assert_eq!(r.authserv_id.as_deref(), Some("mx.provider.test"));
        assert_eq!(r.results.len(), 3);
        assert_eq!(r.first("dkim").unwrap().dkim_domain().as_deref(), Some("example.com"));
        assert_eq!(r.first("dkim").unwrap().prop("header.s"), Some("s1"));
        assert_eq!(r.first("spf").unwrap().status, AuthStatus::Fail);
        assert_eq!(r.first("dmarc").unwrap().dmarc_policy().as_deref(), Some("quarantine"));
    }

    #[test]
    fn parses_exchange_header_without_authserv_id() {
        let v = "spf=fail (sender IP is 198.51.100.7) smtp.mailfrom=example.com; dkim=fail (signature did not verify) header.d=example.com;dmarc=fail action=quarantine header.from=example.com;compauth=fail reason=000";
        let r = parse_auth_results(v);
        assert_eq!(r.authserv_id, None);
        assert_eq!(r.results.len(), 4);
        assert_eq!(r.first("dmarc").unwrap().status, AuthStatus::Fail);
        assert_eq!(r.first("dmarc").unwrap().dmarc_policy().as_deref(), Some("quarantine"));
    }

    #[test]
    fn parses_arc_instance_and_version() {
        let r = parse_arc_auth_results("i=1; mx.tenant.test 1; spf=pass smtp.mailfrom=example.com; dmarc=pass action=none header.from=example.com");
        assert_eq!(r.arc_instance, Some(1));
        assert_eq!(r.authserv_id.as_deref(), Some("mx.tenant.test"));
        assert_eq!(r.results.len(), 2);
    }
}
