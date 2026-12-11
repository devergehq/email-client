Reviewer-session: 3a2ac403-f693-4ba6-a4b0-2d6b0d8dd624
Reviewed: c5bbb537014628c30fd78aeb3e82cacb1c500a5b
Previous reviewer: 2525689a-e941-4927-bf9d-f3262136a8ce (review 2, at f33128f); c49959ac-6ba5-4fe1-ba09-70e5f1697374 (review 1, at 74a27a1)

## Method

Re-review 2, against GOAL-BRIEF.md, VISION.md and `decisions.md` (D29, D36, D70–D79 and D90 binding).

**Keys.**
- `python3 scripts/keymap-check.py docs/spec/09-keyboard-commands.md` returns `RESULT=PASS`, with collisions, shadows, chord conflicts, text leaks, reserved hits and kept violations all 0.
- The script has no `--crossref` mode. I wrote my own: it resolves 09's default keymap (`--fixture`) and compares every ⌘-shortcut and Key cell in every 11 table row that names a 09 command. The output was `CROSSREF checked=156 mismatches=7`. All 7 are artefacts of my parser, from rows that carry several commands ("Reply / Reply All / Forward", "From sender ▸ …") and from tokenising `⌘,` and `⌥⌘/`. By hand, each of the 7 matches 09.
- I checked the Windows mapping table row by row against 09's Windows fixture: Ctrl+Shift+E, F11, Ctrl+Enter, Ctrl+Shift+D, Ctrl+U, Ctrl+E, Ctrl+Shift+Backspace, Ctrl+PageDown/Up, Ctrl+Shift+N, F9, F6/Shift+F6, Alt+←/→ and Ctrl+Home/End. All match.
- REQ-MNU-14 and REQ-MNU-15 match 09.
- The only key 11 shows that 09 does not have is `system` Page Setup ⇧⌘P (new finding below).

**Views** in Go and Message use 03's names: Inbox, Other, Notifications, Marketing, Screener, Starred, Snoozed, Muted and Screened Out. There is no Critical or Feed item.

## Re-review 3

I checked each review-2 open finding against the spec at this commit. `python3 scripts/keymap-check.py docs/spec/09-keyboard-commands.md --crossref` returns `CROSSREF ids=173 unknown_ids=0 registry=36 registry_errors=0 menu_rows=201 menu_keys=174 menu_mismatch=0 RESULT=PASS`. A spec-wide grep finds no stale `riffle.view.footer`, `dark_html_toggle`, `label`/`triage`/`draft` scope, "accent colour" Critical count, or ⌘W card dismissal. I found no new defects.

## Findings

- Status: closed — Account and view shortcuts now follow D23 / D74. Go shows All Accounts `⌘0` (`cmd-0`) and Account ▸ `⌘1`–`⌘9` (`riffle.account.n`), views are on `G` chords only, and Window › Message Viewer has no key. 02's REQ-PRV-27 now reads `⌘1`–`⌘9` (D23).
- Status: closed — The Go chords and Screener keys match 09 exactly (crossref):
  - `G I`/`G O`/`G N`/`G P`/`G Y`/`G S`/`G Z`/`G M`/`G D`/`G T`/`G Q`/`G E`/`G A`/`G F`/`G L`, and `W` Possibly Critical (D73);
  - Screener `Y`/`N` (D71);
  - Classify `⇧C 1`–`4` and `⇧C S` (D72);
  - Mute `⇧M` (D70).
- Status: closed — The system collisions are gone:
  - Agent Drafts Review shows `G A` (D79), and `⌥⌘D` is unbound.
  - Expand and Collapse All are `;` / `:`, and `⌥⌘→` / `⌥⌘←` are Next / Previous Account (09).
  - Go to Label is `G L` only, and `⇧⌘L` appears only on Send Later.
  - keymap-check reports `reserved_hits=0`.
- Status: closed — All 21 ⌘ shortcuts flagged in review 1 are now 09 bindings for the same commands, confirmed by the crossref against the fixture. Jump to Selection (`⌘J`) is removed. REQ-MNU-02 and REQ-KEY-02 can now both pass.
- Status: closed — Compose commands now have menus:
  - The Format menu holds Bold `⌘B`, Italic `⌘I`, Insert Link `⇧⌘K`, Quote Level, Plain Text Only `⇧⌘T` and Show HTML Preview `⌥⌘P`.
  - Message holds Send and Done `⇧⌘⏎`, Choose From `⇧⌘M`, Show Cc `⇧⌘C` and Show Bcc `⇧⌘B`.
  - REQ-MNU-01 lists ten menus, REQ-MNU-22 covers both menus, and the departure from the brief's list is recorded as D90.
