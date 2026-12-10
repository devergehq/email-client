//! Phishing warnings in the reader (15 REQ-SEC-15, REQ-SEC-16, REQ-SEC-17).
//!
//! Pure decisions: the reader (riffle-app) draws the banner and warnings
//! these return, and routes one-key Reply through [`reply_gate`].

use super::auth::{is_auth_failure, ProviderVerdict};
use crate::mail::Address;

// ------------------------------------------------------------ REQ-SEC-15

/// The red authentication banner above the body.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AuthBanner {
    pub claimed_domain: String,
    pub text: String,
}

/// REQ-SEC-15: a banner when the trusted verdict has DMARC fail, or SPF
/// and DKIM both failing. Claimed-by-sender headers never count.
pub fn auth_banner(verdict: &ProviderVerdict, from: &Address) -> Option<AuthBanner> {
    if !is_auth_failure(verdict) {
        return None;
    }
    let domain = from.domain().to_ascii_lowercase();
    Some(AuthBanner {
        text: format!("This message claims to be from {domain}, but {domain} did not authenticate it. It may be forged."),
        claimed_domain: domain,
    })
}

/// What one-key Reply does.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReplyGate {
    /// Open the reply as usual.
    Reply,
    /// Show this confirmation first (REQ-SEC-15: one-key reply is off).
    Confirm(String),
}

pub fn reply_gate(banner: Option<&AuthBanner>) -> ReplyGate {
    match banner {
        None => ReplyGate::Reply,
        Some(b) => ReplyGate::Confirm(format!("{} failed authentication. Reply anyway?", b.claimed_domain)),
    }
}

// ------------------------------------------------------------ REQ-SEC-16

/// A sender warning shown in the reader.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SenderWarning {
    /// The display name matches a contact or connected account whose
    /// address differs.
    DisplayNameSpoof { name: String, known: String },
    /// The From domain looks like a known domain.
    Lookalike { domain: String, known: String },
    /// Reply-To goes to another organisational domain.
    ReplyToElsewhere { reply_to: String },
}

impl SenderWarning {
    pub fn text(&self) -> String {
        match self {
            SenderWarning::DisplayNameSpoof { name, known } => {
                format!("“{name}” usually writes from {known}, not this address")
            }
            SenderWarning::Lookalike { domain, known } => format!("{domain} looks like {known} but is a different domain"),
            SenderWarning::ReplyToElsewhere { reply_to } => format!("Replies go to {reply_to}, a different organisation"),
        }
    }
}

/// Second-level suffixes under which the registrable domain has three
/// labels. A small built-in list; the full Public Suffix List is a later
/// improvement.
const MULTI_LABEL_SUFFIXES: &[&str] =
    &["com.au", "net.au", "org.au", "edu.au", "gov.au", "co.uk", "org.uk", "ac.uk", "co.nz", "co.jp", "com.br", "co.za", "com.sg"];

/// The organisational (registrable) domain, approximately.
pub fn org_domain(domain: &str) -> String {
    let d = domain.trim_end_matches('.').to_ascii_lowercase();
    let labels: Vec<&str> = d.split('.').collect();
    let n = labels.len();
    if n <= 2 {
        return d;
    }
    let last2 = labels[n - 2..].join(".");
    let keep = if MULTI_LABEL_SUFFIXES.contains(&last2.as_str()) { 3 } else { 2 };
    labels[n.saturating_sub(keep)..].join(".")
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Map common Cyrillic and Greek confusables (and digit look-alikes) to
/// Latin, a small subset of Unicode TR39's skeleton.
pub fn skeleton(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'а' => 'a', 'е' => 'e', 'о' => 'o', 'р' => 'p', 'с' => 'c', 'у' => 'y', 'х' => 'x', 'і' => 'i', 'ј' => 'j',
            'ѕ' => 's', 'һ' => 'h', 'ԁ' => 'd', 'ԛ' => 'q', 'ԝ' => 'w', 'ɡ' => 'g',
            'α' => 'a', 'ο' => 'o', 'ρ' => 'p', 'ν' => 'v', 'τ' => 't', 'ι' => 'i', 'κ' => 'k', 'υ' => 'u',
            '0' => 'o', '1' => 'l', '|' => 'l',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Inputs for [`sender_warnings`].
pub struct KnownSenders<'a> {
    /// Saved contacts.
    pub contacts: &'a [Address],
    /// Connected accounts' own addresses.
    pub accounts: &'a [Address],
    /// Domains the user corresponds with (contacts, accounts, history).
    pub known_domains: &'a [String],
}

/// REQ-SEC-16: display-name spoofing, lookalike domains (edit distance ≤ 2
/// or a confusable IDN) and a Reply-To on another organisational domain.
pub fn sender_warnings(from: &Address, reply_to: &[Address], known: &KnownSenders<'_>) -> Vec<SenderWarning> {
    let mut out = vec![];
    let from_email = from.email.to_ascii_lowercase();
    if let Some(name) = from.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        let hit = known.contacts.iter().chain(known.accounts).find(|k| {
            k.name.as_deref().is_some_and(|kn| kn.trim().eq_ignore_ascii_case(name)) && !k.email.eq_ignore_ascii_case(&from_email)
        });
        let same_address_known = known.contacts.iter().chain(known.accounts).any(|k| k.email.eq_ignore_ascii_case(&from_email));
        if let (Some(k), false) = (hit, same_address_known) {
            out.push(SenderWarning::DisplayNameSpoof { name: name.to_owned(), known: k.email.clone() });
        }
    }
    let domain = from.domain().to_ascii_lowercase();
    let org = org_domain(&domain);
    if !known.known_domains.iter().any(|k| org_domain(k) == org) {
        let sk = skeleton(&org);
        if let Some(k) = known.known_domains.iter().map(|k| org_domain(k)).find(|k| {
            let (a, b) = (org.split('.').next().unwrap_or(""), k.split('.').next().unwrap_or(""));
            let same_tld = org.split_once('.').map(|x| x.1) == k.split_once('.').map(|x| x.1);
            skeleton(k) == sk || (same_tld && a.len() >= 4 && levenshtein(a, b) <= 2)
        }) {
            out.push(SenderWarning::Lookalike { domain: display_domain(&domain), known: k });
        }
    }
    for r in reply_to {
        let rd = org_domain(r.domain());
        if !rd.is_empty() && rd != org {
            out.push(SenderWarning::ReplyToElsewhere { reply_to: r.email.clone() });
            break;
        }
    }
    out
}

