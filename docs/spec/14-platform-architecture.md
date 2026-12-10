# 14 — Platform and architecture

Prefix: **PLT**. Sources of truth: `docs/GOAL-BRIEF.md`, `docs/VISION.md`. Related: `08-agents-mcp.md` (MCP process model), `11-menus.md` (menu content), `15-security-privacy.md` (token storage policy and cache encryption), `16-roadmap.md` (when Windows ships).

## Context

Riffle is a Rust + GPUI app. It ships on macOS first with a native feel, and the architecture keeps a Windows build possible from day one. This file fixes the crate layout, states honestly what GPUI provides and what Riffle must build itself, and specifies these system integrations:

- credentials
- notifications
- the dock badge
- the default mail handler
- the login item and background running
- the menu bar extra
- sandboxing
- signing and notarisation
- auto-update
- the local store
- offline behaviour
- performance budgets

### What GPUI is today (verified December 2026)

GPUI now lives in its own repository, `zed-industries/gpui`, under Apache-2.0. It is split into per-platform crates (`gpui_platform_macos`, `gpui_platform_windows`, `gpui_platform_linux`, `gpui_platform_web`, with iOS experimental) and renderers (Metal on macOS, `gpui_renderer_d3d11` on Windows, `wgpu` elsewhere). Zed itself has shipped a stable Windows build since 15 October 2025, using DirectX 11 and DirectWrite, and requires a DirectX 11 GPU.