- Status: closed — The Windows mapping defers to 09. "KEY's table is authoritative for every row" and 11 adds no exceptions of its own. No `Ctrl+Alt` or `Win+` shortcut remains, and `F10` is unused. REQ-MNU-15's Acceptance is `Ctrl+U`. Sidebar is `Ctrl+Shift+E` (D78), and Sync All is `F9`, which is in 09's Windows fixture.
- Status: closed — The Edit menu lists only what Riffle implements (REQ-MNU-20). Spelling runs through `riffle-platform`'s `NSSpellChecker` / `ISpellChecker` trait, with Acceptance "teh" → "the". AppKit's Dictation and Emoji items are suppressed. Edit › Delete has no key equivalent: `⌫` is 09's List-context `riffle.trash` only.
- Status: closed — Re-review 3: 14 REQ-PLT-04's Acceptance now rebinds Reply ⌘R → ⌘⇧Y, which changes the key equivalent. Rebinding Done `E` → `D` "changes only the hint text drawn on the Message → Done item and never registers a key equivalent (REQ-MNU-19)". It now agrees with REQ-MNU-19. Original finding follows. — 14's REQ-PLT-04 Acceptance read "Rebinding 'Done' in the keymap file changes the Message → Done menu item's key equivalent to the new key". That contradicts REQ-MNU-19, under which single keys are never registered as key equivalents, so the Acceptance cannot pass. 11 records the needed change under Cross-file dependencies, but 14 has not been edited. Still missing: change REQ-PLT-04's Acceptance either to assert that the drawn hint changes and no key equivalent is registered, or to use a ⌘ binding such as Reply → `⌥⌘R`.
- Status: closed — Dynamic menu state is specified ("Dynamic menu state" section; REQ-MNU-18):
  - `cx.set_menus` rebuilds on each driver change, coalesced per frame;
  - checks are set through `riffle-platform` by walking `NSApp.mainMenu`, with a visible "✓ " fallback that CI forbids;
  - the Acceptance covers Reader ▸ Below, "Undo Star" and "Unstar".
- Status: closed — Go and Message use 03's views (D36):
  - Go has Inbox, Other, Notifications, Marketing, Screener, Starred, Snoozed, Muted and Screened Out, with no Feed or Critical item;
  - "Send to Feed" is gone, and Screener ▸ Allow Sender asks for 03's class;
  - Mailbox › Mark All in View Done excludes the Critical band unless ticked (REQ-MNU-21, matching REQ-TRI-27).
- Status: closed — The Acceptance lines are corrected:
  - REQ-MNU-03 is now table-driven over every condition term and item-specific condition.
  - REQ-MNU-16 groups the overlay by REQ-KEY-14's categories. Its ten headings match 09's overlay text (line 490).
- Status: closed — Re-review 3: 09's `kept-mac` block now has `cmd-shift-p` Page Setup (unbound), and it is absent from `kept-win`. 11 line 82 cites it with "no Windows key", and the Windows table (line 447) says `Ctrl+Shift+P` is `riffle.compose.preview`. REQ-MNU-02 can pass, and keymap-check `--crossref` returns `menu_mismatch=0 RESULT=PASS`. Original finding follows. — File › Page Setup… shows `⇧⌘P` with the note "09 keeps `Cmd-Shift-P` for this item". 09 has no `cmd-shift-p` row: not in the binding table, and not in the Kept list (`kept-mac` block, 25 rows). So the shortcut is a key that 11 assigns itself, which breaks "This file assigns no keys". REQ-MNU-02's test also fails on this item, because the shortcut is neither 09's resolved binding nor a 09 Kept shortcut. On Windows the mechanical mapping would give `Ctrl+Shift+P`, which is 09's `riffle.compose.preview`. Fix one of two ways:
  - add `cmd-shift-p` (Page Setup, unbound) to 09's Kept list, with a Windows rule, then rerun keymap-check;
  - or drop the shortcut from Page Setup in 11.

## Verdict
Verdict: PASS
