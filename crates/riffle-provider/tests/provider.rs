//! riffle-provider: provider-independent rules.

use riffle_provider::also_in::{normalise_message_id, AlsoInIndex};
use riffle_provider::catalog::{add_account_tiles, BuildProviders, COMING_LATER};
use riffle_provider::imap_policy::{check_generic_imap_host, ImapAuthMethod, ImapHostRefusal, LAUNCH_IMAP_AUTH_METHODS};
use riffle_provider::trust_boundary::{trust_boundary, BoundaryHost};
use riffle_provider::{AccountId, ProviderKind};
use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn rs_files(dir: &Path, skip_tests: bool) -> Vec<PathBuf> {
    let mut out = vec![];
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            if name == "target" || (skip_tests && (name == "tests" || name == "fixtures")) {
                continue;
            }
            out.extend(rs_files(&p, skip_tests));
        } else if name.ends_with(".rs") {
            out.push(p);
        }
    }
    out
}

/// Provider crates: everything that implements `Provider` for one provider.
const PROVIDER_CRATES: &[&str] = &["riffle-gmail", "riffle-graph", "riffle-imap", "riffle-jmap"];

/// The part of REQ-PRV-01 this crate can enforce now: `riffle-mcp` has no path to any
/// provider crate, and neither UI nor MCP source names one. The `riffle-app` manifest's
/// direct `riffle-gmail` dependency is reported to the orchestrator (see M1 report).
#[test]
fn prv_01_ui_and_mcp_source_never_call_a_provider_crate() {
    let ws = workspace();
    // riffle-mcp: no provider crate in its normal dependency tree.
    let manifest = |c: &str| std::fs::read_to_string(ws.join("crates").join(c).join("Cargo.toml")).unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec!["riffle-mcp".to_string()];
    while let Some(c) = stack.pop() {
        if !seen.insert(c.clone()) {
            continue;
        }
        let m = manifest(&c);
        let deps = m.split("[dependencies]").nth(1).unwrap_or("").split("\n[").next().unwrap_or("");
        for line in deps.lines() {
            if let Some(name) = line.split('=').next().map(str::trim).filter(|n| n.starts_with("riffle-")) {
                stack.push(name.to_string());
            }
        }
    }
    for p in PROVIDER_CRATES {
        assert!(!seen.contains(*p), "riffle-mcp reaches {p} via {seen:?}");
    }
    // D120: neither riffle-app nor riffle-mcp lists a provider crate as a direct dependency.
    for c in ["riffle-app", "riffle-mcp"] {
        let m = manifest(c);
        assert!(!m.is_empty(), "{c}/Cargo.toml not found");
        let deps = m.split("[dependencies]").nth(1).unwrap_or("").split("\n[").next().unwrap_or("");
        for line in deps.lines() {
            let name = line.split('=').next().map(str::trim).unwrap_or("");
            assert!(!PROVIDER_CRATES.contains(&name), "{c} depends directly on {name}");
        }
    }
    // Neither riffle-app nor riffle-mcp source names a provider crate.
    for c in ["riffle-app", "riffle-mcp"] {
        for f in rs_files(&ws.join("crates").join(c), false) {
            let t = std::fs::read_to_string(&f).unwrap();
            for p in PROVIDER_CRATES {
                let ident = p.replace('-', "_");
                assert!(!t.contains(&ident), "{} names {ident}", f.display());
            }
        }
    }
}

#[test]
fn prv_17_generic_imap_refuses_google_and_m365_hosts_and_has_no_oauth() {
    for h in ["imap.gmail.com", "IMAP.GMAIL.COM.", "imap.googlemail.com:993"] {
        let e = check_generic_imap_host(h).unwrap_err();
        assert!(matches!(e, ImapHostRefusal::UseGoogle { .. }), "{h}");
        assert!(e.to_string().contains("Google provider"));
    }
    let e = check_generic_imap_host("outlook.office365.com").unwrap_err();
    assert!(matches!(e, ImapHostRefusal::UseMicrosoft { .. }));
    assert!(e.to_string().contains("Microsoft provider"));
    // iCloud with an app-specific password is accepted.
    assert!(check_generic_imap_host("imap.mail.me.com").is_ok());
    assert!(check_generic_imap_host("mail.example.org").is_ok());
    assert!(check_generic_imap_host("notgmail.com.example.org").is_ok());
    // The launch form offers no OAuth method.
    assert_eq!(LAUNCH_IMAP_AUTH_METHODS, &[ImapAuthMethod::AppPassword, ImapAuthMethod::ServerPasswordTls]);
}

