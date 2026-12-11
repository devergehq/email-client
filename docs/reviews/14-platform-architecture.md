Reviewer-session: 3c8da4da-712b-4490-b5e8-5218c8afe528
Reviewed: c5bbb537014628c30fd78aeb3e82cacb1c500a5b
Previous reviewer-session: 94302dcb-9b5f-4cdc-b27f-6f792b15a4c2 (reviewed 2aff9548); before that 01d9cdd4-26f9-45bd-b8b3-53797ff440f2 (reviewed 6deb7123); before that 08ef1e97-ce98-41cf-83c8-d1ec3fd2f597 (reviewed 5dca3e18)

Re-review of the revised 14 against GOAL-BRIEF, VISION and decisions D29–D39 and D80–D86.

GPUI claims were checked independently with `gh api repos/zed-industries/gpui` at tag `v0.3.0`, which resolves to commit `531fd5df2f7f`. crates.io shows `gpui` 0.3.0 published 2026-12-09T17:39Z and `gpui_platform` 0.3.0 published 2026-12-09T23:41Z. Confirmed at the tag:
- The crate list in `crates/` matches 14 line 27 exactly.
- `crates/gpui/Cargo.toml` declares `version = "0.3.0"` and `license = "Apache-2.0"`.
- `App::show_system_notification`, `dismiss_system_notification`, `on_system_notification_response`, `set_menus`, `set_dock_menu`, `register_url_scheme`, `on_open_urls`, `write_credentials` and `set_app_identity` are in `crates/gpui/src/app.rs`.
- `Window::preview_file` and `can_preview_files` are in `crates/gpui/src/window.rs` (lines 3777 and 3786). Quick Look uses `QLPreviewPanel` in `gpui_platform_macos/src/quick_look.rs`, and the default `fn preview_file` in `platform.rs` is a no-op.
- The macOS notification backend uses `UNUserNotificationCenter` and `UNNotificationCategory`, and logs "not running from an app bundle". The Windows backend uses `ToastNotificationManager`.
- On Windows, the dock menu rejects anything that is not `MenuItem::Action` (`destination_list.rs` line 57), `set_menus` only stores the menus, `register_url_scheme` returns "register_url_scheme unimplemented", the `CRED_MAX_CREDENTIAL_BLOB_SIZE` check is present, and `SetCurrentProcessExplicitAppUserModelID` is called.
- The keychain code uses `kSecClassInternetPassword` with no access group.
- `d3d11` is a default feature of `gpui_platform_windows`.

One inaccuracy turned up. Line 41 says authorisation is requested "on the first post or response-callback registration". At the tag, `on_response` only installs the delegate, and `request_authorization()` is called only from `show()` (`system_notifications.rs` line 206). This is folded into the new notifications finding below.

## Findings
- Status: closed — GPUI crate names. The crate list, verified above, matches the `v0.3.0` tag. REQ-PLT-01 pins `gpui = "0.3"` and `gpui_platform = "0.3"`, its rule names both crates, and the tag and commit are cited.
- Status: closed — Capability table and unconfirmed APIs. Every GPUI cell cites a source path at `v0.3.0`, and the APIs exist as verified above:
  - Posting goes through GPUI and the permission status through `riffle-platform` (D83, REQ-PLT-03, REQ-PLT-07).
  - A Limitations row covers the bundled, signed app requirement.
  - Dock-menu limits and Quick Look match the source.
- Status: closed — The store contradicted 15 and D9/D60:
  - REQ-PLT-15 uses `bundled-sqlcipher` and encrypts zstd blobs with AES-256-GCM. Its Acceptance checks that stock `sqlite3` fails, that `zstd -d` fails, and that `strings` finds nothing.
  - REQ-PLT-26 and the Search index decision use FTS5 inside SQLCipher with no `tantivy` (D60/D39).
  - The performance preamble says budgets are measured with encryption on.
- Status: closed — Credentials. REQ-PLT-06:
  - picks one Windows scheme, numbered split entries with no DPAPI blob (REQ-SEC-03);
  - lists every secret kind in 15 D1;
  - names 15's `SecretStore`, declared in `riffle-core` and implemented in `riffle-platform` (D84).

  15 D1's wording is listed as a cross-file change.
- Status: closed — Send-later daemon versus the process model. D33 kept the daemon, so 14 now:
  - adds the `riffle-sendd` binary;
  - states the process-model exception;
  - specifies the `writer.lock` store-access model, the `SMAppService.agent` launch and the helper-app packaging (D85, REQ-PLT-25, REQ-PLT-27), each with a testable Acceptance.
- Status: closed — Never-send crate graph. `riffle-gmail` is now "No send code". REQ-PLT-24 confines `SendProvider` implementations to `riffle-send`, forbids `riffle-core` and `riffle-provider` from depending on it, and checks reachability from `riffle-mcp` and `riffle-agent` with `cargo tree` and a grep in CI.
- Status: closed — The REQ-PLT-01 portability check:
  - its Acceptance now uses `--target x86_64-pc-windows-msvc` and `--target aarch64-apple-darwin` with `-i … --depth 1`, filtered to direct dependents among workspace members;
  - REQ-PLT-03 moves named-pipe and `getpeereid` local IPC into `PlatformServices`, with a grep Acceptance.
