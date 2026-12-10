Reviewer-session: 2525689a-e941-4927-bf9d-f3262136a8ce
Reviewed: f33128fc10522d73fb019b8eba63c6f2b7036ffe
Previous reviewer: c49959ac-6ba5-4fe1-ba09-70e5f1697374 (review 1, at 74a27a1)

## Method

Re-review 2, against GOAL-BRIEF.md, VISION.md and `decisions.md` (D29–D57 and D70–D99 binding).

**Keys.** `python3 scripts/keymap-check.py docs/spec/09-keyboard-commands.md` returns `KEYMAP-CHECK collisions=0 undeclared_shadows=0 chord_conflicts=0 text_leaks=0 reserved_hits=0 kept_violations=0 RESULT=PASS`. The script has no `--crossref` mode. Instead I resolved 09's default keymap with `--fixture` and checked, by script, every key 10 quotes for a named command against that fixture, on macOS and Windows:
- 16 inline "(`<key>` in 09)" citations;
- the footer hints;
- the states table;
- REQ-WIN-01 to REQ-WIN-23.

Every quoted key matches 09, with one exception, `riffle.compose.close` (new finding below).

**Views** are checked against 03's view list: the Views section, the Critical band rules and REQ-TRI-04 to REQ-TRI-06.

## Findings

- Status: closed — Sidebar views now follow 03 (D36). The Sidebar contents table and REQ-WIN-22 list exactly 03's views in 03's order: Inbox, Important, Other, Other › Notifications, Other › Marketing, Screener, Starred, Snoozed, Muted, Screened Out. They have no Critical, top-level Notifications or Feed row, and they add Searches and per-account label disclosure. REQ-WIN-03 makes the Critical chip scroll to and focus the Critical band, switching to Inbox from a non-inbox view.
- Status: closed — Pane focus is now on `Ctrl-Tab` / `Ctrl-Shift-Tab` (REQ-WIN-21; "Focus and keyboard"). This matches 09's `riffle.focus_next_pane` / `riffle.focus_previous_pane` (fixture: `ctrl-tab@Global`, Windows `f6`). `Tab` in the list is 09's `riffle.next_split`, and REQ-WIN-21's Acceptance now asserts both.
- Status: closed — The empty state follows REQ-TRI-30. REQ-WIN-19 and the States table show the view name, "Nothing here", per-account last-sync lines and unhealthy accounts, plus the next-view pointer with its live go-to key. The Acceptance asserts the per-account sync lines, and `G O` matches 09.
- Status: closed — The toolbar band is 52 pt in every density (D96), so the traffic lights never move. REQ-WIN-01's Acceptance covers Compact, Comfortable and Roomy, centre 26 ± 1 pt, and a runtime density switch. 13's density table agrees: `toolbar.height` is 52 (fixed) in all three.
- Status: closed — `riffle.open_in_window` is bound to `alt-enter` in 09's List context (fixture), and REQ-WIN-10 and "Multiple windows" quote it as 09's key.
- Status: closed — The account filter now has a place in the window. REQ-WIN-23 adds a toolbar token with the colour dot, short label and `×`, beside the view title, and the window title becomes `Inbox · DEV — Riffle`. The Acceptance uses `⌘2` (`riffle.account.n`, `cmd-2@Global` in 09) and covers clearing the filter with `×`.
- Status: open — **New (keys vs 09).** "Compose: window and inline › Full screen" says the in-window compose card is "dismissed with `riffle.compose.close` (`Cmd-W` in 09)". 09 binds `riffle.compose.close` only to `escape`, in the Compose and ComposeText contexts. `Cmd-W` is 09's `window.close` (Global, and Kept as Close window). In full screen the compose card is an overlay inside the main window, not a window, so `⌘W` there would close the main viewer window instead of dismissing the card. Fix: change the key to `Esc` (`riffle.compose.close`, `escape` in 09), and say what `⌘W` does while the card has focus. Either it closes the card, which needs a binding in 09's Compose context, or it closes the window behind it. The Acceptance of REQ-WIN-12 should also cover dismissing the card.

## Verdict
Verdict: CHANGES
