//! Tier 3a launch policy (02 D8, REQ-PRV-17): app passwords only, and hosts whose mail
//! goes through a native provider are refused.

/// How a generic IMAP account authenticates. A launch build offers only these: there is
/// deliberately no OAuth variant (REQ-PRV-33 is a later milestone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImapAuthMethod {
    /// An app-specific password from the provider.
    AppPassword,
    /// A server password over TLS, for a self-hosted server.
    ServerPasswordTls,
}

/// The auth options the Add IMAP Account form shows in a launch build.
pub const LAUNCH_IMAP_AUTH_METHODS: &[ImapAuthMethod] =
    &[ImapAuthMethod::AppPassword, ImapAuthMethod::ServerPasswordTls];

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ImapHostRefusal {
    #[error("{host} is a Google mail host. Add it with the Google provider instead: Riffle reaches Gmail through the Gmail API, never IMAP.")]
    UseGoogle { host: String },
    #[error("{host} is a Microsoft 365 mail host. Add it with the Microsoft provider instead.")]
    UseMicrosoft { host: String },
}

const GOOGLE_SUFFIXES: &[&str] = &["gmail.com", "googlemail.com", "google.com"];
const MICROSOFT_SUFFIXES: &[&str] =
    &["office365.com", "outlook.com", "hotmail.com", "live.com", "outlook.office.com"];

fn host_matches(host: &str, suffix: &str) -> bool {
    host == suffix || host.ends_with(&format!(".{suffix}"))
}

/// Checks a host typed into the Add IMAP Account form.
pub fn check_generic_imap_host(host: &str) -> Result<(), ImapHostRefusal> {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let h = h.split(':').next().unwrap_or("").to_string();
    if GOOGLE_SUFFIXES.iter().any(|s| host_matches(&h, s)) {
        return Err(ImapHostRefusal::UseGoogle { host: h });
    }
    if MICROSOFT_SUFFIXES.iter().any(|s| host_matches(&h, s)) {
        return Err(ImapHostRefusal::UseMicrosoft { host: h });
    }
    Ok(())
}
