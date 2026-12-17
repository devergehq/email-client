//! Remote content: the allow list, the tracker rule and the banner (REQ-RDR-10 to REQ-RDR-12, REQ-SEC-08 to 10, D67).

use crate::resources::{RemoteResource, ResourceKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const TRACKERS: &str = include_str!("../data/tracker-hosts.txt");

/// The bundled tracker list.
#[derive(Debug, Clone)]
pub struct TrackerList {
    hosts: Vec<String>,
}

impl TrackerList {
    pub fn bundled() -> Self {
        Self {
            hosts: TRACKERS
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(str::to_ascii_lowercase)
                .collect(),
        }
    }

    pub fn contains(&self, host: &str) -> bool {
        let h = host.trim_end_matches('.').to_ascii_lowercase();
        self.hosts.iter().any(|t| h == *t || h.ends_with(&format!(".{t}")))
    }
}

/// The global remote-content setting (REQ-SET-26, D167).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RemoteMode {
    /// Blocked, with the banner and its three choices (04).
    #[default]
    Ask,
    /// Every remote image that is not a tracker loads, from every sender; no banner.
    Always,
    /// Blocked, with no Load choice; allow-list rows and "load once" are ignored.
    Never,
}

impl RemoteMode {
    /// A stored value, including 0.1.14's `block` (Ask) and `load` (Always).
    pub fn parse(s: &str) -> Self {
        match s {
            "always" | "load" => Self::Always,
            "never" => Self::Never,
            _ => Self::Ask,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

/// Persistent choices: the global mode, and senders and domains whose remote
/// content loads under Ask (stored by fini-store).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemotePolicy {
    #[serde(default)]
    pub mode: RemoteMode,
    pub senders: BTreeSet<String>,
    pub domains: BTreeSet<String>,
}

impl RemotePolicy {
    pub fn allows(&self, sender: &str) -> bool {
        let s = sender.to_ascii_lowercase();
        let d = s.rsplit('@').next().unwrap_or("");
        self.senders.contains(&s) || self.domains.contains(d)
    }
}

/// The three banner choices (REQ-RDR-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemoteChoice {
    LoadOnce,
    AlwaysFromSender,
    AlwaysFromDomain,
}

impl RemoteChoice {
    pub fn label(self) -> &'static str {
        match self {
            Self::LoadOnce => "Load once",
            Self::AlwaysFromSender => "Always from this sender",
            Self::AlwaysFromDomain => "Always from this domain",
        }
    }
}

/// Why an image is a tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackerReason {
    /// Declared width or height ≤ 2 px.
    Tiny,
    /// Hidden by inline CSS on itself or an ancestor.
    Hidden,
    /// Host on the bundled tracker list.
    ListedHost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    Fetch,
    Blocked,
    Tracker(TrackerReason),
}

/// The tracker rule (D67), applied whether or not the sender is allowed.
pub fn tracker_reason(r: &RemoteResource, trackers: &TrackerList) -> Option<TrackerReason> {
    if r.kind == ResourceKind::Image {
        let tiny = |v: Option<f32>| v.is_some_and(|x| x <= 2.0);
        if tiny(r.declared_width) || tiny(r.declared_height) {
            return Some(TrackerReason::Tiny);
        }
    }
    if r.hidden && matches!(r.kind, ResourceKind::Image | ResourceKind::CssUrl) {
        return Some(TrackerReason::Hidden);
    }
    if r.host().is_some_and(|h| trackers.contains(&h)) {
        return Some(TrackerReason::ListedHost);
    }
    None
}

/// Decide every resource of an opened message.
pub fn decide(resources: &[RemoteResource], allowed: bool, trackers: &TrackerList) -> Vec<Decision> {
    resources
        .iter()
        .map(|r| {
            if let Some(t) = tracker_reason(r, trackers) {
                return Decision::Tracker(t);
            }
            if allowed && r.kind.loadable() {
                Decision::Fetch
            } else {
                Decision::Blocked
            }
        })
        .collect()
}

/// The IP disclosure line (SEC D3), word for word.
pub const IP_NOTE: &str = "Loading remote content tells the sender's servers your IP address and when you read this.";

/// What the banner above the body says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Banner {
    /// Resources blocked because the sender is not allowed (trackers excluded).
    pub blocked: usize,
    pub trackers_blocked: usize,
    pub text: String,
    /// Present while content is blocked.
    pub ip_note: Option<&'static str>,
    pub choices: Vec<RemoteChoice>,
}

/// Build the banner under Ask, or `None` when nothing was blocked.
pub fn banner(decisions: &[Decision]) -> Option<Banner> {
    banner_in(decisions, RemoteMode::Ask)
}

/// Build the banner for `mode` (REQ-SET-26, D167), or `None` when nothing
/// was blocked. Always: only a quiet tracker line, no choices. Never: what
/// was blocked, with no choice and no IP line, since nothing can load.
pub fn banner_in(decisions: &[Decision], mode: RemoteMode) -> Option<Banner> {
    let blocked = decisions.iter().filter(|d| **d == Decision::Blocked).count();
    let trackers = decisions.iter().filter(|d| matches!(d, Decision::Tracker(_))).count();
    if blocked == 0 && trackers == 0 {
        return None;
    }
    let tracker_text = match trackers {
        0 => String::new(),
        1 => "1 tracker blocked".to_string(),
        n => format!("{n} trackers blocked"),
    };
    // Under Always only kinds Fini never loads (fonts, frames, media) can be
    // blocked; they are not remote content the setting can let in.
    let blocked = if mode == RemoteMode::Always { 0 } else { blocked };
    if blocked == 0 && trackers == 0 {
        return None;
    }
    if blocked == 0 {
        return Some(Banner {
            blocked,
            trackers_blocked: trackers,
            text: tracker_text,
            ip_note: None,
            choices: vec![],
        });
    }
    let total = blocked + trackers;
    let mut text = format!(
        "{total} remote resource{} blocked",
        if total == 1 { "" } else { "s" }
    );
    if trackers > 0 {
        text.push_str(&format!(" ({tracker_text})"));
    }
    text.push('.');
    Some(Banner {
        blocked,
        trackers_blocked: trackers,
        text,
        ip_note: (mode == RemoteMode::Ask).then_some(IP_NOTE),
        choices: if mode == RemoteMode::Ask {
            vec![RemoteChoice::LoadOnce, RemoteChoice::AlwaysFromSender, RemoteChoice::AlwaysFromDomain]
        } else {
            vec![]
        },
    })
}
