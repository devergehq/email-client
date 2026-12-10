//! Per-provider trust-boundary data (02 "Provider trust boundaries", decisions.md D48,
//! REQ-PRV-38). This is the **single source** the authentication-header parser (15
//! REQ-SEC-13) and the reader display (04 REQ-RDR-21) read. No other non-test file may
//! name these hosts.
//!
//! The spec text places this table "in `riffle-core`". It lives in `riffle-provider` for
//! now because this worker does not own `riffle-core`; it moves unchanged if the
//! orchestrator decides so.

use crate::model::ProviderKind;

/// Where the provider writes its own `Authentication-Results` relative to the boundary hop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthResultsPosition {
    /// Directly below the boundary hop, only `Received-SPF` between them (Google).
    BelowBoundary,
    /// Above the boundary hop; the topmost one there (Microsoft).
    AboveBoundary,
    /// The topmost header with the configured `authserv-id` (generic IMAP/JMAP).
    TopmostWithAuthservId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundaryHost {
    /// `Received: … by <host>` must equal this host.
    Exact(String),
    /// `Received: … by <host>` must end with this suffix (it starts with a dot).
    Suffix(String),
    /// The account's configured receiving host (Settings → Accounts).
    Configured,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcIdentity {
    pub authserv_id: String,
    pub seal_domain: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustBoundary {
    pub inbound_boundary: BoundaryHost,
    /// `by` host patterns for internal hops above the boundary (skipped). A leading `*.`
    /// means "any host under"; `2002:` means an IPv6 literal with no host name.
    pub internal_hops: Vec<String>,
    /// `None` where the provider omits it (Exchange Online).
    pub authserv_id: Option<String>,
    pub auth_results_position: AuthResultsPosition,
    pub arc: Option<ArcIdentity>,
}

/// The table, as data. Tests may build a modified copy (REQ-PRV-38's "change the Google
/// boundary host to a test value").
pub fn trust_boundary(kind: ProviderKind) -> TrustBoundary {
    match kind {
        ProviderKind::Gmail => TrustBoundary {
            inbound_boundary: BoundaryHost::Exact("mx.google.com".into()),
            internal_hops: vec!["2002:".into()],
            authserv_id: Some("mx.google.com".into()),
            auth_results_position: AuthResultsPosition::BelowBoundary,
            arc: Some(ArcIdentity { authserv_id: "mx.google.com".into(), seal_domain: "google.com".into() }),
        },
        ProviderKind::Microsoft => TrustBoundary {
            inbound_boundary: BoundaryHost::Suffix(".mail.protection.outlook.com".into()),
            internal_hops: vec!["*.prod.outlook.com".into(), "*.outlook.office365.com".into()],
            authserv_id: None,
            auth_results_position: AuthResultsPosition::AboveBoundary,
            arc: Some(ArcIdentity {
                authserv_id: "mx.microsoft.com".into(),
                seal_domain: "microsoft.com".into(),
            }),
        },
        ProviderKind::Imap | ProviderKind::Jmap => TrustBoundary {
            inbound_boundary: BoundaryHost::Configured,
            internal_hops: vec![],
            authserv_id: None,
            auth_results_position: AuthResultsPosition::TopmostWithAuthservId,
            arc: None,
        },
    }
}

impl TrustBoundary {
    /// Whether a `Received: … by <host>` value is this provider's inbound edge.
    pub fn is_boundary_host(&self, by_host: &str, configured: Option<&str>) -> bool {
        let h = by_host.trim().to_ascii_lowercase();
        match &self.inbound_boundary {
            BoundaryHost::Exact(x) => h == *x,
            BoundaryHost::Suffix(s) => h.ends_with(s.as_str()),
            BoundaryHost::Configured => configured.is_some_and(|c| h == c.to_ascii_lowercase()),
        }
    }
}

impl TrustBoundary {
    /// The parser's view of this row (`riffle_core::security::auth::TrustRule`, REQ-SEC-13,
    /// REQ-RDR-21). A `Configured` boundary becomes `Exact` of the account's receiving host;
    /// with no host configured there is no boundary hop to find, so there is no rule and the
    /// message has no provider verdict.
    pub fn trust_rule(&self, configured_host: Option<&str>) -> Option<riffle_core::security::auth::TrustRule> {
        use riffle_core::security::auth::{BoundaryMatch, ResultsPosition, TrustRule};
        let boundary = match &self.inbound_boundary {
            BoundaryHost::Exact(h) => BoundaryMatch::Exact(h.clone()),
            BoundaryHost::Suffix(s) => BoundaryMatch::Suffix(s.clone()),
            BoundaryHost::Configured => BoundaryMatch::Exact(configured_host?.trim().to_ascii_lowercase()),
        };
        Some(TrustRule {
            boundary,
            authserv_id: self.authserv_id.clone(),
            position: match self.auth_results_position {
                AuthResultsPosition::BelowBoundary => ResultsPosition::BelowBoundary,
                AuthResultsPosition::AboveBoundary => ResultsPosition::AboveBoundary,
                AuthResultsPosition::TopmostWithAuthservId => ResultsPosition::TopmostWithAuthservId,
            },
            arc_authserv_id: self.arc.as_ref().map(|a| a.authserv_id.clone()),
        })
    }
}

/// The rule for an account's provider (see [`TrustBoundary::trust_rule`]).
pub fn trust_rule(kind: ProviderKind, configured_host: Option<&str>) -> Option<riffle_core::security::auth::TrustRule> {
    trust_boundary(kind).trust_rule(configured_host)
}