#[test]
fn prv_22_also_in_marker_matches_message_id_per_account() {
    let (a, b, c) = (AccountId::new("gmail"), AccountId::new("workspace"), AccountId::new("other"));
    let mut idx = AlsoInIndex::new();
    idx.insert(&a, "<abc@Example.ORG>");
    idx.insert(&b, " abc@example.org ");
    idx.insert(&c, "<different@example.org>");
    assert_eq!(idx.also_in(&a, "<abc@example.org>"), vec![b.clone()]);
    assert_eq!(idx.also_in(&b, "<abc@example.org>"), vec![a.clone()]);
    assert!(idx.also_in(&c, "<different@example.org>").is_empty());
    assert_eq!(normalise_message_id("<Local@EXAMPLE.org>"), "Local@example.org", "local part stays case-sensitive");
    idx.remove(&b, "<abc@example.org>");
    assert!(idx.also_in(&a, "<abc@example.org>").is_empty());
}

#[test]
fn prv_29_picker_shows_four_tiles_with_only_google_enabled_in_mvp() {
    let tiles = add_account_tiles(BuildProviders::MVP);
    let titles: Vec<_> = tiles.iter().map(|t| t.title).collect();
    assert_eq!(titles, ["Google", "Microsoft", "Fastmail (JMAP)", "Other (IMAP)"]);
    assert!(tiles[0].enabled && tiles[0].badge.is_none());
    for t in &tiles[1..] {
        assert!(!t.enabled, "{}", t.title);
        assert_eq!(t.badge, Some(COMING_LATER));
    }
}

/// The data half of REQ-PRV-38: the boundary hosts are defined once, in the trust-boundary
/// data file, and no other non-test source names them. (The G1 fixture half runs in the
/// REQ-SEC-13 parser's tests, owned by another crate.)
#[test]
fn prv_38_trust_boundary_hosts_live_only_in_the_data_file() {
    let g = trust_boundary(ProviderKind::Gmail);
    assert_eq!(g.inbound_boundary, BoundaryHost::Exact("mx.google.com".into()));
    assert!(g.is_boundary_host("MX.GOOGLE.COM", None));
    assert!(!g.is_boundary_host("mx.google.com.evil.example", None));
    let m = trust_boundary(ProviderKind::Microsoft);
    assert!(m.is_boundary_host("ab1.eurprd04.mail.protection.outlook.com", None));
    assert!(m.authserv_id.is_none());
    assert_eq!(m.arc.as_ref().unwrap().authserv_id, "mx.microsoft.com");
    let i = trust_boundary(ProviderKind::Imap);
    assert!(i.is_boundary_host("mx.example.org", Some("mx.example.org")));
    assert!(!i.is_boundary_host("mx.example.org", None));
    let data_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/trust_boundary.rs").canonicalize().unwrap();
    let needles = ["mx.google.com", "mail.protection.outlook.com", "mx.microsoft.com"];
    for f in rs_files(&workspace().join("crates"), true) {
        if f.canonicalize().unwrap() == data_file {
            continue;
        }
        let t = std::fs::read_to_string(&f).unwrap();
        for n in needles {
            assert!(!t.contains(n), "{} names {n} outside the trust-boundary data file", f.display());
        }
    }
}

