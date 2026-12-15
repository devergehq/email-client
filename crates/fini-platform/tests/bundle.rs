//! The packaging files under `resources/` and `crates/fini-sendd/packaging/`, and the bundle
//! script, agree with the identifiers in `fini_platform::identity` (REQ-PLT-10, REQ-PLT-13,
//! REQ-PLT-27). Signing itself needs Developer ID and is manual (docs/milestones/manual).

use fini_platform::identity;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The value right after `<key>key</key>`: a `<string>`, or `true`/`false`.
fn value(plist: &str, key: &str) -> String {
    let rest = &plist[plist.find(&format!("<key>{key}</key>")).unwrap_or_else(|| panic!("no key {key}"))..];
    let rest = &rest[rest.find("</key>").unwrap() + 6..];
    let rest = rest.trim_start();
    if let Some(s) = rest.strip_prefix("<string>") {
        return s[..s.find("</string>").unwrap()].to_string();
    }
    if rest.starts_with("<true/>") {
        return "true".into();
    }
    if rest.starts_with("<false/>") {
        return "false".into();
    }
    if let Some(a) = rest.strip_prefix("<array>") {
        return a[..a.find("</array>").unwrap()].trim().to_string();
    }
    panic!("{key}: unsupported value {}", &rest[..rest.len().min(40)]);
}

#[test]
fn plt_13_app_info_plist_names_fini_and_its_bundle_id() {
    let p = read("resources/Info.plist");
    assert_eq!(value(&p, "CFBundleIdentifier"), identity::BUNDLE_ID);
    assert_eq!(value(&p, "CFBundleExecutable"), "Fini");
    assert_eq!(value(&p, "CFBundleName"), "Fini");
    assert_eq!(value(&p, "CFBundleIconFile"), "Fini");
    assert!(root().join("resources/Fini.icns").is_file());
}

#[test]
fn plt_10_app_info_plist_declares_mailto() {
    let p = read("resources/Info.plist");
    assert!(value(&p, "CFBundleURLTypes").contains("<string>mailto</string>"));
}

#[test]
fn att_quarantine_flag_is_enabled_in_info_plist() {
    assert_eq!(value(&read("resources/Info.plist"), "LSFileQuarantineEnabled"), "true");
}

#[test]
fn plt_27_app_and_helper_entitlements_declare_the_same_keychain_group() {
    let group = format!("<string>$(TeamIdentifierPrefix){}</string>", identity::KEYCHAIN_GROUP_SUFFIX);
    let app = read("resources/Fini.entitlements");
    let helper = read("crates/fini-sendd/packaging/FiniSendHelper.entitlements");
    assert_eq!(value(&app, "keychain-access-groups"), group);
    assert_eq!(value(&helper, "keychain-access-groups"), group);
    assert_eq!(value(&app, "com.apple.application-identifier"), format!("$(TeamIdentifierPrefix){}", identity::BUNDLE_ID));
    assert_eq!(
        value(&helper, "com.apple.application-identifier"),
        format!("$(TeamIdentifierPrefix){}", identity::SEND_HELPER_BUNDLE_ID)
    );
}

#[test]
fn plt_13_bundle_script_lays_out_the_paths_identity_expects() {
    let s = read("scripts/bundle-mac.sh");
    // The helper binary lands where the launch agent's BundleProgram points.
    let program = identity::SEND_AGENT_BUNDLE_PROGRAM.strip_prefix("Contents/").unwrap();
    let (helper_app, bin) = program.split_once("/Contents/MacOS/").unwrap();
    assert!(s.contains(&format!("HELPER=\"$C/{helper_app}\"")), "helper bundle path");
    assert!(s.contains(&format!("\"$HELPER/Contents/MacOS/{bin}\"")), "helper binary path");
    assert!(s.contains(&format!("\"$PKG/{}\" \"$C/Library/LaunchAgents/\"", identity::SEND_AGENT_PLIST)));
    // MacOS/Fini and MacOS/fini are one file on a case-insensitive volume, so the CLI
    // must live elsewhere.
    assert!(s.contains("\"$C/MacOS/Fini\""));
    assert!(s.contains("\"$C/Helpers/fini\""));
    assert!(!s.contains("\"$C/MacOS/fini\""));
}
