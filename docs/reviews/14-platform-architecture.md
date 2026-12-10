Reviewer-session: 08ef1e97-ce98-41cf-83c8-d1ec3fd2f597
Reviewed: 5dca3e18d013d1bfe36348f1f9f3617075f816d2
## Findings
- Status: open — GPUI crate names are wrong or unverified ("What GPUI is today"). The standalone `zed-industries/gpui` repo and the Apache-2.0 licence are confirmed (zed.dev/blog/gpui-own-repository; `gpui` and `gpui_platform` 0.3.0 published 2026-12-09). But the per-platform crates are reported as `gpui_macos`, `gpui_windows` and `gpui_linux` behind `gpui_platform`, not `gpui_platform_macos` and so on. The D3D11 renderer has appeared as both `gpui_d3d11` (zed#67885) and `gpui_renderer_d3d11` (gpui#282). Fix in **14**:
  - Read the names from the 0.3.0 `crates/` directory and correct them.
  - Pin `gpui = "0.3"` and `gpui_platform = "0.3"` in the crate-layout section.
  - Cite the tag the table was checked against.

  REQ-PLT-01's rule "only `riffle-app` depends on `gpui`" must also name `gpui_platform`.
- Status: open — The capability table relies on GPUI APIs that could not be confirmed, and marks them "Nothing" to add (Notifications, Quick Look and Dock-menu rows; REQ-PLT-07). No GPUI `SystemNotification`/`system_notifications` API backed by `UNUserNotificationCenter` was found in GPUI or Zed sources; Zed uses in-app notifications. The same is true of `quick_look` and a Windows `set_dock_menu` Jump List. REQ-PLT-07 then depends on an API that may not exist. `UNUserNotificationCenter` also works only from a signed, bundled app, which affects dev builds. Fix in **14**:
  - For each "GPUI" cell, cite the 0.3.0 source path.
  - Move any API that is not there into `riffle-platform`: notifications via `objc2` `UNUserNotificationCenter` with action categories, and toasts via `windows` `ToastNotificationManager` with an AUMID. REQ-PLT-03 already lists "notification permission" in `PlatformServices`, so make notification posting go through it too.
  - Add a Limitations row stating that notifications require the bundled, signed app.
- Status: open — The store contradicts 15 and D9 (crate layout `riffle-store`, decision "Local store", REQ-PLT-15; against REQ-SEC-05, REQ-SEC-06, decisions D9).
  - 14 specifies plain SQLite ("rusqlite, bundled"). REQ-SEC-05 requires a SQLCipher database keyed from the Keychain.
  - 14 stores bodies as zstd blobs in `~/Library/Caches`. REQ-SEC-06 requires cached content to be AES-256-GCM encrypted.
  - 14 puts "FTS5 tables" in `riffle-store`, but D9 chose tantivy and rejected FTS5.

  Fix in **14**:
  - Use `rusqlite` with the `bundled-sqlcipher` feature.
  - Encrypt blobs after compression under the cache root key.
  - Replace FTS5 with a tantivy index crate (for example `riffle-search`), with the tantivy index files encrypted or explicitly excepted in 15.
  - Extend the REQ-PLT-15 Acceptance: the DB file does not open with stock `sqlite3`, and a blob file's bytes do not decompress with `zstd -d`.
  - State that the REQ-PLT-19 to REQ-PLT-22 budgets are measured with SQLCipher on.
- Status: open — The credentials design is incoherent and named differently from 15 (decision "Credential store", REQ-PLT-06; against 15 D1).
  - REQ-PLT-06 says an oversize Windows secret is "a DPAPI-encrypted blob … and its key is kept in Credential Manager". DPAPI (`CryptProtectData`) has no app-held key, so either the blob is DPAPI-protected and no key is stored, or it is AES-GCM with its key in Credential Manager.
  - 14 names the abstraction `PlatformServices::secrets` in `riffle-platform`. 15 names it `SecretStore` in `riffle-core`, which 14 says does no IO.
  - REQ-PLT-06 lists only refresh tokens and agent cloud keys. 15 D1 also stores app passwords, the BYO Google client secret, the cache key and MCP client tokens.

  Fix:
  - **14** picks one Windows scheme and states it.
  - **14** lists every secret kind from 15 D1.
  - **15** points `SecretStore` at `riffle-platform` (or 14 adopts the name, keeping the trait in core and the implementation in platform). Either way, one name in both files.
- Status: open — The send-later daemon contradicts the process model (decision "Process model", crate layout; against 05 REQ-CMP-32, 05 send-later section, decisions D22). 05 introduces `riffle-sendd`, a separate login-item agent that sends while the main app has quit. 14 rejects a separate background process (two writers to the store, or an IPC layer), and its crate layout has no such binary. REQ-PLT-11 already makes the main app a hidden login item. Fix in **05**: Gmail send-later runs in the main Riffle process kept alive by REQ-PLT-11/REQ-PLT-12, not in `riffle-sendd`. If Patrick keeps a separate daemon (D22), **14** instead adds the binary, its store-access model and a process-model exception.
- Status: open — The never-send crate graph has a hole (crate layout lines for `riffle-gmail` and `riffle-send`; CI dependency rules). `riffle-gmail` is described as containing "send", and `riffle-mcp` reaches `riffle-gmail` through sync. The rule "`riffle-mcp` does not depend on `riffle-send`" therefore does not keep the provider send call out of `riffle-mcp`'s graph. Fix in **14**:
  - Remove "send" from `riffle-gmail`'s description, and put the Gmail and future Graph/IMAP-SMTP send implementations in `riffle-send` behind a `SendProvider` trait.
  - Add the rule "`riffle-core` does not depend on `riffle-send`".
  - Add a CI check that no crate reachable from `riffle-mcp` or `riffle-agent` implements `SendProvider`.
- Status: open — REQ-PLT-01's portability check cannot pass as written, and the 08 named pipe breaks it.
  - Run on the macOS CI host, `cargo tree -i windows` never lists the `windows` crate unless `--target x86_64-pc-windows-msvc` is given.
  - With that flag, the output also shows `gpui` and third-party crates on the inverse path, so "fails if any crate outside the allowed set appears" fails on every build.
  - 08's Windows transport (a named pipe with a DACL and a client-token SID check) needs Windows security APIs inside `riffle-mcp`, which this rule forbids.

  Fix in **14**:
  - Specify the Acceptance as `cargo tree --target x86_64-pc-windows-msvc -e normal -i windows` (and `--target aarch64-apple-darwin -i objc2`), checking only the **workspace** crates that depend on it directly.
  - Add "named-pipe server and peer-credential checks" (and macOS `getpeereid`) to `PlatformServices`, so `riffle-mcp` stays platform-free.
- Status: open — The performance Acceptance lines are not runnable where they are said to run (preamble to "Performance budgets", REQ-PLT-19, REQ-PLT-20).
  - REQ-PLT-19 asks for 20 cold launches "after a reboot cache flush" in CI.
  - REQ-PLT-20 asks for ProMotion frame timing, but CI runners are headless and have no 120 Hz panel.

  Fix in **14**:
  - Define cold start as `sudo purge` plus a process kill between runs.
  - Split the budgets into CI-gated ones (REQ-PLT-19, REQ-PLT-21, REQ-PLT-22, on a named runner) and a per-milestone manual run on named hardware (REQ-PLT-20 on a 14" MacBook Pro with ProMotion), saying which is a required check.
## Verdict
Verdict: CHANGES