- Status: closed — The performance Acceptance lines could not run where specified:
  - cold start is defined as `pkill`, then `sudo purge`, then launch;
  - D86 splits the budgets into CI-gated ones (REQ-PLT-19, REQ-PLT-21, REQ-PLT-22) on the named runner `riffle-bench-m1`, and a per-milestone manual run for REQ-PLT-20 on a named 14-inch MacBook Pro, recorded in `bench/manual/<milestone>.json`.
- Status: closed — REQ-PLT-07 now keeps notifications on by default (D37, D54, 12 `notify.enabled`). It registers `on_system_notification_response` at launch and requests authorisation through `PlatformServices` at the end of onboarding. Its Acceptance has the prompt appear once after the first account is added, and then a Critical banner with sound and an Important banner with default settings. Line 41 is corrected. Verified with `gh api` at gpui `v0.3.0` (531fd5df): in `gpui_platform_macos/src/system_notifications.rs`, `request_authorization()` is called only from `show()` (line 206). It is guarded by `authorization_requested` and uses Alert|Sound, the same options as REQ-PLT-07, so it does not prompt again. `on_response` → `initialize` only sets the delegate.
  - Original finding: REQ-PLT-07 contradicts the notification defaults (against D37, D54, 03 REQ-TRI-42, and 12 §8 `notify.enabled` default **on**).
  - REQ-PLT-07 says "Riffle neither posts nor registers the response callback until the user first turns notifications on", and its Acceptance expects the permission prompt only "after notifications are enabled in Settings". That makes notifications effectively off on a fresh install.
  - The decisions and the other spec files make Critical Banner + sound and Important Banner the out-of-box defaults. REQ-TRI-42's Acceptance requires a Critical fixture to post a banner "with default settings".
  - With 14 as written, a fresh install posts nothing for Critical mail until the user visits Settings, which breaks the "impossible to miss" principle for group 1.
  - The stated reason is also partly wrong: at `v0.3.0`, registering the response callback does not request authorisation. Only `show()` does (`system_notifications.rs` line 206).

  Fix in **14**:
  - Choose the moment the prompt appears without disabling the defaults. For example, request authorisation at the end of onboarding or on the first Critical or Important arrival, by posting through GPUI.
  - Register `on_system_notification_response` at launch. This is safe, because it does not prompt.
  - Rewrite the Acceptance so that, with default settings, the first Critical fixture after onboarding produces the prompt and then a banner.
  - Correct line 41.
- Status: closed — REQ-PLT-06's Acceptance uses a signed, access-group-entitled test binary that calls `SecItemCopyMatching` with `kSecUseDataProtectionKeychain = true` and `kSecAttrAccessGroup`, and it drops `security find-generic-password`. REQ-PLT-27's Acceptance runs the same binary over all access groups, a second test group (`errSecItemNotFound`) and the file-based keychain (`errSecItemNotFound`), and it drops `security dump-keychain`. Both match 15 REQ-SEC-01's approach.
  - Original finding: The Keychain Acceptance lines cannot observe the data-protection keychain that 15 REQ-SEC-01 requires (REQ-PLT-06, REQ-PLT-27).
  - REQ-PLT-06 checks storage with `security find-generic-password -s "Riffle"`, and REQ-PLT-27 asserts that "`security dump-keychain` shows no Riffle item outside that access group".
  - The `security` command-line tool works only on file-based keychains. Items written with `kSecUseDataProtectionKeychain` (or an access group under REQ-SEC-01) are not returned by `find-generic-password` and are not listed by `dump-keychain`.
  - As a result, REQ-PLT-06's positive check fails against a correct implementation, and REQ-PLT-27's negative check passes vacuously.

  Fix in **14**: replace both with a signed test binary that has Riffle's access-group entitlement. It runs `SecItemCopyMatching` with `kSecUseDataProtectionKeychain = true` and `kSecAttrAccessGroup` to find the item, and runs it again without the access group (or with `kSecAttrAccessGroup` set to another group) to show that no Riffle item exists elsewhere. This is the approach 15 REQ-SEC-01's Acceptance already takes.
- Status: closed — Re-review at c5bbb537 of the REQ-PLT-04 Acceptance, edited since (e9aa819) to apply 11's change-list row. Reply has a ⌘ binding (09 Global `cmd-r`; 11 Message › Reply ⌘R), so rebinding it to ⌘⇧Y correctly changes a real key equivalent. 09 has no binding, Kept or reserved entry for `shift-cmd-y`. Done is single-key only (09 Mail `e`; 11 Message › Done has a blank ⌘ cell and `E`), so the Acceptance now asserts that only the drawn hint changes and no key equivalent is registered. That is exactly 11 REQ-MNU-19 and its Acceptance (rebinding Done from `E` to `D`). The greyed-when-no-selection clause matches 11's *selection* predicate.
## Verdict
Verdict: PASS
