//! REQ-PLT-27 / REQ-PLT-25, the parts a session can check: the helper bundle's packaging files
//! declare Riffle's shared keychain access group, the launch agent runs riffle-sendd from the
//! helper bundle every 60 s, and both agree with riffle-platform's identifiers. Signing, the
//! embedded provisioning profiles and the live Keychain read are manual (Developer ID).

use riffle_platform::identity;

fn read(name: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging").join(name)).unwrap()
}

/// The `<string>` (or `<integer>`) right after `<key>key</key>`.
fn value_after(plist: &str, key: &str) -> Option<String> {
    let start = plist.find(&format!("<key>{key}</key>"))?;
    let rest = &plist[start..];
    let open = rest.find("<string>").map(|i| (i, "<string>", "</string>"));
    let int = rest.find("<integer>").map(|i| (i, "<integer>", "</integer>"));
    let (i, o, c) = [open, int].into_iter().flatten().min_by_key(|x| x.0)?;
    let v = &rest[i + o.len()..];
    Some(v[..v.find(c)?].to_string())
}

#[test]
fn plt_27_helper_entitlements_declare_riffles_shared_access_group() {
    let ent = read("RiffleSendHelper.entitlements");
    let group = value_after(&ent, "keychain-access-groups").unwrap();
    assert_eq!(group, format!("$(TeamIdentifierPrefix){}", identity::KEYCHAIN_GROUP_SUFFIX));
    // Resolved with a Team ID, it is exactly the group the SecretStore uses.
    assert_eq!(
        group.replace("$(TeamIdentifierPrefix)", "ABCDE12345."),
        riffle_platform::secrets::KeychainSpec::release("ABCDE12345").access_group.unwrap()
    );
    assert_eq!(
        value_after(&ent, "com.apple.application-identifier").unwrap(),
        format!("$(TeamIdentifierPrefix){}", identity::SEND_HELPER_BUNDLE_ID)
    );
    let info = read("Info.plist");
    assert_eq!(value_after(&info, "CFBundleIdentifier").unwrap(), identity::SEND_HELPER_BUNDLE_ID);
    assert_eq!(value_after(&info, "CFBundleExecutable").unwrap(), "riffle-sendd");
}

#[test]
fn plt_25_launch_agent_runs_helper_every_60s() {
    let agent = read(identity::SEND_AGENT_PLIST);
    assert_eq!(value_after(&agent, "BundleProgram").unwrap(), identity::SEND_AGENT_BUNDLE_PROGRAM);
    assert_eq!(value_after(&agent, "StartInterval").unwrap(), identity::SEND_AGENT_INTERVAL_SECS.to_string());
    assert_eq!(value_after(&agent, "Label").unwrap(), identity::SEND_AGENT_PLIST.trim_end_matches(".plist"));
    // Every plist is well-formed (plutil ships with macOS).
    #[cfg(target_os = "macos")]
    for f in ["Info.plist", "RiffleSendHelper.entitlements", identity::SEND_AGENT_PLIST] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging").join(f);
        let ok = std::process::Command::new("plutil").arg("-lint").arg(&path).output().unwrap();
        assert!(ok.status.success(), "{f}: {}", String::from_utf8_lossy(&ok.stdout));
    }
}
