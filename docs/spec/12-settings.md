# 12 — Settings (SET)

Status: draft for review, 2026-12-10. Prefix `SET`. Related: `13-appearance.md` (APP), `11-menus.md` (MNU), `08-agents-mcp.md` (AGT), `02-accounts-providers.md` (PRV), `05-compose.md` (CMP), `15-security-privacy.md` (SEC), `09-keyboard-commands.md` (KEY). Design frames: `Settings — General` (L+D) and one frame per pane below.

## Context

Patrick said Superhuman had "good settings". In practice that means few settings, each with a sensible default, and nothing you must configure before the app is useful. Mimestream is the model for how a Gmail client's settings look on a Mac: a fixed-width window, a toolbar of panes with icons, and changes that apply instantly with no Save button.

Riffle adds two things a developer wants:

- **A settings file.** Every control is backed by a key in `settings.json` (Allele's pattern), so settings can be versioned, diffed and edited by an agent or by hand.
- **Visibly safe defaults** for agents and privacy: MCP off, remote images blocked, client workspaces excluded from agents.

### The window

- Opened by ⌘, (Riffle › Settings…). It is a single window: opening it again focuses the existing one.
- 680 pt fixed width, with the height fitted to the pane. A toolbar row holds the ten pane icons with labels. The last pane is remembered.
- A search field (⌘F inside Settings) filters controls across all panes and highlights matches, as macOS System Settings does.
- Changes apply immediately and are written to `~/Library/Application Support/Riffle/settings.json` (Windows: `%APPDATA%\Riffle\settings.json`).
- A **Restore Defaults** button at the bottom of each pane resets that pane only.
- Controls use the macOS settings form layout: right-aligned labels in a 220 pt column, controls on the left of the right column, and help text in `text.secondary` below the control.

### Control types

| Type | Meaning |
|---|---|
| Toggle | on/off switch (checkbox style on macOS 14+, switch for top-level enables) |
| Popup | single choice from a list |
| Segmented | 2–4 mutually exclusive options shown inline |
| Radio | single choice with a description per option |
| Stepper | integer with bounds |
| Slider | continuous value with tick marks |
| Text | single-line text field |
| Path | folder picker showing the current path |
| Table | editable list with + / − buttons |
| Swatches | colour choice from a fixed palette |
| Button | runs an action; destructive buttons are red and confirm |
| Info | read-only value |

Settings keys use dotted paths (`inbox.done_action`). Each table below lists the label, the type, the default, and the settings key.

## Panes

### 1. General

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Default mail app | Info + Button "Make Default" | Info shows the current handler | `mailto:` registration; Button hidden when Riffle is already the default |
| Open at login | Toggle | off | `general.open_at_login` (SMAppService on macOS, Run key on Windows) |
| Keep running when the last window closes | Toggle | on | `general.keep_running`; sync and MCP keep working; Dock icon stays |
| Restore windows at launch | Toggle | on | `general.restore_windows` |
| Dock badge shows | Popup: Critical only / Critical + Important unread / All inbox unread / Nothing | Critical + Important unread | `general.badge` |
| Check for new mail | Popup: Every 30 s / 60 s / 2 min / 5 min / Manually | Every 30 s | `general.sync_interval_secs` = 30 (Gmail `history.list` poll; 5 min when the app is hidden) |
| Keep message bodies offline for | Popup: 30 days / 90 days / 1 year / All mail | 90 days | `general.body_cache_days` = 90 |
| Download attachments automatically up to | Popup: Never / 5 MB / 10 MB / 25 MB / Always | 10 MB | `general.attachment_autodownload_mb` = 10 |
| Downloads folder | Path | `~/Downloads` | `general.downloads_dir` |
| Open links in | Popup: default browser / installed browsers | Default browser | `general.browser` |
| Check for updates automatically | Toggle | on | `general.auto_update` |
| Update channel | Segmented: Stable / Beta | Stable | `general.update_channel` |

### 2. Accounts

The left column is a Table of accounts (colour dot, short label, address, status). The **+** button opens the `Onboarding — Add Account` provider picker; the **−** button triggers Revoke Access and Remove. The right column edits the selected account.

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Description | Text | the account's display name from the provider, for example "Patrick D'Orival" | `accounts[].name` |
| Short label | Text (2–4 chars) | first 3 letters of the domain, upper-case (`DEV`); `ME` for gmail.com | `accounts[].label` |
| Colour | Swatches (8, APP) | next unused colour in APP order | `accounts[].color` |
| Ownership | Radio: Mine / I administer this Workspace / Client's Workspace | Mine for gmail.com, otherwise asked during onboarding | `accounts[].ownership`; Client's Workspace sets the agent and signature defaults below |
| Include in unified views | Toggle | on | `accounts[].unified` |
| Sync this account | Toggle | on | `accounts[].sync_enabled` |
| Send-as addresses | Table (read-only, with a Refresh button) | loaded from Gmail `users.settings.sendAs` | aliases are managed in Gmail and mirrored here |
| Default From address | Popup | the primary address | `accounts[].default_from` |
| OAuth client | Popup of the stored BYO client configs, plus "Add Client…" | the client used at sign-in | `accounts[].oauth_client`; client secrets live only in the Keychain |
| Status | Info | "Synced 09:14 · history 1234567 · 8,212 threads" | live |
| Re-authenticate… | Button | | runs the OAuth flow |
| Full Resync… | Button | | confirms; keeps local drafts |
| Revoke Access and Remove… | Button (destructive) | | revokes the token at the provider, deletes the Keychain entry and wipes local data; typed confirmation |

### 3. Inbox & Triage

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Views in the sidebar | Table of checkboxes (reorderable): Critical, Important, Other, Notifications, Feed, Screener, Starred, Agent Drafts, Drafts, Sent, All Mail | all on | `inbox.views` |
| View at launch | Popup (enabled views) | Important | `inbox.launch_view` |
| Done does | Radio: "Archive (remove from Inbox)" / "Add the riffle/done label, keep in Inbox" | Archive | `inbox.done_action` = `archive` (VISION decision, awaiting Patrick's confirmation; see `decisions.md`) |
| After Done, show | Popup: Next older thread / Next newer thread / Back to list | Next older thread | `inbox.after_done` |
| Undo history | Stepper 1–100 | 50 actions | `inbox.undo_depth` |
| Undo toast stays for | Popup: 4 s / 6 s / 10 s | 6 s | `inbox.undo_toast_secs` |
| Mark as read | Popup: When opened / After 2 s in reader / Manually | When opened | `inbox.mark_read` |
| Conversation order | Segmented: Oldest first / Newest first | Oldest first | `inbox.thread_order` (Gmail order) |
| Bundle unimportant notifications | Toggle | on | `inbox.bundle_notifications` (class 3 grouped per sender into one row) |
| Screener for first-time senders | Toggle | on | `inbox.screener`; new senders wait in Screener instead of Important or Other |
| Screener applies to | Popup: Personal accounts / All accounts | Personal accounts | `inbox.screener_scope` |
| Classification | Radio: Rules only / Rules + connected agents | Rules + connected agents | `inbox.classifier`; with no agent connected this behaves as Rules only |
| Rules… | Button | | opens the Rules editor sheet: sender, domain, header, subject and keyword conditions mapped to a class or label |
| Critical keywords | Table | `contract`, `invoice overdue`, `final notice`, `security alert`, `sign-in attempt`, `legal` | `inbox.critical_keywords` (input to the rules layer, TRI) |
| Confirm bulk actions above | Stepper 10–500 | 25 threads | `inbox.bulk_confirm_threshold` |

### 4. Agents & MCP

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Enable MCP server | Toggle (top-level switch) | **off** | `mcp.enabled` |
| Transports | Info | "stdio (launched by client) · Unix socket `~/Library/Application Support/Riffle/mcp.sock`, mode 0600" | per AGT |
| Approve new clients | Popup: Ask every time / Never allow new clients | Ask every time | `mcp.new_client_policy` |
| Registered clients | Table: name, scopes, accounts, last seen, Revoke button | empty | `mcp.clients[]` |
| Default scope for a new client | Radio: Read only / Read + label / Read + label + drafts | Read only | `mcp.default_scope` |
| Per-client scopes | Checkboxes per selected client: `read`, `set_labels`, `mark_done`, `star`, `create_draft` | `read` only | there is no send scope, and none can be added (AGT) |
| Accounts visible to agents | Checkbox per account | on for Mine and administered accounts; **off** for Client's Workspace accounts | `mcp.accounts` |
| Process new mail as it arrives | Toggle | off | `mcp.background_processing`; notifies subscribed clients of new messages |
| Agent label prefix | Info | `ai/` | labels written by agents always carry this prefix |
| Show Agent Drafts view | Toggle | on | `mcp.drafts_view` |
| Max messages per tool call | Stepper 1–200 | 50 | `mcp.max_batch` |
| Rate limit per client | Popup: 30 / 60 / 120 calls per minute | 60 | `mcp.rate_limit_per_min` |
| Keep audit log for | Popup: 30 days / 90 days / 1 year / Forever | 90 days | `mcp.audit_retention_days` |
| Open Audit Log | Button | | Window › Agent Activity |
| Pause all agents | Toggle | off | `mcp.paused`; also in the App and Dock menus |
| Revert agent labels… | Button | | removes every `ai/…` label applied in a chosen time range; confirms with a count |

### 5. Keyboard

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Shortcut preset | Popup: Riffle (Superhuman-style) / Gmail / Apple Mail | Riffle | `keyboard.preset` (KEY defines the three) |
| Single-key shortcuts | Toggle | on | `keyboard.single_keys`; off leaves only ⌘ shortcuts |
| Sequence timeout (`G` then `I`) | Slider 500–2000 ms | 1000 ms | `keyboard.sequence_timeout_ms` |
| Show shortcut bar | Toggle | on | `view.footer` (mirrors View › Show Shortcut Bar) |
| Show shortcuts in tooltips | Toggle | on | `keyboard.tooltips` |
| Shortcuts | Table with search: command, binding, conflict marker; click a binding to record a new one | the preset's map | saved to `keymap.json` as overrides only |
| Conflicts | Info row per conflict | none | warns on duplicates and macOS-reserved combinations (KEY list) |
| Global shortcut for New Message | Recorder | none | `keyboard.global_compose`; works when Riffle is in the background |
| Open keymap.json | Button | | opens it in the external editor |
| Restore Preset Shortcuts | Button | | clears the overrides |

### 6. Appearance

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Theme | Segmented: System / Light / Dark | System | `appearance.theme` |
| Accent colour | Swatches: Riffle Blue + 7 alternatives + "Follow system" | Riffle Blue | `appearance.accent` |
| Density | Segmented: Compact / Comfortable / Roomy | Comfortable | `appearance.density` |
| Text size | Slider 11–18 pt | 13 pt | `appearance.font_size` |
| Reader font | Popup: System / Serif (New York) | System | `appearance.reader_font` |
| Show account colour on rows | Toggle | on | `appearance.row_account_marker` (only shown with 2+ accounts) |
| Show sender avatars | Toggle | off | `appearance.avatars` (off by default: calm, and no remote fetch) |
| Snippet lines | Popup: Density default / 0 / 1 / 2 | Density default | `appearance.snippet_lines` |
| HTML mail in dark mode | Radio: Adapt colours / Original on a light card / Always original | Adapt colours | `appearance.dark_html` (APP) |
| Reader width | Popup: Readable (720 pt) / Full | Readable | `appearance.reader_width` |

### 7. Signatures & Compose

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Compose format | Segmented: Markdown / Plain text | Markdown | `compose.format` (VISION: Markdown converted to HTML) |
| Signatures | Table: one row per send-as address, Source popup (Gmail signature / Riffle signature / None), editor for Riffle signatures | Gmail signature for every alias | `compose.signatures[]`; Gmail signatures are fetched from `users.settings.sendAs` and refreshed on each sync |
| Signature position in replies | Segmented: Above quoted text / Below quoted text | Above quoted text | `compose.signature_position` |
| Undo send delay | Popup: Off / 5 s / 10 s / 20 s / 30 s | 10 s | `compose.undo_send_secs` = 10 |
| Default reply | Segmented: Reply / Reply All | Reply | `compose.default_reply` |
| Reply from | Popup: Address the message was sent to / Account's default From | Address the message was sent to | `compose.reply_from` |
| Quote in replies | Popup: Whole message / Selected text when there is a selection | Selected text when there is a selection | `compose.quote` |
| Include attachments when forwarding | Toggle | on | `compose.forward_attachments` |
| Mark thread Done after sending a reply | Toggle | off | `compose.send_and_done` |
| Check spelling while typing | Toggle | on | `compose.spellcheck` |
| Warn about a missing attachment | Toggle | on | `compose.warn_missing_attachment` (detects "attached", "enclosed" and similar with no file) |
| Warn before sending outside the client's domain | Toggle | on | `compose.warn_external_client`; only for Client's Workspace accounts |
| Suggest a link instead of attaching files above | Popup: 10 MB / 25 MB / Never | 25 MB | `compose.large_file_mb` (Gmail's limit is 25 MB) |

### 8. Notifications

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Allow notifications | Toggle + Info (OS permission state) + "Open System Settings" Button | on (if the OS grants permission) | `notify.enabled` |
| Critical mail | Popup: Banner + sound / Banner / Badge only / None | Banner + sound | `notify.critical`; marked Time Sensitive when the entitlement is present |
| Important mail | Popup: same options | Banner | `notify.important` |
| Other mail | Popup | None | `notify.other` |
| Notifications (class 3) | Popup | None | `notify.notifications` |
| Feed and marketing | Popup | None | `notify.feed` |
| New sender in Screener | Popup | Badge only | `notify.screener` |
| Agent draft ready for review | Toggle | on | `notify.agent_draft` |
| Account needs attention (auth or sync error) | Toggle | on (cannot be set to None for auth expiry) | `notify.account_health` |
| Show message preview | Popup: Always / When unlocked / Never | When unlocked | `notify.preview` |
| Sound | Popup (system sounds) | "Glass" for Critical; none for the others | `notify.sound` |
| Per-account | Table of toggles per account | on for all | `notify.accounts` |
| Quiet hours | Toggle + time range | off; 22:00–07:00 when enabled | `notify.quiet_hours`; Critical still notifies |

### 9. Privacy & Security

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Remote content in messages | Radio: Block / Load from people in my contacts and Screener-allowed senders / Always load | Block | `privacy.remote_content` |
| Block tracking pixels | Toggle | on (locked on while remote content is blocked) | `privacy.block_trackers` |
| Show authentication warnings (SPF, DKIM, DMARC failures) | Toggle | on | `privacy.auth_warnings` |
| Warn about lookalike sender domains | Toggle | on | `privacy.lookalike_warnings` |
| Show the real address when link text differs | Toggle | on | `privacy.link_reveal` |
| Confirm before opening mismatched links | Toggle | on | `privacy.link_confirm` |
| Encrypt local mail cache | Info | "On: key stored in Keychain" | always on (SEC); shown for assurance, not configurable |
| Lock Riffle after inactivity | Popup: Never / 5 min / 15 min / 1 hour | Never | `privacy.lock_after` |
| Unlock with Touch ID | Toggle | off; enabled when Lock is set | `privacy.touch_id` |
| Send crash reports | Popup: Ask / Always / Never | Ask | `privacy.crash_reports`; mail content and addresses are never included |
| Usage analytics | Info | "Riffle collects no usage analytics." | no setting, because nothing is collected |
| Clear local cache… | Button | | deletes cached bodies and attachments; accounts stay signed in |
| Export my data… | Button | | settings, rules, keymap, audit log and agent drafts as a zip |

### 10. Advanced

| Control | Type | Default | Key / notes |
|---|---|---|---|
| Data folder | Path (Info + "Show in Finder") | `~/Library/Application Support/Riffle` | moving it requires a relaunch |
| Settings file | Info + "Open in Editor" Button | `settings.json` path | edits are picked up live |
| Log level | Popup: Error / Warning / Info / Debug | Info | `advanced.log_level`; Debug auto-reverts after 24 h |
| Open Logs Folder | Button | | |
| Concurrent sync requests per account | Stepper 1–8 | 4 | `advanced.sync_concurrency` |
| History page size | Popup: 100 / 250 / 500 | 500 | `advanced.history_page_size` |
| Gmail API quota used today | Info | live, per account | for diagnosing rate limits |
| HTML rendering engine | Popup | the engine chosen by the RDR spike | `advanced.renderer`; the non-default option is labelled "Experimental" |
| Network proxy | Popup: Use system settings / None | Use system settings | `advanced.proxy` |
| MCP traffic inspector | Toggle | off | `advanced.mcp_inspector`; shows raw JSON-RPC in Agent Activity |
| Full Resync All Accounts… | Button | | confirms |
| Export Diagnostics… | Button | | same as Help › Export Diagnostics |
| Reset All Settings… | Button (destructive) | | resets `settings.json` and `keymap.json`; accounts are untouched |

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Settings window shape | Fixed-width toolbar panes (Mimestream, Apple Mail) | A sidebar list like macOS 13+ System Settings (heavy for ten panes; Mimestream uses toolbar panes); in-app settings inside the main window (Superhuman's web model; non-native) |
| Apply model | Instant apply, no Save button | OK/Cancel (not a Mac convention for settings) |
| Storage | `settings.json`, readable and watched for edits | Opaque `NSUserDefaults` plist (not diffable, awkward for agents to read, and different on Windows) |
| MCP default | Off, read-only scope once on | On by default (an agent surface must be an explicit choice); write scopes on by default (violates least privilege) |
| Remote images | Blocked by default | Load by default (tracking pixels; Apple Mail's Privacy Protection proxies images, but Riffle has no server to proxy through) |
| Signatures | Gmail signatures by default | Riffle-only signatures (this is exactly the Apple Mail complaint in GOAL-BRIEF) |
| Undo send | 10 s | 5 s (too short to catch a mistake); 30 s (delays every send) |
| Number of settings | Only what a person would plausibly change; everything else is hard-coded | Exposing every knob (against *calm*, and every combination multiplies testing) |

## Limitations and how they are overcome

- **GPUI has no native form controls**, so Riffle's settings controls are drawn, not AppKit widgets. Overcome: Riffle builds one shared settings-form component (label column, control, help text) from APP tokens, and the Settings — General frame is checked side by side with Mimestream's General pane in design review.
- **Gmail signatures are HTML.** A Markdown composer can't edit them directly. Overcome: Gmail signatures are inserted as-is (HTML) and are read-only in Riffle. Editing happens in Gmail, and the Refresh button re-fetches. Riffle signatures are Markdown.
- **The OS can deny notification permission**, which makes the toggles meaningless. Overcome: the pane shows the live permission state and an "Open System Settings" button, and the Critical class falls back to a Dock badge and a red toolbar chip, which need no permission.
- **Time Sensitive notifications need an entitlement** that may be denied for a developer-ID build. Overcome: without it, Critical uses a standard banner with sound, and the pane says so.
- **Hand-edited `settings.json` can be invalid.** Overcome: an invalid file is ignored with a banner naming the line and error. The last valid settings stay in effect, and unknown keys are preserved but ignored.
- **Touch ID is unavailable on Windows.** Overcome: Windows Hello is used through the same setting, and the label adapts to the platform.

## Requirements

- **REQ-SET-01** Settings opens with ⌘, as a single 680 pt fixed-width window with ten toolbar panes in this order: General, Accounts, Inbox & Triage, Agents & MCP, Keyboard, Appearance, Signatures & Compose, Notifications, Privacy & Security, Advanced.
  Acceptance: Pressing ⌘, twice shows one Settings window whose toolbar lists those ten panes in that order.
- **REQ-SET-02** Every control applies immediately with no Save button and persists to `settings.json` under the key listed in this file.
  Acceptance: Changing Density to Compact updates open windows within one frame, and `settings.json` contains `"appearance": {"density": "compact"}` within 1 s.
- **REQ-SET-03** On first launch, every control shows the default value listed in this file.
  Acceptance: With no `settings.json`, a snapshot test of all ten panes matches the defaults table values (for example undo send 10 s, MCP off, remote content Block).
- **REQ-SET-04** Editing `settings.json` while Riffle runs applies valid changes live; an invalid file shows a banner with the line number and keeps the last valid settings.
  Acceptance: Writing `"theme": "dark"` flips the theme within 1 s; writing a trailing comma shows "settings.json line 12: …" and the theme stays dark.
- **REQ-SET-05** The Settings search field filters controls across all panes and highlights each match.
  Acceptance: Typing "undo" shows matches in Inbox & Triage (Undo history, Undo toast) and in Signatures & Compose (Undo send delay), each highlighted.
- **REQ-SET-06** Each pane's Restore Defaults resets only that pane's controls.
  Acceptance: Changing Density and Undo send delay, then choosing Restore Defaults in Appearance, resets Density to Comfortable and leaves Undo send at its changed value.
- **REQ-SET-07** The Accounts pane edits each account's description, short label, colour, ownership, unified inclusion, sync, default From and OAuth client, and lists send-as addresses read from Gmail.
  Acceptance: For an account with two Gmail aliases, the Send-as table lists both, and changing the colour to Teal updates its sidebar marker immediately.
- **REQ-SET-08** Setting an account's ownership to Client's Workspace turns off that account's agent visibility and enables external-domain send warnings by default.
  Acceptance: After choosing Client's Workspace for Acme, Agents & MCP shows Acme unchecked, and an MCP `list_accounts()` call omits Acme.
- **REQ-SET-09** Inbox & Triage exposes the Done action choice, defaulting to Archive (remove `INBOX`), and the choice changes the Gmail label operation that `E` performs.
  Acceptance: With the default, `E` removes `INBOX` from the thread in Gmail; after switching to the label option, `E` adds `riffle/done` and leaves `INBOX` present.
- **REQ-SET-10** The MCP server is off on first launch; enabling it grants new clients the read-only scope, and no scope that permits sending exists in the UI or the settings schema.
  Acceptance: On a fresh install the MCP socket file does not exist; after enabling, a new client approved with defaults receives an error when it calls `set_labels`; the settings JSON schema has no `send` scope value.
- **REQ-SET-11** Pause all agents stops every MCP tool call from executing until resumed, and the pause is mirrored in the App and Dock menus.
  Acceptance: With Pause on, an MCP `get_thread` call returns a "paused by user" error, and the App menu reads "Resume Agents".
- **REQ-SET-12** Keyboard settings let the person record a new binding for any command, flag duplicates and macOS-reserved combinations, and save only overrides to `keymap.json`.
  Acceptance: Recording ⌘Space for Star shows a conflict marker naming Spotlight, and `keymap.json` contains only the one changed binding.
- **REQ-SET-13** Signatures & Compose lists one row per send-as address with Gmail signature as the default source, and the Gmail signature is refreshed on every sync.
  Acceptance: After changing a signature in Gmail web, the next sync shows the new signature in the row preview and in a new compose from that alias.
- **REQ-SET-14** The undo-send delay defaults to 10 s and offers Off, 5, 10, 20 and 30 s.
  Acceptance: With the default, after Send the "Undo" toast stays for 10 s, and the message is absent from Gmail Sent until the delay ends.
- **REQ-SET-15** Notifications are set per mail class, with Critical defaulting to banner plus sound and Notifications/Feed defaulting to none, and Critical still notifies during quiet hours.
  Acceptance: During quiet hours, a message classified Critical posts a banner with sound, and a class-3 notification email posts nothing.
- **REQ-SET-16** Remote content is blocked by default, and tracking pixels are blocked whenever remote content is blocked.
  Acceptance: Opening a newsletter with a 1 × 1 tracking image on a fresh install makes no network request to the image host (verified with a proxy log).
- **REQ-SET-17** Privacy & Security states that Riffle collects no usage analytics, and crash reports default to Ask and never include mail content or addresses.
  Acceptance: A forced crash with Send crash reports = Always produces a report whose payload contains no `@` characters and no subject strings from the cache.
- **REQ-SET-18** Advanced shows the data folder, settings file, log level, sync concurrency, history page size, per-account quota use and renderer choice, and Debug logging reverts to Info after 24 hours.
  Acceptance: Setting Log level to Debug, then advancing the clock 24 h, shows Info in the pane and in `settings.json`.

## References

- Apple HIG, Settings: https://developer.apple.com/design/human-interface-guidelines/settings
- Mimestream (native Gmail client settings panes): https://mimestream.com
- Superhuman (few settings, strong defaults, undo send): https://superhuman.com
- Gmail API, `users.settings.sendAs` (signatures, aliases): https://developers.google.com/gmail/api/reference/rest/v1/users.settings.sendAs
- Apple, Mail Privacy Protection (contrast for remote-content handling): https://support.apple.com/guide/mail/use-mail-privacy-protection-mlhl03be2866/mac
- Apple, `SMAppService` for login items: https://developer.apple.com/documentation/servicemanagement/smappservice
- Apple, Time Sensitive notifications entitlement: https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.usernotifications.time-sensitive
- HEY Screener (first-time sender gate): https://www.hey.com/features/the-screener/
- Model Context Protocol specification: https://modelcontextprotocol.io/specification