| Capability | macOS | Windows | What Riffle must add |
|---|---|---|---|
| Windows, titlebar, traffic lights, full screen, multi-window | GPUI (`WindowOptions`, transparent titlebar) | GPUI | Nothing |
| Main menu bar | GPUI `cx.set_menus` builds a real `NSMenu`, with key equivalents taken from the keymap | `set_menus` only **stores** the menus; nothing is drawn | Windows: a GPUI-drawn menu in the title bar, as Zed does (see `11-menus.md`) |
| Dock menu / Jump List | `set_dock_menu` | `set_dock_menu` (destination list) | Nothing |
| Context menus | Drawn by GPUI (not `NSMenu`) | Drawn by GPUI | Native look is matched in styling (`13-appearance.md`) |
| Text input and IME | `InputHandler` / `EntityInputHandler` bridge to `NSTextInputClient`, so IME and dead keys work. There is no native text view, so spell check, autocorrect and the Services menu are **not** free | Same, via TSF/IMM | Spell check through `NSSpellChecker` from `riffle-platform` (compose, `05-compose.md`). Editing widgets from `gpui-component` |
| Accessibility | AccessKit integration in GPUI with a macOS adapter. VoiceOver focus tracking was fixed in November 2026 (zed#67087). Platform accessibility identifiers are exposed (zed#61925). Every element still needs roles and labels from the app | AccessKit → UI Automation | Riffle labels every control and list row, and runs a VoiceOver test pass per milestone |
| System notifications | `SystemNotification` with actions, on `UNUserNotificationCenter` | `system_notifications` (toasts) | Nothing beyond the content rules in this file |
| Credentials | `write_credentials` / `read_credentials` (Keychain) | Credential Manager (`CredWriteW`), with a 2,560-byte blob limit | A wrapper for secrets over the Windows limit (REQ-PLT-06) |
| URL schemes and `open_urls` | `register_url_scheme`, `on_open_urls` | Same | Making Riffle the *default* mailto handler (REQ-PLT-09) |
| Quick Look | `quick_look` (macOS crate) | none | A Windows preview fallback (`06-attachments.md`) |
| Dock badge, menu bar extra (status item), login item | **none** | **none** | `riffle-platform`, using `objc2` on macOS and the `windows` crate on Windows |
| HTML email rendering | none | none | The week-one spike: Blitz vs WKWebView (`04-reading-rendering.md`) |

## Crate layout

```
riffle/
  crates/
    riffle-app        bin "Riffle": GPUI views, keymap, menus; the only crate that depends on gpui
    riffle-cli        bin "riffle": `riffle mcp` stdio shim, `riffle doctor`, `riffle open <mailto>`
    riffle-core       domain types, actions (triage, labels, drafts), event log, undo stack; no IO, no gpui
    riffle-store      SQLite (rusqlite, bundled), migrations, single-writer actor, FTS5 tables, blob cache
    riffle-sync       sync scheduler, outbox replay, backoff, per-account status
    riffle-provider   `trait Provider` and the unified label/folder model
    riffle-gmail      Gmail REST provider (history.list incremental sync, batchModify, drafts, send)
    riffle-send       the provider send path; reachable only via HumanSendIntent (08-agents-mcp REQ-AGT-10)
    riffle-mime       mail-parser + mail-auth wrapper, HTML→text, header model
    riffle-render     HTML email rendering, chosen by the week-one spike
    riffle-rules      deterministic rules engine
    riffle-mcp        MCP server (socket, named pipe, loopback HTTP), scopes, audit
    riffle-agent      built-in inbox agent, OpenAI-compatible / Anthropic clients
    riffle-platform   trait PlatformServices + macos.rs / windows.rs (badge, status item, login item,
                      default handler, power state, spell check); objc2 / windows-rs live only here
    riffle-imap, riffle-graph, riffle-jmap   later providers behind riffle-provider
```

These dependency rules are checked in CI:

- `riffle-core` depends on neither `gpui` nor `tokio`.
- Only `riffle-app` depends on `gpui`.
- Only `riffle-platform` (plus GPUI itself) uses `objc2*` or `windows*`.
- `riffle-mcp` and `riffle-agent` do not depend on `riffle-send`.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| UI toolkit | GPUI with `gpui-component` | **Tauri/WebView**: not native, slower, against the Superhuman-grade feel. **SwiftUI with a Rust core**: no path to Windows, and two languages. **egui/iced**: weaker text and IME support, and less proven in a shipping product than GPUI is in Zed |
| Process model | One process. The window can close while the process lives on. Plus a CLI shim | **Separate background daemon (launchd agent) and UI client**: two writers to the store or an IPC layer, and changes no longer appear live. Revisit only if memory with the window closed misses its budget |
| Distribution | Developer ID, outside the Mac App Store, **not sandboxed**, hardened runtime on | **Mac App Store and the App Sandbox**: the `riffle` CLI shim launched by other tools' agent hosts, launching the app hidden from that shim, and a well-known socket path outside the container all fight the sandbox. Sparkle and Keychain work either way |
| Auto-update, macOS | Sparkle 2 (EdDSA-signed appcast, delta updates), embedded as a framework and driven through `objc2` | **Velopack on macOS**: one tool for both platforms, but less native update UX and .NET tooling in the build. **A hand-written updater (Zed-style)**: code we would own forever |
| Auto-update, Windows | Velopack (Rust crate, installer and delta packages) | **MSIX with App Installer**: package identity helps badges and toasts but complicates the unpackaged build that GPUI apps use. Revisit when Windows ships |
| Credential store | GPUI credential API on both platforms, behind `riffle-platform::Secrets` | **The `keyring` crate**: fine, but duplicates what GPUI already wraps. **Secrets in SQLite**: rejected outright |
| Local store | SQLite through `rusqlite` with bundled SQLite, WAL, one writer actor and a pool of read connections | **sled/redb**: no SQL or FTS. **Maildir on disk**: fine for bodies, no good for queries. Bodies go in a blob cache beside the DB (REQ-PLT-15) |
| Minimum OS | macOS 13 Ventura (`SMAppService`, `NSWorkspace.setDefaultApplication`) and Windows 10 22H2 | **macOS 12**: would need the deprecated `SMLoginItemSetEnabled` and `LSSetDefaultHandlerForURLScheme` |
| Menu bar extra | An `NSStatusItem` whose popover is a GPUI `PopUp` window | **A tray-only app with no Dock icon**: hides a primary app. It remains an opt-in setting |

## Requirements

### Workspace and portability

- **REQ-PLT-01** The repository is a Cargo workspace with the crates listed in "Crate layout", and CI enforces the dependency rules: only `riffle-app` depends on `gpui`, only `riffle-platform` depends on `objc2*` or `windows*`, and `riffle-core` depends on neither `gpui` nor `tokio`.
  Acceptance: A CI job runs `cargo tree -i gpui`, `cargo tree -i objc2` and `cargo tree -i windows` and fails if any crate outside the allowed set appears. Adding `gpui` to `riffle-core` makes the job fail.
- **REQ-PLT-02** Every pull request builds the whole workspace for `x86_64-pc-windows-msvc` and runs the tests of all non-UI crates on Windows, even though Windows is not shipped in v1.
  Acceptance: The CI matrix has a `windows-latest` job running `cargo build --workspace` and `cargo test --workspace --exclude riffle-app`, and it is a required check on `main`.
- **REQ-PLT-03** All OS integration goes through `riffle_platform::PlatformServices`: secrets, badge, status item, login item, default mail handler, power state, spell check and notification permission. There is a macOS implementation and a Windows implementation of each, and a stub that returns `Unsupported` on other targets.
  Acceptance: `grep -r "objc2\|windows::" crates --include=*.rs` returns matches only under `crates/riffle-platform` (and `riffle-app`'s GPUI view code has none).

### GPUI on macOS

- **REQ-PLT-04** The macOS main menu is built with GPUI `set_menus` from the same action registry as the keymap, so every menu item shows its current shortcut and is enabled according to the same predicate the command palette uses.
  Acceptance: Rebinding "Done" from `E` to `D` in the keymap changes the Message → Done menu item's key equivalent to `D` without a restart, and the item is greyed when no message is selected.
- **REQ-PLT-05** Every interactive element and every message-list row exposes an AccessKit role and label (a row reads as "<sender>, <subject>, <account>, <class>, unread"), and focus moves the VoiceOver cursor.
  Acceptance: With VoiceOver on, `J`/`K` in the message list announce each row's label, and Accessibility Inspector shows a role and a non-empty label for every control in the main window.

### Credentials

- **REQ-PLT-06** OAuth refresh tokens and agent cloud keys are stored only through `PlatformServices::secrets` (Keychain on macOS, Credential Manager on Windows), never in SQLite, logs or settings files. A secret larger than the Windows 2,560-byte limit is stored as a DPAPI-encrypted blob in the store, and its key is kept in Credential Manager.
  Acceptance: After adding a Gmail account, `security find-generic-password -s "Riffle"` finds the entry, and `grep -a` of the DB, the logs and the settings directory for the refresh-token value finds nothing. A Windows unit test writing a 4 KB secret round-trips it.

### Notifications, badge and menu bar extra

- **REQ-PLT-07** System notifications are posted through GPUI `SystemNotification` for Critical mail by default (Important is optional), carry Done, Star and Open actions, and ask for notification permission only when the user first turns notifications on, not at launch.
  Acceptance: On a fresh install, no permission prompt appears at first launch. After enabling notifications, a Critical test message shows a banner, and choosing "Done" on it removes `INBOX` in Gmail without opening a window.
- **REQ-PLT-08** The Dock badge (`NSApp.dockTile.badgeLabel`) shows the count of unread mail in the classes chosen in Settings (default: Critical + Important), clears at zero, and updates within 1 s of a change. The Windows equivalent is a taskbar overlay icon via `ITaskbarList3::SetOverlayIcon`.
  Acceptance: Marking the last unread Critical message as read clears the badge within 1 s. Three new Important messages show the badge "3".
- **REQ-PLT-09** An optional menu bar extra (`NSStatusItem`, on by default when "keep running in background" is on) shows unread Critical and Important counts, agent activity (running, paused, last action), a "Pause agents" toggle, Open Riffle and Quit. Its popover is a GPUI window.
  Acceptance: With the main window closed, clicking the status item opens the popover within 150 ms, showing counts that match the badge. "Pause agents" makes every MCP write return `agents_paused` until it is turned off.

### Default mail handler and login item

- **REQ-PLT-10** Riffle declares `mailto` in `CFBundleURLTypes`, offers "Make Riffle the default mail app" in Settings (calling `NSWorkspace.setDefaultApplication(at:toOpenURLsWithScheme:)`, which shows the system confirmation), and opens a compose window filled from RFC 6068 fields (`to`, `cc`, `bcc`, `subject`, `body`) on a `mailto:` URL. On Windows the button registers Default Programs capabilities and opens `ms-settings:defaultapps`, because Windows does not allow apps to set defaults themselves.
  Acceptance: After confirming, `open "mailto:a@x.com?cc=b@x.com&subject=Hi%20there&body=Line1%0ALine2"` opens a Riffle compose window with To, Cc, Subject "Hi there" and a two-line body.
- **REQ-PLT-11** "Open at login" registers Riffle with `SMAppService.mainApp` and launches it hidden with no window when started at login, so sync, rules and MCP run in the background. The toggle reflects the real `SMAppService` status, including "requires approval" in System Settings.
  Acceptance: With the toggle on, after logging out and in, `pgrep -x Riffle` shows the process, no window is open, and the status item is present. Turning the login item off in System Settings → General → Login Items makes Riffle's toggle show off on its next activation.
- **REQ-PLT-12** Closing the last window keeps the process running when "Keep running in background" is on (the default). Cmd-Q asks for confirmation only while agent work or an outbox send is pending, and quits immediately otherwise.
  Acceptance: Closing the window with the setting on leaves the process alive and the MCP socket answering. Cmd-Q with an empty outbox quits within 1 s with no dialog.

### Distribution and updates

- **REQ-PLT-13** Release builds are signed with a Developer ID Application certificate with hardened runtime enabled, notarised with `notarytool`, and stapled. The `riffle` CLI inside the bundle is signed with the same identity.
  Acceptance: `spctl -a -vv Riffle.app` reports "accepted, source=Notarized Developer ID", and `codesign -dv --verbose=4` on both binaries shows the hardened runtime flag and the same Team ID.
- **REQ-PLT-14** Updates are delivered by Sparkle 2 from an EdDSA-signed appcast over HTTPS, checking daily, with an option to install automatically or on prompt. An update is never installed while compose has unsaved changes or the outbox is not empty.
  Acceptance: Publishing a test appcast with a higher version shows the update prompt on "Check for Updates…". Tampering with the archive's signature makes Sparkle reject it, and the app keeps running the old version.

### Store and offline

- **REQ-PLT-15** The store is SQLite in WAL mode at `~/Library/Application Support/Riffle/riffle.db`, written by exactly one writer task, with migrations embedded in the binary and run at start-up. Message bodies are stored as zstd-compressed RFC 5322 blobs under `~/Library/Caches/Riffle/blobs/<account>/`, and are evicted after a configurable age (default 180 days) while metadata is kept.
  Acceptance: `PRAGMA journal_mode` returns `wal`. Deleting the blob cache and reopening a thread re-fetches its body from Gmail. A test that opens a v1 database with v2 code migrates it with no data loss.
- **REQ-PLT-16** Offline, every read view works from the cache, and triage actions (done, star, labels, undo) apply locally at once and are queued in a durable outbox of idempotent label operations. The outbox is replayed in order on reconnect.
  Acceptance: With networking off, pressing `E` on 5 messages removes them from the list at once, the account shows "Offline · 5 pending", and after reconnecting Gmail shows the 5 messages without `INBOX` within 60 s.
- **REQ-PLT-17** A send attempted offline goes into a visible Outbox, from which it can be cancelled until it is sent. It is sent on reconnect only if it is less than 24 hours old; otherwise it waits for the user to confirm.
  Acceptance: A message sent offline appears in Outbox and can be cancelled from there. After reconnecting within 24 hours it is sent and appears in Gmail Sent. A message queued more than 24 hours ago shows "Send now?" instead of being sent.
- **REQ-PLT-18** Each account shows an explicit state: `syncing`, `up to date`, `offline`, `auth expired` or `error <reason>`. A dead token shows a one-key re-auth prompt instead of a silent retry loop.
  Acceptance: Revoking Riffle's access in the Google account page makes that account show "Re-authenticate (R)" within one poll interval, and other accounts keep syncing.

### Performance budgets

Baseline machine: MacBook Air M1, 8 GB, macOS 15. Fixture: 4 accounts, 50,000 cached messages, 2,000 in the inbox views. All of these budgets are measured by `cargo bench -p riffle-app --bench budgets`, which uses a synthetic mailbox and `os_signpost` intervals, and is run in CI on Apple Silicon.

- **REQ-PLT-19** From a cold launch (process not running, after a reboot cache flush), the first window is visible within 300 ms (p50) and the unified inbox is interactive, populated from the cache, within 500 ms (p50) and 800 ms (p95).
  Acceptance: The budget benchmark reports `cold_start_window_visible_p50 ≤ 300ms` and `cold_start_interactive_p50 ≤ 500ms`, `p95 ≤ 800ms` over 20 runs.
- **REQ-PLT-20** The message list is virtualised (`uniform_list`). Scrolling continuously through 10,000 rows renders at the display's refresh rate with no frame over 16.7 ms on a 60 Hz display and at most 1% of frames over 8.3 ms on a 120 Hz ProMotion display.
  Acceptance: A 10-second automated fling over 10,000 rows records frame times showing zero frames over 16.7 ms and at most 1% over 8.3 ms on ProMotion hardware.
- **REQ-PLT-21** From a key press to the visible result of a local action (`E`, `S`, `J`/`K`, `U`) takes at most 16 ms, independent of the network. Opening a cached plain-text thread takes at most 50 ms, and a cached HTML thread at most 150 ms.
  Acceptance: Signpost intervals in the budget benchmark show `key_to_paint_p95 ≤ 16ms`, `open_text_thread_p95 ≤ 50ms` and `open_html_thread_p95 ≤ 150ms`.
- **REQ-PLT-22** Resident memory stays at or below 300 MB with the window open and at or below 150 MB with every window closed (excluding any local model server, which is a separate process). Average CPU stays at or below 1% when idle with sync polling active.
  Acceptance: After a 30-minute idle run of the fixture, `footprint` reports ≤ 300 MB with the window open and ≤ 150 MB after closing it, and `powermetrics` shows Riffle's average CPU at ≤ 1%.

### Diagnostics

- **REQ-PLT-23** Logs go through `tracing` to rotated files in `~/Library/Logs/Riffle/` (7 files of 10 MB each). Message bodies, tokens and email addresses are redacted by default. `riffle doctor` prints the versions, account states, socket status, store size and last sync per account.
  Acceptance: After a day's use, `grep -E "@|ya29\.|1//"` over the log directory finds no email addresses or Google token prefixes, and `riffle doctor` exits 0 and prints one status line per account.

## Limitations and how they are overcome

| Limitation | Effect | How Riffle overcomes it |
|---|---|---|
| GPUI has no native text view | No system spell check, autocorrect or Services menu in compose | `NSSpellChecker` through `riffle-platform`. Compose v1 is Markdown/plain text (VISION.md), which keeps this small |
| GPUI's Windows `set_menus` draws nothing | No menu bar on Windows | A GPUI-drawn title-bar menu from the same action registry, as Zed does on Windows (`11-menus.md`) |
| GPUI accessibility is young: AccessKit is wired in, but correctness depends on app annotations, and VoiceOver focus following was fixed only in November 2026 | Screen-reader users could be stranded | REQ-PLT-05, plus a VoiceOver pass per milestone. Bugs are reported upstream to `zed-industries/gpui` |
| GPUI has no dock badge, status item or login item API | These features would be missing | `riffle-platform` implements them with `objc2` (macOS) and `windows` (Windows) |
| WKWebView, if the rendering spike chooses it, draws above GPUI and takes key focus | Overlays and the palette cannot cover the reader | That is the week-one spike's question (`04-reading-rendering.md`). The fallback is Blitz in-scene |
| The Windows Credential Manager blob limit is 2,560 bytes | Long Microsoft tokens may not fit | DPAPI-encrypted blob with the key held in Credential Manager (REQ-PLT-06) |
| Windows will not let an app set itself as the default handler | No one-click default on Windows | Register capabilities and open the Default Apps settings page (REQ-PLT-10) |
| Not sandboxed | Less containment if Riffle is compromised | Hardened runtime, notarisation, a `0600` socket, no LAN listener, and the threat model in `15-security-privacy.md` |
| Unpackaged Windows apps lack some identity-bound features (badge notifications, some toast behaviours) | Weaker Windows shell integration | Overlay icon for the badge. Revisit MSIX when Windows ships (`16-roadmap.md`) |

## References

- GPUI repository and README (platforms, renderers) — https://github.com/zed-industries/gpui
- GPUI documentation and accessibility guide — https://gpui.rs/docs/ and https://gpui.rs/docs/accessibility
- Zed for Windows, stable release announcement (15 October 2025) — https://zed.dev/blog/zed-for-windows-is-here
- Zed Windows platform docs (DirectX 11 requirement) — https://zed.dev/docs/windows
- Zed Windows progress report — https://zed.dev/blog/windows-progress-report
- zed#67087, VoiceOver focus fix (closed 17 November 2026) — https://github.com/zed-industries/zed/issues/67087
- zed#61925, accessibility identifiers exposed — https://github.com/zed-industries/zed/issues/61925
- AccessKit — https://github.com/AccessKit/accesskit
- gpui-component — https://github.com/longbridge/gpui-component
- Blitz — https://github.com/DioxusLabs/blitz
- SMAppService — https://developer.apple.com/documentation/servicemanagement/smappservice
- NSWorkspace setDefaultApplication — https://developer.apple.com/documentation/appkit/nsworkspace/setdefaultapplication(at:toopenurlswithscheme:completion:)
- NSDockTile — https://developer.apple.com/documentation/appkit/nsdocktile
- UserNotifications — https://developer.apple.com/documentation/usernotifications
- App Sandbox — https://developer.apple.com/documentation/security/app-sandbox
- Notarizing macOS software — https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution
- Sparkle — https://sparkle-project.org/documentation/
- Velopack Rust crate — https://docs.rs/velopack
- CredWriteW — https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew
- Windows Default Programs — https://learn.microsoft.com/en-us/windows/win32/shell/default-programs
- Taskbar extensions (overlay icons) — https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions
- Windows app notifications quickstart — https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-quickstart
- MSIX overview — https://learn.microsoft.com/en-us/windows/msix/overview
- SQLite WAL — https://www.sqlite.org/wal.html
- SQLite FTS5 — https://www.sqlite.org/fts5.html
- rusqlite — https://docs.rs/rusqlite
- mail-parser — https://docs.rs/mail-parser