// ------------------------------------------------------------ REQ-SEC-17

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Script {
    Common,
    Latin,
    Cyrillic,
    Greek,
    Other,
}

fn script_of(c: char) -> Script {
    match c as u32 {
        0x30..=0x39 | 0x2D | 0x2E | 0x5F => Script::Common,
        0x41..=0x5A | 0x61..=0x7A | 0xC0..=0x24F | 0x1E00..=0x1EFF => Script::Latin,
        0x370..=0x3FF | 0x1F00..=0x1FFF => Script::Greek,
        0x400..=0x52F => Script::Cyrillic,
        _ => Script::Other,
    }
}

/// True when a domain label mixes scripts (e.g. Latin with Cyrillic).
pub fn is_mixed_script(domain: &str) -> bool {
    domain.split('.').any(|label| {
        let mut seen: Option<Script> = None;
        for s in label.chars().map(script_of).filter(|s| *s != Script::Common) {
            match seen {
                None => seen = Some(s),
                Some(p) if p != s => return true,
                _ => {}
            }
        }
        false
    })
}

/// How a domain is shown in From, Reply-To and link hovers: punycode when
/// it mixes scripts, as written otherwise.
pub fn display_domain(domain: &str) -> String {
    if is_mixed_script(domain) {
        idna::domain_to_ascii(domain).unwrap_or_else(|_| domain.to_owned())
    } else {
        domain.to_ascii_lowercase()
    }
}

/// An address for display, with its domain made safe.
pub fn display_address(email: &str) -> String {
    match email.rsplit_once('@') {
        Some((l, d)) => format!("{l}@{}", display_domain(d)),
        None => email.to_owned(),
    }
}

/// What the link hover and the open confirmation show.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LinkDisplay {
    /// The real destination host, display-safe.
    pub real_host: String,
    /// Set when the visible text is a URL whose host differs from `href`.
    pub mismatch_warning: Option<String>,
}

