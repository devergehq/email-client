//! REQ-PLT-02: every pull request builds the workspace for Windows and runs the non-UI tests
//! there. What this Mac can prove: the CI workflow has that job, and every crate except
//! riffle-app type-checks for `x86_64-pc-windows-msvc` (including riffle-platform's
//! windows.rs). The job itself runs on GitHub's windows-latest runner.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// The lines of one job in the workflow, by its key under `jobs:`.
fn job<'a>(workflow: &'a str, name: &str) -> Vec<&'a str> {
    let header = format!("  {name}:");
    let mut lines = workflow.lines().skip_while(|l| *l != header);
    let mut out = Vec::new();
    if lines.next().is_none() {
        return out;
    }
    for l in lines {
        if l.starts_with("  ") && !l.starts_with("   ") && l.trim_end().ends_with(':') {
            break;
        }
        out.push(l);
    }
    out
}

#[test]
fn plt_02_ci_has_windows_job_building_workspace_and_testing_non_ui_crates() {
    let wf = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    assert!(wf.contains("pull_request"), "runs on every pull request");
    let windows = job(&wf, "windows");
    assert!(windows.iter().any(|l| l.trim() == "runs-on: windows-latest"), "{windows:?}");
    assert!(windows.iter().any(|l| l.trim() == "run: cargo build --workspace --features riffle-store/windows-sqlcipher"), "{windows:?}");
    assert!(windows.iter().any(|l| l.trim() == "run: cargo test --workspace --exclude riffle-app --features riffle-store/windows-sqlcipher --no-fail-fast"), "{windows:?}");
    let linux = job(&wf, "linux-stub");
    assert!(linux.iter().any(|l| l.contains("cargo test -p riffle-mcp")), "{linux:?}");
}

#[test]
fn plt_02_non_ui_crates_type_check_for_windows_msvc() {
    // This test proves the cross-check from a Mac. On a Windows host the CI
    // job's own native `cargo build --workspace` already compiles every crate
    // for this target, so repeating it here would only cost minutes.
    if cfg!(windows) {
        return;
    }
    let root = root();
    let sysroot = Command::new("rustc").args(["--print", "sysroot"]).current_dir(&root).output().unwrap();
    let sysroot = PathBuf::from(String::from_utf8(sysroot.stdout).unwrap().trim());
    assert!(
        sysroot.join("lib/rustlib/x86_64-pc-windows-msvc").exists(),
        "the Windows target is not installed: run `rustup target add x86_64-pc-windows-msvc`"
    );
    let out = Command::new(env!("CARGO"))
        .args([
            "check", "--workspace", "--exclude", "riffle-app", "--all-targets",
            "--target", "x86_64-pc-windows-msvc", "--offline", "--quiet",
        ])
        // On a Windows host a short target dir keeps stylo's build script
        // under MAX_PATH; on the Mac it lives inside target/.
        .env("CARGO_TARGET_DIR", if cfg!(windows) { std::env::temp_dir().join("rwc") } else { root.join("target/windows-check") })
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
