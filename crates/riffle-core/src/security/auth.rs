//! Choosing the one trusted provider authentication verdict (15 D4,
//! REQ-SEC-13; decisions D46, D48, D62; 02 "Provider trust boundaries").
//!
//! Headers are read top-down (newest hop first). Trust is anchored on the
//! provider's **boundary hop**: the topmost `Received` whose `by` host is the
//! provider's inbound edge. Everything above it was written by the provider;
//! anything below may be forged by the sender.
//!
//! - Google: the `ARC-Authentication-Results` above the boundary with
//!   authserv-id `mx.google.com` and the highest instance; else the first
//!   `Authentication-Results` below the boundary, if its authserv-id is
//!   `mx.google.com` and only `Received-SPF` lies between.
//! - Microsoft: the topmost `Authentication-Results` above the boundary
//!   (Exchange Online writes it without an authserv-id); else an
//!   `ARC-Authentication-Results` with `mx.microsoft.com` above it.
//! - No boundary hop: no provider verdict.
//!
//! Every other `Authentication-Results` / `ARC-Authentication-Results` is
//! **claimed by sender**: listed for display, never used for a verdict,
//! warning, badge or class decision.

/// One header, unfolded, in message order (top-down).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Header {
    pub name: String,
    pub value: String,
}

/// Split a header block (up to the first blank line) into unfolded headers.
pub fn parse_headers(raw: &str) -> Vec<Header> {
    let mut out: Vec<Header> = Vec::new();
    for line in raw.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            break;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(h) = out.last_mut() {
                h.value.push(' ');
                h.value.push_str(line.trim());
            }
        } else if let Some((n, v)) = line.split_once(':') {
            out.push(Header { name: n.trim().to_owned(), value: v.trim().to_owned() });
        }
    }
    out
}

/// The provider whose verdict is trusted: the account's own provider.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrustProvider {
    Google,
    Microsoft,
}

/// 02's "Provider trust boundaries" rows (decisions D48).
impl TrustProvider {
    fn is_boundary_host(self, host: &str) -> bool {
        let h = host.to_ascii_lowercase();
        match self {
            TrustProvider::Google => h == "mx.google.com",
            TrustProvider::Microsoft => h.ends_with(".mail.protection.outlook.com"),
        }
    }
    fn authserv_id(self) -> &'static str {
        match self {
            TrustProvider::Google => "mx.google.com",
            TrustProvider::Microsoft => "",
        }
    }
    fn arc_authserv_id(self) -> &'static str {
        match self {
            TrustProvider::Google => "mx.google.com",
            TrustProvider::Microsoft => "mx.microsoft.com",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AuthResult {
    Pass,
    Fail,
    SoftFail,
    Neutral,
    None,
    TempError,
    PermError,
    Other,
}

impl AuthResult {
    fn parse(s: &str) -> AuthResult {
        match s.to_ascii_lowercase().as_str() {
            "pass" => AuthResult::Pass,
            "fail" => AuthResult::Fail,
            "softfail" => AuthResult::SoftFail,
            "neutral" => AuthResult::Neutral,
            "none" => AuthResult::None,
            "temperror" => AuthResult::TempError,
            "permerror" => AuthResult::PermError,
            _ => AuthResult::Other,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            AuthResult::Pass => "pass",
            AuthResult::Fail => "fail",
            AuthResult::SoftFail => "softfail",
            AuthResult::Neutral => "neutral",
            AuthResult::None => "none",
            AuthResult::TempError => "temperror",
            AuthResult::PermError => "permerror",
            AuthResult::Other => "other",
        }
    }
}

/// Parsed results from one `Authentication-Results`-style header.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AuthResults {
    /// Empty when the header has none (Exchange Online).
    pub authserv_id: String,
    /// ARC instance, for `ARC-Authentication-Results`.
    pub instance: Option<u32>,
    pub spf: Option<AuthResult>,
    pub dkim: Option<AuthResult>,
    pub dmarc: Option<AuthResult>,
    pub compauth: Option<AuthResult>,
    /// Domain in `header.from=`, if given.
    pub header_from: Option<String>,
}

const METHODS: &[&str] = &["spf", "dkim", "dmarc", "compauth", "arc"];

fn is_method_segment(seg: &str) -> bool {
    let s = seg.trim_start().to_ascii_lowercase();
    METHODS.iter().any(|m| s.starts_with(&format!("{m}=")))
}