/// REQ-SEC-17: check a link's visible text against its `href`.
pub fn check_link(visible_text: &str, href: &str) -> LinkDisplay {
    let real = super::remote::http_host(href).unwrap_or_default();
    let real_host = display_domain(&real);
    let text = visible_text.trim();
    let shown = super::remote::http_host(text).or_else(|| {
        // Bare "bank.com/login" style text.
        let first = text.split(['/', ' ']).next().unwrap_or("");
        (first.contains('.') && !first.contains('@')).then(|| first.to_ascii_lowercase())
    });
    let mismatch_warning = shown.filter(|s| !s.is_empty() && !real.is_empty() && display_domain(s) != real_host).map(|s| {
        format!("This link shows {} but goes to {real_host}", display_domain(&s))
    });
    LinkDisplay { real_host, mismatch_warning }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::auth::{parse_headers, provider_verdict, TrustProvider};

    /// REQ-SEC-15: a DMARC-fail fixture shows the banner naming the claimed
    /// domain, and one-key Reply asks for confirmation instead.
    #[test]
    fn sec_15_dmarc_fail_banner_and_reply_confirmation() {
        let raw = include_str!("../../fixtures/auth/gmail-base.txt").replace("@@FORGED@@\n", "");
        let headers = parse_headers(&raw);
        let v = provider_verdict(&headers, TrustProvider::Google);
        let from = Address::new(Some("Example Bank"), "alerts@example.com");
        let banner = auth_banner(&v, &from).expect("banner");
        assert_eq!(banner.claimed_domain, "example.com");
        assert!(banner.text.contains("example.com"));
        assert!(matches!(reply_gate(Some(&banner)), ReplyGate::Confirm(_)));
        // A passing message keeps one-key reply.
        let ok = parse_headers("Received: from a by mx.google.com with ESMTPS id 1\nAuthentication-Results: mx.google.com; dkim=pass; spf=pass; dmarc=pass header.from=example.com\n\n");
        let v = provider_verdict(&ok, TrustProvider::Google);
        assert_eq!(auth_banner(&v, &from), None);
        assert_eq!(reply_gate(None), ReplyGate::Reply);
        // SPF and DKIM both failing without DMARC also warns.
        let both = parse_headers("Received: from a by mx.google.com with ESMTPS id 1\nAuthentication-Results: mx.google.com; dkim=fail; spf=fail\n\n");
        assert!(auth_banner(&provider_verdict(&both, TrustProvider::Google), &from).is_some());
    }

    /// REQ-SEC-16: the three fixtures each warn; a normal message from the
    /// contact shows nothing.
    #[test]
    fn sec_16_display_name_lookalike_and_reply_to_warnings() {
        let contacts = [Address::new(Some("Jane Smith"), "jane@acme.com.au"), Address::new(Some("PayPal"), "service@paypal.com")];
        let accounts = [Address::new(Some("Patrick D'Orival"), "patrick@deverge.com.au")];
        let domains = vec!["acme.com.au".to_string(), "paypal.com".to_string(), "deverge.com.au".to_string()];
        let k = KnownSenders { contacts: &contacts, accounts: &accounts, known_domains: &domains };

        let spoof = sender_warnings(&Address::new(Some("Jane Smith"), "jane.smith.ceo@gmail.com"), &[], &k);
        assert_eq!(spoof.len(), 1);
        assert_eq!(spoof[0].text(), "“Jane Smith” usually writes from jane@acme.com.au, not this address");

        let look = sender_warnings(&Address::new(Some("Billing"), "billing@paypa1.com"), &[], &k);
        assert_eq!(look, vec![SenderWarning::Lookalike { domain: "paypa1.com".into(), known: "paypal.com".into() }]);
        assert_eq!(look[0].text(), "paypa1.com looks like paypal.com but is a different domain");

        let rt = sender_warnings(&Address::new(Some("Jane Smith"), "jane@acme.com.au"), &[Address::new(None, "jane@acme-payments.example")], &k);
        assert_eq!(rt, vec![SenderWarning::ReplyToElsewhere { reply_to: "jane@acme-payments.example".into() }]);
        assert_eq!(rt[0].text(), "Replies go to jane@acme-payments.example, a different organisation");

        let normal = sender_warnings(&Address::new(Some("Jane Smith"), "jane@acme.com.au"), &[Address::new(None, "accounts@acme.com.au")], &k);
        assert!(normal.is_empty(), "{normal:?}");
        // A confusable IDN of a known domain.
        let idn = sender_warnings(&Address::new(None, "x@раypal.com"), &[], &k);
        assert!(matches!(&idn[0], SenderWarning::Lookalike { known, .. } if known == "paypal.com"));
    }

    /// REQ-SEC-17: mixed-script domains show as punycode; a link whose text
    /// is a URL on another host shows the real host and a warning.
    #[test]
    fn sec_17_punycode_and_link_mismatch() {
        assert_eq!(display_domain("аpple.com"), "xn--pple-43d.com");
        assert_eq!(display_address("support@аpple.com"), "support@xn--pple-43d.com");
        assert_eq!(display_domain("apple.com"), "apple.com");
        assert_eq!(display_domain("münchen.de"), "münchen.de", "single-script IDN shown as written");
        let l = check_link("https://bank.com", "https://bank.evil.example/login");
        assert_eq!(l.real_host, "bank.evil.example");
        assert_eq!(l.mismatch_warning.as_deref(), Some("This link shows bank.com but goes to bank.evil.example"));
        assert_eq!(check_link("https://bank.com/x", "https://bank.com/y").mismatch_warning, None);
        assert_eq!(check_link("Click here", "https://bank.evil.example").mismatch_warning, None);
    }
}
