//! Cloud link chips (REQ-ATT-20): body links matching `cloud-links.toml`'s
//! file-share patterns, and Graph `referenceAttachment` items.

use serde::Deserialize;
use std::sync::OnceLock;
use url::Url;

pub const CLOUD_LINKS_TOML: &str = include_str!("cloud-links.toml");

#[derive(Deserialize, Debug, Clone)]
pub struct Pattern {
    pub service: String,
    pub host: String,
    pub path: String,
    #[serde(default)]
    pub query: Option<String>,
}

#[derive(Deserialize)]
struct File {
    pattern: Vec<Pattern>,
}

pub fn patterns() -> &'static [Pattern] {
    static P: OnceLock<Vec<Pattern>> = OnceLock::new();
    P.get_or_init(|| toml::from_str::<File>(CLOUD_LINKS_TOML).expect("cloud-links.toml").pattern)
}

/// One cloud chip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudLink {
    pub service: String,
    pub url: String,
    /// The file name, where the provider gives one.
    pub name: Option<String>,
}

fn host_ok(pat: &str, host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    if let Some(suffix) = pat.strip_prefix('*') {
        host.ends_with(suffix) && host.len() > suffix.len()
    } else {
        host == pat || (pat.starts_with("www.") && host == pat[4..])
    }
}

fn path_ok(pat: &str, path: &str) -> bool {
    if pat == "/" {
        return true;
    }
    if !pat.contains("{id}") {
        return path.starts_with(pat) && (!pat.ends_with('-') || path.len() > pat.len());
    }
    // Segment-wise: "{id}" is any non-empty run without '/', anything else literal.
    let mut rest = path;
    let mut p = pat;
    while !p.is_empty() {
        if let Some(after) = p.strip_prefix("{id}") {
            let end = rest.find(|c| c == '/' || (after.starts_with(':') && c == ':')).unwrap_or(rest.len());
            if end == 0 {
                return false;
            }
            rest = &rest[end..];
            p = after;
        } else {
            let lit_end = p.find("{id}").unwrap_or(p.len());
            let lit = &p[..lit_end];
            let Some(r) = rest.strip_prefix(lit) else { return false };
            rest = r;
            p = &p[lit_end..];
        }
    }
    true
}

/// The service a link's real href shares a file on, if it matches a pattern.
pub fn classify(href: &str) -> Option<&'static Pattern> {
    let u = Url::parse(href).ok()?;
    if !matches!(u.scheme(), "https" | "http") {
        return None;
    }
    let host = u.host_str()?;
    patterns().iter().find(|p| {
        host_ok(&p.host, host)
            && path_ok(&p.path, u.path())
            && p.query.as_ref().is_none_or(|q| u.query_pairs().any(|(k, v)| k == q.as_str() && !v.is_empty()))
            && !(p.path == "/" && p.query.is_none())
    })
}

/// Every cloud chip in an HTML body, from `href` attributes (never the link text).
pub fn from_html(html: &str) -> Vec<CloudLink> {
    let mut out: Vec<CloudLink> = vec![];
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("href=") {
        let start = from + i + 5;
        let q = html[start..].chars().next();
        let (s, end) = match q {
            Some('"') | Some('\'') => {
                let q = q.unwrap();
                let s = start + 1;
                (s, html[s..].find(q).map(|e| s + e).unwrap_or(html.len()))
            }
            _ => (start, html[start..].find(|c: char| c.is_whitespace() || c == '>').map(|e| start + e).unwrap_or(html.len())),
        };
        let href = html[s..end].replace("&amp;", "&");
        if let Some(p) = classify(&href) {
            if !out.iter().any(|c| c.url == href) {
                out.push(CloudLink { service: p.service.clone(), url: href, name: None });
            }
        }
        from = end.max(start);
    }
    out
}

/// A Graph `referenceAttachment` item becomes a chip with its name.
pub fn from_reference_attachment(name: &str, source_url: &str) -> CloudLink {
    let service = classify(source_url).map(|p| p.service.clone()).unwrap_or_else(|| "OneDrive".into());
    CloudLink { service, url: source_url.into(), name: Some(name.into()) }
}