/// Parse an `Authentication-Results` or `ARC-Authentication-Results` value.
pub fn parse_auth_results(value: &str, arc: bool) -> AuthResults {
    let mut segs: Vec<&str> = value.split(';').map(str::trim).filter(|s| !s.is_empty()).collect();
    let mut r = AuthResults::default();
    if arc {
        if let Some(first) = segs.first() {
            if let Some(i) = first.strip_prefix("i=") {
                r.instance = i.trim().parse().ok();
                segs.remove(0);
            }
        }
    }
    if let Some(first) = segs.first() {
        if !is_method_segment(first) {
            // `mx.microsoft.com 1` carries a version after the id.
            r.authserv_id = first.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
            segs.remove(0);
        }
    }
    for seg in segs {
        let Some((method, rest)) = seg.split_once('=') else { continue };
        let result = AuthResult::parse(rest.split(|c: char| c.is_whitespace() || c == '(').next().unwrap_or(""));
        match method.trim().to_ascii_lowercase().as_str() {
            "spf" => r.spf = r.spf.or(Some(result)),
            "dkim" => r.dkim = r.dkim.or(Some(result)),
            "dmarc" => {
                r.dmarc = r.dmarc.or(Some(result));
                if let Some(i) = seg.find("header.from=") {
                    let d = seg[i + 12..].split(|c: char| c.is_whitespace() || c == ';').next().unwrap_or("");
                    r.header_from = Some(d.to_ascii_lowercase());
                }
            }
            "compauth" => r.compauth = r.compauth.or(Some(result)),
            _ => {}
        }
    }
    r
}

/// The `by` host of a `Received` value.
pub fn received_by_host(value: &str) -> Option<String> {
    let toks: Vec<&str> = value.split_whitespace().collect();
    toks.iter().position(|t| t.eq_ignore_ascii_case("by")).and_then(|i| toks.get(i + 1)).map(|h| h.trim_end_matches(';').to_ascii_lowercase())
}

fn is_ar(h: &Header) -> bool {
    h.name.eq_ignore_ascii_case("Authentication-Results")
}
fn is_aar(h: &Header) -> bool {
    h.name.eq_ignore_ascii_case("ARC-Authentication-Results")
}

/// A header that claimed results but is not the trusted one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ClaimedHeader {
    /// Position in the header list.
    pub index: usize,
    pub name: String,
    pub value: String,
}

/// The outcome of D4 for one message.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProviderVerdict {
    /// Index of the boundary hop, if found.
    pub boundary: Option<usize>,
    /// Index and parsed results of the trusted header; `None` shows
    /// "No provider verdict".
    pub trusted: Option<(usize, AuthResults)>,
    /// Every other AR/AAR header, shown under "Claimed by sender".
    pub claimed: Vec<ClaimedHeader>,
}

impl ProviderVerdict {
    pub fn results(&self) -> Option<&AuthResults> {
        self.trusted.as_ref().map(|(_, r)| r)
    }

