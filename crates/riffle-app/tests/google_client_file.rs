//! REQ-PRV-03 (D128): a Google client JSON read at launch makes Add Account ›
//! Google go straight to sign-in; a stored client overrides it; with neither,
//! the client step cannot pass with the ID empty; no client ID is embedded.
//!
//! Its own test binary: the file client is process-wide (set once at launch).

use riffle_app::accounts::{AddAccount, Step};
use riffle_app::settings::Settings;
use riffle_core::secret::MemorySecretStore;
use riffle_provider::ProviderKind;
use riffle_sync::test_support::{MOCK_CLIENT_ID, MOCK_CLIENT_SECRET};

#[test]
fn prv_03_client_file_skips_the_client_step_and_nothing_is_embedded() {
    let settings = Settings::default();

    // No file, nothing stored: the client step, which cannot pass with the ID empty.
    let empty = MemorySecretStore::new();
    let mut flow = AddAccount::new();
    assert_eq!(flow.choose(ProviderKind::Gmail, &empty, &settings), None);
    assert!(matches!(flow.step, Step::Client { .. }), "client step expected, got {:?}", flow.step);
    if let Step::Client { client_secret, .. } = &mut flow.step {
        *client_secret = "s".into();
    }
    assert!(flow.submit_client(&empty, &settings).is_err(), "an empty client ID cannot pass");

    // The parser takes Google's downloaded JSON, desktop or web, and rejects junk.
    let json = format!(r#"{{"installed":{{"client_id":"{MOCK_CLIENT_ID}","project_id":"p","client_secret":"{MOCK_CLIENT_SECRET}","redirect_uris":["http://localhost"]}}}}"#);
    assert_eq!(riffle_sync::parse_google_client_json(json.as_bytes()), Some((MOCK_CLIENT_ID.into(), MOCK_CLIENT_SECRET.into())));
    assert!(riffle_sync::parse_google_client_json(br#"{"web":{"client_id":"","client_secret":"x"}}"#).is_none());
    assert!(riffle_sync::parse_google_client_json(b"not json").is_none());

    // A client file at launch: the first parseable candidate wins.
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.json");
    let file = dir.path().join("google-client.json");
    std::fs::write(&file, &json).unwrap();
    assert_eq!(riffle_sync::use_google_client_file(&[missing, file.clone()]), Some(file));

    // Add Account › Google now goes straight to sign-in, with nothing written to the store.
    let store = MemorySecretStore::new();
    let mut flow = AddAccount::new();
    assert!(flow.choose(ProviderKind::Gmail, &store, &settings).is_some(), "straight to sign-in");
    assert!(matches!(flow.step, Step::Waiting { .. }));
    assert_eq!(riffle_sync::google_shared_client(&store), Some((MOCK_CLIENT_ID.into(), MOCK_CLIENT_SECRET.into())));

    // A client the user stored overrides the file.
    riffle_sync::set_google_shared_client(&store, "override-id", "override-secret").unwrap();
    assert_eq!(riffle_sync::google_shared_client(&store), Some(("override-id".into(), "override-secret".into())));

    // No Google client ID value is embedded in this binary, which links the app.
    let needle: String = "moc.tnetnocresuelgoog.sppa.".chars().rev().collect();
    let exe = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    assert!(!exe.windows(needle.len()).any(|w| w == needle.as_bytes()), "client id embedded in binary");
}
