//! Which `Authentication-Results` header is trusted (REQ-SEC-13, REQ-RDR-21, D46, D48, D62).
//!
//! The provider rows come from `data/trust-boundaries.json`, the single data
//! file for 02's "Provider trust boundaries" table (REQ-PRV-38). No host name
//! or `authserv-id` is written in this file.

use crate::authres::{parse_arc_auth_results, parse_auth_results, AuthResults};
use crate::headers::RawHeader;
use serde::{Deserialize, Serialize};

const DATA: &str = include_str!("../data/trust-boundaries.json");

/// Where the provider writes its own `Authentication-Results` relative to the boundary hop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    /// Directly below the boundary hop, only `Received-SPF` between (Google).
    Below,
    /// Topmost one above the boundary hop (Microsoft 365).
    Above,
    /// Topmost header with the configured `authserv-id` (generic IMAP / JMAP).
    Topmost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HostMatch {
    Exact,
    Suffix,
}

/// One row of the "Provider trust boundaries" table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderBoundary {
    pub id: String,
    pub name: String,
    pub boundary_host: String,
    pub boundary_match: HostMatch,
    pub internal_hops: Vec<String>,
    pub authserv_id: Option<String>,
    pub position: Position,
    pub arc_authserv_id: Option<String>,
}

impl ProviderBoundary {
    /// Row for a Tier 3 account: the configured receiving host is boundary and `authserv-id`.
    pub fn generic(receiving_host: &str) -> Self {
        Self {
            id: "generic".into(),
            name: receiving_host.into(),
            boundary_host: receiving_host.to_ascii_lowercase(),
            boundary_match: HostMatch::Exact,
            internal_hops: vec![],
            authserv_id: Some(receiving_host.to_ascii_lowercase()),
            position: Position::Topmost,
            arc_authserv_id: None,
        }
    }

    fn host_matches(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        match self.boundary_match {
            HostMatch::Exact => host == self.boundary_host,
            HostMatch::Suffix => host.ends_with(&self.boundary_host),
        }
    }
}

/// The whole table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustBoundaries {
    pub providers: Vec<ProviderBoundary>,
}

impl TrustBoundaries {
    /// The bundled table.
    pub fn bundled() -> Self {
        Self::from_json(DATA).expect("bundled trust-boundaries.json parses")
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    pub fn provider(&self, id: &str) -> Option<&ProviderBoundary> {
        self.providers.iter().find(|p| p.id == id)
    }
}

/// Which header kind a claimed header is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthHeaderKind {
    AuthenticationResults,
    ArcAuthenticationResults,
}

/// One `Authentication-Results`/`ARC-Authentication-Results` header with its position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthHeader {
    /// Index in the top-down header list.
    pub index: usize,
    pub kind: AuthHeaderKind,
    /// The header value exactly as written.
    pub raw_value: String,
    pub parsed: AuthResults,
}

/// The single trusted verdict plus everything shown under "Claimed by sender".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthVerdict {
    /// `None` means the panel says "No provider verdict".
    pub provider: Option<AuthHeader>,
    /// Every other auth header: displayed as the sender's claim, never used for a decision.
    pub claimed: Vec<AuthHeader>,
    /// Index of the boundary hop, if found.
    pub boundary_index: Option<usize>,
}

/// The text the panel shows when there is no provider verdict.
pub const NO_PROVIDER_VERDICT: &str = "No provider verdict";
/// The heading of the collapsed group of untrusted headers (D46).
pub const CLAIMED_BY_SENDER: &str = "Claimed by sender";

/// `by` host of a `Received` value: the token after the word `by`.
pub fn received_by_host(value: &str) -> Option<String> {
    let toks: Vec<&str> = value.split_whitespace().collect();
    toks.iter()
        .position(|t| t.eq_ignore_ascii_case("by"))
        .and_then(|i| toks.get(i + 1))
        .map(|h| h.trim_end_matches([';', '.']).to_ascii_lowercase())
}

