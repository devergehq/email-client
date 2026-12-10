//! Records the resolved `gpui` version from the workspace lockfile, for `riffle doctor`
//! (REQ-PLT-23). riffle-cli does not link gpui; the lockfile is what the app was built with.

fn main() {
    let lock = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../Cargo.lock");
    println!("cargo::rerun-if-changed={}", lock.display());
    let text = std::fs::read_to_string(&lock).unwrap_or_default();
    let mut version = String::from("unknown");
    let mut in_gpui = false;
    for line in text.lines() {
        if line == "[[package]]" {
            in_gpui = false;
        } else if line == "name = \"gpui\"" {
            in_gpui = true;
        } else if in_gpui {
            if let Some(v) = line.strip_prefix("version = \"").and_then(|v| v.strip_suffix('"')) {
                version = v.to_string();
                break;
            }
        }
    }
    println!("cargo::rustc-env=RIFFLE_GPUI_VERSION={version}");
}
