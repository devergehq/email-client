Reviewer-session: 3a2ac403-f693-4ba6-a4b0-2d6b0d8dd624
Reviewed: c5bbb537014628c30fd78aeb3e82cacb1c500a5b
Previous reviewer: 2525689a-e941-4927-bf9d-f3262136a8ce (review 2, at f33128f); c49959ac-6ba5-4fe1-ba09-70e5f1697374 (review 1, at 74a27a1)

## Method

Re-review 2, against GOAL-BRIEF.md, VISION.md and `decisions.md` (D35, D36, D37, D56, D80 and D91–D99 binding).

**Keys.** keymap-check on 09 returns `RESULT=PASS`, with every counter at 0. The keys 12 quotes are `Cmd-,` (`riffle.settings`) and `Cmd-1`…`Cmd-9` (`riffle.account.n`), and both match 09's fixture. The Keyboard pane uses 09's names: `keyboard.preset`, presets `riffle` / `superhuman`, and a chord window of 1,500 ms.

**Limits (D56).** I checked the Agents & MCP pane line by line against 08, and it mirrors 08:
- Scopes: REQ-AGT-06's nine `read:*` / `write:*` names, with defaults `read:meta`, `read:body` and `read:headers`.
- Write budget: REQ-AGT-17's 60 write calls per minute and 600 changes per hour, `-32011` `rate_limited`.
- Read limits: 120 calls per minute and 2,000 bodies per hour, `-32012` `read_rate_limited`.
- Batch cap: 1–100, default 50 (REQ-AGT-14).
- Inbox-agent scopes: REQ-AGT-28.

**Pause.** Pause refuses writes only: `-32010` `agents_paused`, with reads, resources, subscriptions and events continuing, and the inbox agent making no model requests. REQ-SET-11 matches 08's REQ-AGT-35 and D80.

**Views.** The view and class names are 03's: the line 5 vocabulary, Inbox & Triage › Views, View at launch = Inbox, and the Notifications rows.

## Re-review 3

I checked each review-2 open finding against the spec at this commit. `python3 scripts/keymap-check.py docs/spec/09-keyboard-commands.md --crossref` returns `CROSSREF ids=173 unknown_ids=0 registry=36 registry_errors=0 menu_rows=201 menu_keys=174 menu_mismatch=0 RESULT=PASS`. A spec-wide grep finds no stale `riffle.view.footer`, `dark_html_toggle`, `label`/`triage`/`draft` scope, "accent colour" Critical count, or ⌘W card dismissal. I found no new defects.

## Findings

- Status: closed — The Screener scope is resolved by D35, which supersedes D2 and D53:
  - it is defined on the Ownership values: on for Mine, off for "I administer this Workspace" and "Client's Workspace";
  - 03 carries it in REQ-TRI-16;
  - 12 carries it in REQ-SET-19, whose Acceptance covers a Client's Workspace sender landing in Important or Other, a Mine sender landing in the Screener, and a GitHub pack bypass;
  - the bypass is REQ-TRI-35, and the help text says so.
- Status: closed — Pane vocabulary is 03's (D36):
  - Views in the sidebar lists Inbox … Screened Out with no Critical or Feed row.
  - View at launch defaults to Inbox (REQ-TRI-01).
  - Notifications has exactly one row per 03 class: Critical, Important, Notifications, Marketing (REQ-SET-15). Its Acceptance asserts there is no "Other mail" or "Feed" row.
- Status: closed — Re-review 3: 15 REQ-SEC-19 now uses 08 REQ-AGT-06's nine `read:*`/`write:*` names (D56), with defaults `read:meta`/`read:body`/`read:headers` and every `write:*` off. Its Acceptance (default-scope client calling `set_labels` gets `-32003` `scope_not_granted`) is the "client without `write:labels`" case. A grep of the spec finds no `label`/`triage`/`draft` scope wording. Original finding follows. — The Agents & MCP pane itself is now fixed:
  - clients are made by a human, the token is shown once, and Regenerate is the only token action (REQ-SET-10);
  - the scopes are 08's nine;
  - the limits are 08's (REQ-SET-25);
  - Loopback HTTP is a toggle with a port (REQ-AGT-04).

  The finding also required 15's REQ-SEC-19 to change to 08's scope names, and that has not happened. REQ-SEC-19 still reads "gets read-only scope unless the user grants `label`, `triage` or `draft` scope", which contradicts REQ-AGT-06 and this pane. 12 lists the change under Cross-file dependencies, but 15 is unedited. Still missing: REQ-SEC-19's statement should use `write:labels`, `write:triage` and `write:drafts`, and its Acceptance should say "a client without `write:labels`".