/// Choose the provider verdict for a message delivered to an account of `provider`.
pub fn select_verdict(headers: &[RawHeader], provider: &ProviderBoundary) -> AuthVerdict {
    let auth: Vec<AuthHeader> = headers
        .iter()
        .enumerate()
        .filter_map(|(i, h)| {
            if h.is("Authentication-Results") {
                Some(AuthHeader {
                    index: i,
                    kind: AuthHeaderKind::AuthenticationResults,
                    raw_value: h.raw_value.clone(),
                    parsed: parse_auth_results(&h.value),
                })
            } else if h.is("ARC-Authentication-Results") {
                Some(AuthHeader {
                    index: i,
                    kind: AuthHeaderKind::ArcAuthenticationResults,
                    raw_value: h.raw_value.clone(),
                    parsed: parse_arc_auth_results(&h.value),
                })
            } else {
                None
            }
        })
        .collect();

    // The boundary hop: topmost Received whose `by` host is the provider's inbound edge.
    // Internal hops (02 table) never match the boundary host, so reading top-down skips them.
    let boundary = headers.iter().enumerate().find_map(|(i, h)| {
        if !h.is("Received") {
            return None;
        }
        let by = received_by_host(&h.value)?;
        if provider.internal_hops.iter().any(|p| by.starts_with(p.as_str()) || by.ends_with(p.as_str())) {
            return None;
        }
        provider.host_matches(&by).then_some(i)
    });

    let chosen: Option<usize> = boundary.and_then(|b| choose(headers, &auth, provider, b));

    let mut provider_hdr = None;
    let mut claimed = Vec::new();
    for a in auth {
        if Some(a.index) == chosen {
            provider_hdr = Some(a);
        } else {
            claimed.push(a);
        }
    }
    AuthVerdict {
        provider: provider_hdr,
        claimed,
        boundary_index: boundary,
    }
}

fn id_is(a: &AuthHeader, want: Option<&str>) -> bool {
    match want {
        Some(w) => a.parsed.authserv_id.as_deref() == Some(&w.to_ascii_lowercase()),
        None => false,
    }
}

fn choose(
    headers: &[RawHeader],
    auth: &[AuthHeader],
    p: &ProviderBoundary,
    b: usize,
) -> Option<usize> {
    let arc_above = || {
        auth.iter()
            .filter(|a| {
                a.index < b
                    && a.kind == AuthHeaderKind::ArcAuthenticationResults
                    && id_is(a, p.arc_authserv_id.as_deref())
            })
            .max_by_key(|a| a.parsed.arc_instance.unwrap_or(0))
            .map(|a| a.index)
    };
    match p.position {
        Position::Below => {
            if let Some(i) = arc_above() {
                return Some(i);
            }
            // First header below the boundary, skipping only Received-SPF.
            let next = headers
                .iter()
                .enumerate()
                .skip(b + 1)
                .find(|(_, h)| !h.is("Received-SPF"))?;
            auth.iter()
                .find(|a| {
                    a.index == next.0
                        && a.kind == AuthHeaderKind::AuthenticationResults
                        && id_is(a, p.authserv_id.as_deref())
                })
                .map(|a| a.index)
        }
        Position::Above => auth
            .iter()
            .filter(|a| a.index < b && a.kind == AuthHeaderKind::AuthenticationResults)
            .map(|a| a.index)
            .min()
            .or_else(arc_above),
        Position::Topmost => auth
            .iter()
            .find(|a| {
                a.kind == AuthHeaderKind::AuthenticationResults && id_is(a, p.authserv_id.as_deref())
            })
            .map(|a| a.index),
    }
}

impl AuthVerdict {
    /// The DMARC status of the provider verdict only. Claimed headers never count.
    pub fn dmarc(&self) -> Option<crate::authres::AuthStatus> {
        self.provider.as_ref()?.parsed.first("dmarc").map(|m| m.status)
    }

    /// REQ-SEC-15 banner: DMARC fail, or SPF and DKIM both failing, in the provider verdict.
    /// Returns the banner text naming the claimed sender domain.
    pub fn dmarc_fail_banner(&self, from_domain: &str) -> Option<String> {
        use crate::authres::AuthStatus::*;
        let p = &self.provider.as_ref()?.parsed;
        let dmarc_fail = p.first("dmarc").is_some_and(|m| m.status == Fail);
        let spf_fail = p.first("spf").is_some_and(|m| matches!(m.status, Fail | SoftFail));
        let dkim_fail = p.first("dkim").is_some_and(|m| m.status == Fail)
            && !p.methods("dkim").any(|m| m.status == Pass);
        (dmarc_fail || (spf_fail && dkim_fail)).then(|| {
            format!("This message claims to be from {from_domain}, but failed the provider's authentication checks.")
        })
    }
}