/// REQ-PRV-38 / REQ-SEC-13: the parser's `TrustRule` is built from the table, and with it
/// the D4 parser rejects a forged `Authentication-Results` placed below Google's real one
/// (G1), and reports no provider verdict for an IMAP account with no configured host.
#[test]
fn prv_38_sec_13_trust_rule_built_from_trust_boundary_table() {
    use riffle_core::security::auth::*;
    use riffle_provider::trust_boundary::trust_rule;
    let g = trust_rule(ProviderKind::Gmail, None).unwrap();
    assert_eq!(g.boundary, BoundaryMatch::Exact("mx.google.com".into()));
    assert_eq!(g.position, ResultsPosition::BelowBoundary);
    assert_eq!(g.authserv_id.as_deref(), Some("mx.google.com"));
    assert_eq!(g.arc_authserv_id.as_deref(), Some("mx.google.com"));
    let m = trust_rule(ProviderKind::Microsoft, None).unwrap();
    assert_eq!(m.boundary, BoundaryMatch::Suffix(".mail.protection.outlook.com".into()));
    assert_eq!(m.position, ResultsPosition::AboveBoundary);
    assert_eq!(m.authserv_id, None);
    assert_eq!(m.arc_authserv_id.as_deref(), Some("mx.microsoft.com"));
    assert!(trust_rule(ProviderKind::Imap, None).is_none());
    let i = trust_rule(ProviderKind::Imap, Some(" MX.Example.org ")).unwrap();
    assert_eq!(i.boundary, BoundaryMatch::Exact("mx.example.org".into()));
    assert_eq!(i.position, ResultsPosition::TopmostWithAuthservId);

    // G1 through the built rule: Google's real verdict (dmarc=fail) wins over a forged pass below it.
    let raw = "Received: from mail.sender.example (mail.sender.example [198.51.100.7]) by mx.google.com with ESMTPS id z; Tue, 08 Dec 2026 09:14:03 -0800\n\
Received-SPF: fail (google.com: domain of a@example.com does not designate 198.51.100.7) client-ip=198.51.100.7;\n\
Authentication-Results: mx.google.com; dkim=fail header.i=@example.com; spf=fail smtp.mailfrom=example.com; dmarc=fail (p=REJECT) header.from=example.com\n\
Authentication-Results: mx.google.com; dkim=pass header.i=@example.com; spf=pass smtp.mailfrom=example.com; dmarc=pass header.from=example.com\n\
From: a@example.com\n\
Subject: x\n\n";
    let v = provider_verdict(&parse_headers(raw), &g);
    assert_eq!(v.results().expect("a provider verdict").dmarc, Some(AuthResult::Fail));
    assert_eq!(v.claimed.len(), 1, "the forged header is claimed by sender");
}

/// REQ-PRV-38's second clause: the parser's verdict follows the trust-boundary data, not a
/// copy of it. Pointing the Google boundary host at a test value makes fixture G1 show no
/// provider verdict, and restoring the table's value makes G1 show DMARC fail again.
#[test]
fn prv_38_g1_verdict_follows_the_boundary_host_in_the_data() {
    use riffle_core::security::auth::*;
    use riffle_provider::trust_boundary::{trust_boundary, BoundaryHost};
    let raw = "Received: from mail.sender.example (mail.sender.example [198.51.100.7]) by mx.google.com with ESMTPS id z; Tue, 08 Dec 2026 09:14:03 -0800\n\
Authentication-Results: mx.google.com; dkim=fail header.i=@example.com; spf=fail smtp.mailfrom=example.com; dmarc=fail (p=REJECT) header.from=example.com\n\
Authentication-Results: mx.google.com; dkim=pass header.i=@example.com; spf=pass smtp.mailfrom=example.com; dmarc=pass header.from=example.com\n\
From: a@example.com\n\
Subject: x\n\n";
    let headers = parse_headers(raw);
    let original = trust_boundary(ProviderKind::Gmail);

    let mut changed = original.clone();
    changed.inbound_boundary = BoundaryHost::Exact("mx.boundary-test.invalid".into());
    let v = provider_verdict(&headers, &changed.trust_rule(None).unwrap());
    assert!(v.results().is_none(), "with the boundary host changed, G1 shows no provider verdict");

    let v = provider_verdict(&headers, &original.trust_rule(None).unwrap());
    assert_eq!(v.results().expect("restored: a provider verdict").dmarc, Some(AuthResult::Fail));
}
