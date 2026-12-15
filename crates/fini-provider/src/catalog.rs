//! The Add Account picker's tiles (REQ-PRV-29). Providers not in the current build are
//! shown as unavailable, never hidden.

use crate::model::ProviderKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderTile {
    pub kind: ProviderKind,
    pub title: &'static str,
    pub enabled: bool,
    /// Shown on disabled tiles.
    pub badge: Option<&'static str>,
}

pub const COMING_LATER: &str = "coming later";

/// Which provider tiers a build contains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildProviders {
    pub gmail: bool,
    pub graph: bool,
    pub jmap: bool,
    pub imap: bool,
}

impl BuildProviders {
    /// The MVP (M1) build: Google only (02 tier table).
    pub const MVP: BuildProviders = BuildProviders { gmail: true, graph: false, jmap: false, imap: false };
}

/// The four tiles, in the order the picker shows them.
pub fn add_account_tiles(build: BuildProviders) -> Vec<ProviderTile> {
    let tile = |kind, title, enabled: bool| ProviderTile {
        kind,
        title,
        enabled,
        badge: (!enabled).then_some(COMING_LATER),
    };
    vec![
        tile(ProviderKind::Gmail, "Google", build.gmail),
        tile(ProviderKind::Microsoft, "Microsoft", build.graph),
        tile(ProviderKind::Jmap, "Fastmail (JMAP)", build.jmap),
        tile(ProviderKind::Imap, "Other (IMAP)", build.imap),
    ]
}
