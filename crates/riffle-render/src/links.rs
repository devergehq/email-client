//! The link handler (REQ-RDR-17, REQ-RDR-18). The renderer never navigates; every
//! click comes here as an href and the link's visible text.

use crate::sanitize::EXPAND_QUOTES_HREF;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkAction {
    /// Hand the URL to the default browser.
    Open(String),
    /// Open a Riffle compose window.
    Compose(String),
    /// The visible text names another domain: show the real target and ask first.
    Confirm { real_host: String, shown: String, url: String },
    /// Riffle's own quote control.
    ExpandQuotes,
    /// Nothing to do (blocked scheme, empty href).
    Ignore,
}

fn registrable(host: &str) -> String {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    psl::domain_str(&h).map(str::to_string).unwrap_or(h)
}

/// If the visible text looks like a URL or a domain, its host.
pub fn text_host(text: &str) -> Option<String> {
    let t = text.trim().trim_end_matches(['/', '.', ',', ')']);
    if t.is_empty() || t.contains(char::is_whitespace) {
        return None;
    }
    let candidate = if t.contains("://") { t.to_string() } else { format!("https://{t}") };
    let u = url::Url::parse(&candidate).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    // Needs a dot and a known public suffix to count as a domain.
    if !host.contains('.') {
        return None;
    }
    let suffix = psl::suffix_str(&host)?;
    (suffix != host && psl::suffix(host.as_bytes()).is_some_and(|s| s.is_known())).then_some(host)
}

/// Decide what a click does.
pub fn classify(href: &str, visible_text: &str) -> LinkAction {
    let h = href.trim();
    if h == EXPAND_QUOTES_HREF {
        return LinkAction::ExpandQuotes;
    }
    let lower = h.to_ascii_lowercase();
    if lower.starts_with("mailto:") {
        return LinkAction::Compose(h.to_string());
    }
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return LinkAction::Ignore;
    }
    let Ok(u) = url::Url::parse(h) else { return LinkAction::Ignore };
    let Some(real) = u.host_str().map(str::to_ascii_lowercase) else { return LinkAction::Ignore };
    if let Some(shown) = text_host(visible_text) {
        if registrable(&shown) != registrable(&real) {
            return LinkAction::Confirm { real_host: real, shown, url: h.to_string() };
        }
    }
    LinkAction::Open(h.to_string())
}
