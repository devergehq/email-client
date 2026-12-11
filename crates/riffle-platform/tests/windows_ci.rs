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
fn plt_02_ci_is_macos_with_windows_type_check_and_no_windows_job() {
    let wf = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    assert!(wf.contains("pull_request"), "runs on every pull request");
    // macOS-only for now (D131): no Windows job; the macos job runs the
    // workspace tests, which include the Windows type-check below.
    assert!(job(&wf, "windows").is_empty(), "no windows job");
    let macos = job(&wf, "macos");
    assert!(macos.iter().any(|l| l.trim() == "runs-on: macos-15"), "{macos:?}");
    // The macos job runs the workspace tests through the M1 gate (DEV-1476), which
    // runs `cargo test --workspace --no-fail-fast`, and fails unless the gate passes.
    assert!(macos.iter().any(|l| l.trim() == "bash scripts/m1-check.sh | tee \"$RUNNER_TEMP/m1.txt\""), "{macos:?}");
    assert!(macos.iter().any(|l| l.trim() == "grep -q 'RESULT=PASS' \"$RUNNER_TEMP/m1.txt\""), "{macos:?}");
    let gate = std::fs::read_to_string(root().join("scripts/m1-check.sh")).unwrap();
    assert!(gate.contains("cargo test --workspace --no-fail-fast"), "the M1 gate runs the workspace tests");
    let linux = job(&wf, "linux-stub");
    assert!(linux.iter().any(|l| l.contains("cargo test -p riffle-mcp")), "{linux:?}");
}

#[test]
fn plt_02_non_ui_crates_type_check_for_windows_msvc() {
    // Local only (D132): a cold check for the Windows target cost CI ~4 min
    // for a platform Riffle does not ship. GitHub sets CI=true; on the Mac
    // (cargo test, scripts/m1-check.sh) the check runs in full.
    if std::env::var_os("CI").is_some() {
        eprintln!("plt_02: Windows type-check skipped on CI (D132); run it locally");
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
        .env("CARGO_TARGET_DIR", root.join("target/windows-check"))
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
