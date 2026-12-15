//! The real macOS platform draws text only when gpui_platform's `font-kit`
//! feature is on; without it GPUI falls back to a no-op text system and every
//! window is blank of text. Headless tests cannot see that, so guard the build:
//! the resolved dependency graph must contain font-kit.

#[test]
fn macos_text_system_is_compiled_in() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("features = [\"font-kit\"]"), "gpui_platform must enable font-kit");
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert!(lock.contains("name = \"zed-font-kit\""), "font-kit is not in the resolved graph");
}
