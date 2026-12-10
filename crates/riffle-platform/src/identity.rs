//! Bundle and Keychain identifiers shared by the app, `riffle-sendd` and the packaging files.
//!
//! The bundle identifier is not fixed by the spec yet (the name Riffle is a placeholder, D5);
//! these values follow the D38 GitHub organisation. The Team ID is injected at build time
//! through `RIFFLE_TEAM_ID` by the release pipeline (REQ-PLT-13); dev builds never use the
//! access group (15 D1, dev fallback).

pub const BUNDLE_ID: &str = "com.devergehq.riffle";
pub const SEND_HELPER_BUNDLE_ID: &str = "com.devergehq.riffle.sendhelper";
/// The plist under `Riffle.app/Contents/Library/LaunchAgents/` (D85).
pub const SEND_AGENT_PLIST: &str = "com.devergehq.riffle.sendhelper.plist";
/// `BundleProgram` of that plist, relative to `Riffle.app`.
pub const SEND_AGENT_BUNDLE_PROGRAM: &str =
    "Contents/Library/LoginItems/RiffleSendHelper.app/Contents/MacOS/riffle-sendd";
/// launchd `StartInterval` of the send agent, in seconds.
pub const SEND_AGENT_INTERVAL_SECS: u32 = 60;

/// `kSecAttrService` of every Riffle item in the data-protection Keychain.
pub const KEYCHAIN_SERVICE: &str = "Riffle";
/// Service of dev-build items in the file-based login keychain (15 D1 dev fallback).
pub const DEV_KEYCHAIN_SERVICE: &str = "dev.riffle.Riffle";

/// The Apple Team ID this build was signed for, if the release pipeline provided one.
pub fn team_id() -> Option<&'static str> {
    option_env!("RIFFLE_TEAM_ID").filter(|t| !t.is_empty())
}

/// The suffix of the keychain access group; the full group is `<TeamID>.<suffix>`.
pub const KEYCHAIN_GROUP_SUFFIX: &str = "com.devergehq.riffle.shared";

/// `<TeamID>.com.devergehq.riffle.shared`, the `keychain-access-groups` value that both
/// `Riffle.app` and `RiffleSendHelper.app` declare (REQ-PLT-27).
pub fn keychain_access_group(team_id: &str) -> String {
    format!("{team_id}.{KEYCHAIN_GROUP_SUFFIX}")
}
