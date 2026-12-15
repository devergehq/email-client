//! Bundle and Keychain identifiers shared by the app, `fini-sendd` and the packaging files.
//!
//! The bundle identifier is fixed by D154 and must not change once a signed build has
//! shipped (Keychain items, caches and permissions hang off it). The Team ID is injected at build time
//! through `FINI_TEAM_ID` by the release pipeline (REQ-PLT-13); dev builds never use the
//! access group (15 D1, dev fallback).

pub const BUNDLE_ID: &str = "au.com.deverge.fini";
pub const SEND_HELPER_BUNDLE_ID: &str = "au.com.deverge.fini.sendhelper";
/// The plist under `Fini.app/Contents/Library/LaunchAgents/` (D85).
pub const SEND_AGENT_PLIST: &str = "au.com.deverge.fini.sendhelper.plist";
/// `BundleProgram` of that plist, relative to `Fini.app`.
pub const SEND_AGENT_BUNDLE_PROGRAM: &str =
    "Contents/Library/LoginItems/FiniSendHelper.app/Contents/MacOS/fini-sendd";
/// launchd `StartInterval` of the send agent, in seconds.
pub const SEND_AGENT_INTERVAL_SECS: u32 = 60;

/// The Apple Team ID this build was signed for, if the release pipeline provided one.
pub fn team_id() -> Option<&'static str> {
    option_env!("FINI_TEAM_ID").filter(|t| !t.is_empty())
}

/// The suffix of the keychain access group; the full group is `<TeamID>.<suffix>`.
pub const KEYCHAIN_GROUP_SUFFIX: &str = "au.com.deverge.fini.shared";

/// `<TeamID>.au.com.deverge.fini.shared`, the `keychain-access-groups` value that both
/// `Fini.app` and `FiniSendHelper.app` declare (REQ-PLT-27).
pub fn keychain_access_group(team_id: &str) -> String {
    format!("{team_id}.{KEYCHAIN_GROUP_SUFFIX}")
}
