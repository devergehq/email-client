# REQ-USR-17: manual evidence

## Why no test
`cargo check --workspace --target x86_64-pc-windows-msvc` includes riffle-app. Through gpui_platform, that turns on gpui's `windows-manifest` feature, and its build script compiles a Windows resource file with `rc.exe` or `llvm-rc`. Neither exists on the macOS build machine, so the check runs only on a Windows host: CI's `windows` job (D106, D124). Every non-UI crate is type-checked for Windows on macOS by `cargo test -p riffle-platform --test windows_ci` (REQ-PLT-02).

## Steps
1. Push a branch and open a pull request (Patrick; agents never push).
2. In the pull request's checks, the `windows` job is green. It runs `cargo build --workspace` on `windows-latest`, which includes the `cargo check` of the acceptance.
3. Locally, `cargo tree --workspace --target x86_64-pc-windows-msvc -e normal --prefix none | grep -E '^(objc|objc2|cocoa|core-foundation|security-framework) '` prints nothing.

### Tests covering the testable part
- `cargo test -p riffle-app usr_17_macos_crates_declared_only_by_riffle_platform_behind_traits`: among first-party crates, only riffle-platform declares macOS-only crates. The macos, windows and stub implementations each implement PlatformServices.
- `cargo test -p riffle-platform --test windows_ci`: every non-UI crate type-checks for Windows.