    /// The metadata panel's summary line.
    pub fn panel_text(&self) -> String {
        match self.results() {
            None => "No provider verdict".into(),
            Some(r) => {
                let f = |n: &str, v: Option<AuthResult>| v.map(|v| format!("{n} {}", v.as_str()));
                [f("SPF", r.spf), f("DKIM", r.dkim), f("DMARC", r.dmarc), f("compauth", r.compauth)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
            }
        }
    }
}

/// Apply D4 to a message's headers for an account on `provider`.
pub fn provider_verdict(headers: &[Header], provider: TrustProvider) -> ProviderVerdict {
    let boundary = headers
        .iter()
        .position(|h| h.name.eq_ignore_ascii_case("Received") && received_by_host(&h.value).is_some_and(|b| provider.is_boundary_host(&b)));
    let mut trusted: Option<(usize, AuthResults)> = None;
    if let Some(b) = boundary {
        trusted = match provider {
            TrustProvider::Google => {
                let arc = headers[..b]
                    .iter()
                    .enumerate()
                    .filter(|(_, h)| is_aar(h))
                    .map(|(i, h)| (i, parse_auth_results(&h.value, true)))
                    .filter(|(_, r)| r.authserv_id == provider.arc_authserv_id())
                    .max_by_key(|(_, r)| r.instance.unwrap_or(0));
                arc.or_else(|| {
                    headers[b + 1..]
                        .iter()
                        .enumerate()
                        .find(|(_, h)| !h.name.eq_ignore_ascii_case("Received-SPF"))
                        .filter(|(_, h)| is_ar(h))
                        .map(|(j, h)| (b + 1 + j, parse_auth_results(&h.value, false)))
                        .filter(|(_, r)| r.authserv_id == provider.authserv_id())
                })
            }
            TrustProvider::Microsoft => headers[..b]
                .iter()
                .enumerate()
                .find(|(_, h)| is_ar(h))
                .map(|(i, h)| (i, parse_auth_results(&h.value, false)))
                .or_else(|| {
                    headers[..b]
                        .iter()
                        .enumerate()
                        .filter(|(_, h)| is_aar(h))
                        .map(|(i, h)| (i, parse_auth_results(&h.value, true)))
                        .find(|(_, r)| r.authserv_id == provider.arc_authserv_id())
                }),
        };
    }
    let trusted_idx = trusted.as_ref().map(|(i, _)| *i);
    let claimed = headers
        .iter()
        .enumerate()
        .filter(|(i, h)| (is_ar(h) || is_aar(h)) && Some(*i) != trusted_idx)
        .map(|(i, h)| ClaimedHeader { index: i, name: h.name.clone(), value: h.value.clone() })
        .collect();
    ProviderVerdict { boundary, trusted, claimed }
}

/// REQ-SEC-15: DMARC `fail`, or SPF and DKIM both failing, from the trusted
/// verdict only.
pub fn is_auth_failure(v: &ProviderVerdict) -> bool {
    match v.results() {
        None => false,
        Some(r) => r.dmarc == Some(AuthResult::Fail) || (r.spf == Some(AuthResult::Fail) && r.dkim == Some(AuthResult::Fail)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GMAIL: &str = include_str!("../../fixtures/auth/gmail-base.txt");
    const EXCHANGE: &str = include_str!("../../fixtures/auth/exchange-base.txt");

    fn build(base: &str, forged: &[&str]) -> Vec<Header> {
        let lines: Vec<String> = base.lines().filter(|l| *l != "@@FORGED@@" || !forged.is_empty()).map(|l| {
            if l == "@@FORGED@@" { forged.join("\n") } else { l.to_string() }
        }).collect();
        parse_headers(&lines.join("\n"))
    }

    fn unmodified(base: &str) -> Vec<Header> {
        build(base, &[])
    }

    const FORGED_PASS_G: &str = "Authentication-Results: mx.google.com; dkim=pass header.i=@example.com; spf=pass smtp.mailfrom=example.com; dmarc=pass header.from=example.com";
    const FORGED_HOP_G: &str = "Received: from mail.sender.example by mx.google.com with ESMTPS id 9";
    const FORGED_EVIL_G: &str = "Authentication-Results: evil.example; dmarc=pass header.from=example.com";
    const FORGED_PASS_M: &str = "Authentication-Results: spf=pass smtp.mailfrom=example.com; dkim=pass header.d=example.com; dmarc=pass action=none header.from=example.com; compauth=pass reason=100";
    const TENANT_ARC_M: &str = "ARC-Authentication-Results: i=1; mx.microsoft.com 1; spf=pass smtp.mailfrom=example.com; dmarc=pass action=none header.from=example.com; dkim=pass header.d=example.com";

    fn dmarc(v: &ProviderVerdict) -> Option<AuthResult> {
        v.results().and_then(|r| r.dmarc)
    }

    fn assert_claimed_contains(v: &ProviderVerdict, needle: &str) {
        assert!(v.claimed.iter().any(|c| c.value.contains(needle)), "{needle} not under Claimed by sender: {:?}", v.claimed);
    }

    /// REQ-SEC-13 (Google half and Microsoft cases): G1–G3, M1–M3, N1.
    #[test]
    fn sec_13_provider_verdict_g1_g2_g3_m1_m2_m3_n1() {
        let baseline_g = provider_verdict(&unmodified(GMAIL), TrustProvider::Google);
        assert_eq!(dmarc(&baseline_g), Some(AuthResult::Fail));
        let baseline_warn = is_auth_failure(&baseline_g);
        assert!(baseline_warn);

        // G1: a forged `Authentication-Results: mx.google.com; dmarc=pass` below Google's real header.
        let g1 = provider_verdict(&build(GMAIL, &[FORGED_PASS_G]), TrustProvider::Google);
        assert_eq!(dmarc(&g1), Some(AuthResult::Fail));
        assert_eq!(g1.results().unwrap().instance, Some(1), "G1 trusts the provider's ARC set");
        assert_claimed_contains(&g1, "dmarc=pass");
        assert_eq!(is_auth_failure(&g1), baseline_warn);

        // G2: G1 with the ARC set removed: verdict from the AR directly below the boundary hop.
        let g2h: Vec<Header> = build(GMAIL, &[FORGED_PASS_G]).into_iter().filter(|h| !h.name.starts_with("ARC-")).collect();
        let g2 = provider_verdict(&g2h, TrustProvider::Google);
        assert_eq!(dmarc(&g2), Some(AuthResult::Fail));
        let (idx, _) = g2.trusted.as_ref().unwrap();
        assert_eq!(g2h[*idx - 1].name, "Received-SPF");
        assert_eq!(*idx - 2, g2.boundary.unwrap());
        assert_claimed_contains(&g2, "dmarc=pass");

        // G3: a forged `by mx.google.com` hop and `AR: evil.example; dmarc=pass` below the real boundary.
        let g3h = build(GMAIL, &[FORGED_HOP_G, FORGED_EVIL_G]);
        let g3 = provider_verdict(&g3h, TrustProvider::Google);
        assert_eq!(dmarc(&g3), Some(AuthResult::Fail));
        let real_boundary = g3h.iter().position(|h| h.name == "Received" && h.value.contains("by mx.google.com with ESMTPS id 3")).unwrap();
        assert_eq!(g3.boundary, Some(real_boundary), "topmost by mx.google.com hop is the boundary");
        assert_claimed_contains(&g3, "evil.example");
        assert_eq!(is_auth_failure(&g3), baseline_warn);

        // M1: unmodified Exchange Online capture.
        let m1 = provider_verdict(&unmodified(EXCHANGE), TrustProvider::Microsoft);
        let r = m1.results().unwrap();
        assert_eq!(r.authserv_id, "");
        assert_eq!((r.spf, r.dkim, r.dmarc, r.compauth), (Some(AuthResult::Fail), Some(AuthResult::Fail), Some(AuthResult::Fail), Some(AuthResult::Fail)));
        assert_eq!(m1.panel_text(), "SPF fail · DKIM fail · DMARC fail · compauth fail");
        let m_warn = is_auth_failure(&m1);

        // M2: forged pass AR below the boundary.
        let m2 = provider_verdict(&build(EXCHANGE, &[FORGED_PASS_M]), TrustProvider::Microsoft);
        assert_eq!(dmarc(&m2), Some(AuthResult::Fail));
        assert_claimed_contains(&m2, "compauth=pass");
        assert_eq!(is_auth_failure(&m2), m_warn);

        // M3: a sending tenant's ARC `mx.microsoft.com` below the boundary.
        let m3 = provider_verdict(&build(EXCHANGE, &[TENANT_ARC_M]), TrustProvider::Microsoft);
        assert_eq!(dmarc(&m3), Some(AuthResult::Fail));
        assert_claimed_contains(&m3, "mx.microsoft.com 1");
        assert_eq!(is_auth_failure(&m3), m_warn);

        // N1: G1 appended over IMAP with its boundary hop removed.
        let n1h: Vec<Header> = build(GMAIL, &[FORGED_PASS_G])
            .into_iter()
            .filter(|h| !(h.name == "Received" && received_by_host(&h.value).as_deref() == Some("mx.google.com")))
            .collect();
        let n1 = provider_verdict(&n1h, TrustProvider::Google);
        assert_eq!(n1.panel_text(), "No provider verdict");
        assert!(!is_auth_failure(&n1));
        assert_claimed_contains(&n1, "dmarc=pass");
    }

    #[test]
    fn parses_microsoft_arc_with_version_suffix() {
        let r = parse_auth_results("i=1; mx.microsoft.com 1; spf=pass smtp.mailfrom=example.com; dmarc=pass action=none header.from=example.com", true);
        assert_eq!((r.instance, r.authserv_id.as_str(), r.dmarc, r.header_from.as_deref()), (Some(1), "mx.microsoft.com", Some(AuthResult::Pass), Some("example.com")));
    }
}