- Status: closed — The Agents & MCP pane has an Inbox agent section (REQ-SET-20) with:
  - enable (off);
  - the Ollama, LM Studio, llama.cpp, Custom and cloud presets with 08's URLs;
  - Model and Test connection;
  - an API key kept out of `settings.json`;
  - per-account ticks for a cloud endpoint, none ticked by default, with a confirmation naming the provider and a consent gate;
  - REQ-AGT-28's scopes, the 0.8 confidence threshold and the Low Power / battery-below-20 % pause.

  The Acceptance matches the review's proxy-log test.
- Status: closed — The Keyboard pane follows 09: presets Riffle / Superhuman, key `keyboard.preset` (09 line 496 uses the same name), and a 1500 ms default. The slider range is 1000–2500 ms (D98). 09's change list still says "500–2000 ms unchanged", but D98 records the decision and 12 asks 09 to restate it, so 12 is not the file in error.
- Status: closed — Privacy & Security is fixed:
  - the contacts option is replaced by "people I have written to", from Sent, with no contacts scope;
  - a remote-content exceptions table with remove buttons is added (REQ-SEC-09);
  - a read-receipt toggle is added, default off (REQ-SEC-11);
  - Send crash reports defaults to off (D95, REQ-SEC-27);
  - REQ-SET-17 and REQ-SET-22's Acceptance assert these defaults.
- Status: closed — The missing controls are added:
  - menu bar extra `general.menu_bar_extra` (REQ-PLT-09, D25);
  - attachment cache, 5 GB (REQ-ATT-03);
  - account position by drag (REQ-PRV-26, REQ-PRV-27);
  - hand-added aliases for Graph and IMAP (REQ-PRV-25, REQ-CMP-16; REQ-SET-07).

  Graph equivalents are given in Accounts › Status (delta links) and in Advanced: sync page size (`Prefer: odata.maxpagesize`) and provider limits (HTTP 429 and `Retry-After`) (REQ-SET-18).
- Status: closed — The undo toast defaults to 5 s (options 5/8/10) and Undo history is 50–500, default 50 (REQ-SET-24, matching REQ-TRI-25 and REQ-TRI-26).
- Status: closed — Polling and the notification prompt are fixed:
  - Polling runs at the chosen interval whether the window is shown, hidden or closed (D94). The help text warns about intervals of 2 min and longer.
  - The permission prompt appears once, after the first account connects (D93). 14's REQ-PLT-07 is aligned: it requests at the end of onboarding.
  - REQ-SET-21's Acceptance asserts a Critical banner within 60 s while Riffle is hidden.
- Status: closed — The Snippet lines control is removed (Decisions: "Snippet lines — fixed by density"). 13's density table fixes them at 0, 1 and 2 per density, and every height scales with the text-size factor (D99).
- Status: closed — Re-review 3: 12 Keyboard › Show shortcut bar (REQ-SET-03) now names command `riffle.view.shortcut_bar`, key per 09 (`cmd-alt-/`, Global). That matches 10 and 11. The setting key `view.footer` stays, as 09's change list records. No `riffle.view.footer` remains in the spec. Original finding follows. — Keyboard › Show shortcut bar says it "mirrors View › Show Shortcut Bar, command `riffle.view.footer`". 09 has no `riffle.view.footer`. 09's command, the one 10 and 11 use, is `riffle.view.shortcut_bar` (`cmd-alt-/`). REQ-SET-03's snapshot and the palette test would therefore look for a command that does not exist, and the setting and the menu would not be bound to the same action. Fix: name the command `riffle.view.shortcut_bar`, and optionally rename the key to `view.shortcut_bar` for consistency.

## Verdict
Verdict: PASS
