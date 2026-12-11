# REQ-USR-17: manual evidence

## Why no test
`cargo check --workspace --target x86_64-pc-windows-msvc` includes riffle-app. Through gpui_platform, that turns on gpui's `windows-manifest` feature, and its build script compiles a Windows resource file with `rc.exe` or `llvm-rc`. Neither exists on the macOS build machine, so riffle-app's half of the check needs a Windows host. Riffle is macOS-only for now (D131) and CI has no Windows job, so that half is not run until Windows is taken up. Every non-UI crate is type-checked for Windows on macOS by `cargo test -p riffle-platform --test windows_ci` (REQ-PLT-02), in every pull request's macos job.

## Steps
1. In a pull request's checks, the `macos` job is green; its test step includes the Windows type-check of the non-UI crates.
2. Locally, `cargo tree --workspace --target x86_64-pc-windows-msvc -e normal --prefix none | grep -E '^(objc|objc2|cocoa|core-foundation|security-framework) '` prints nothing.
3. If Windows is taken up, run `cargo build --workspace` on a Windows host for riffle-app's half.

### Tests covering the testable part
- `cargo test -p riffle-app usr_17_macos_crates_declared_only_by_riffle_platform_behind_traits`: among first-party crates, only riffle-platform declares macOS-only crates. The macos, windows and stub implementations each implement PlatformServices.
- `cargo test -p riffle-platform --test windows_ci`: every non-UI crate type-checks for Windows.
