//! Update policy for the Sparkle 2 driver (REQ-PLT-14, D38). Sparkle itself is embedded and
//! driven by the app bundle; this module holds the rules the driver consults: the feed, the
//! allowed hosts, the check interval, and the gate that blocks installing over unsaved work.

use std::time::Duration;

/// `SUFeedURL` (D38).
pub const FEED_URL: &str = "https://github.com/devergehq/riffle/releases/latest/download/appcast.xml";

/// The only hosts the updater may contact.
pub const ALLOWED_UPDATE_HOSTS: [&str; 3] =
    ["github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com"];

/// `SUScheduledCheckInterval`.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Whether Sparkle may load `url` (its `updater:shouldAllowURL…` style delegate check):
/// HTTPS to an allowed host only.
pub fn url_allowed(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    ALLOWED_UPDATE_HOSTS.contains(&host.as_str())
}

/// State the gate needs from the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InstallBlockers {
    pub compose_has_unsaved_changes: bool,
    pub outbox_len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallDecision {
    Install,
    /// Defer; Sparkle keeps the downloaded update and retries on the next check or quit.
    Defer(&'static str),
}

pub fn may_install(b: InstallBlockers) -> InstallDecision {
    if b.compose_has_unsaved_changes {
        InstallDecision::Defer("compose has unsaved changes")
    } else if b.outbox_len > 0 {
        InstallDecision::Defer("the outbox is not empty")
    } else {
        InstallDecision::Install
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plt_14_never_installs_with_unsaved_compose_or_pending_outbox() {
        assert_eq!(may_install(InstallBlockers::default()), InstallDecision::Install);
        assert!(matches!(
            may_install(InstallBlockers { compose_has_unsaved_changes: true, outbox_len: 0 }),
            InstallDecision::Defer(_)
        ));
        assert!(matches!(
            may_install(InstallBlockers { compose_has_unsaved_changes: false, outbox_len: 1 }),
            InstallDecision::Defer(_)
        ));
    }

    #[test]
    fn plt_14_updater_contacts_only_allowed_https_hosts() {
        assert!(url_allowed(FEED_URL));
        assert!(url_allowed("https://objects.githubusercontent.com/x/Riffle.zip"));
        assert!(url_allowed("https://release-assets.githubusercontent.com:443/a"));
        assert!(!url_allowed("http://github.com/devergehq/riffle"));
        assert!(!url_allowed("https://evil.example/appcast.xml"));
        assert!(!url_allowed("https://github.com.evil.example/x"));
        assert!(!url_allowed("https://github.com@evil.example/x"));
    }
}
