Reviewer-session: bdca3825-81bf-479f-96b2-a5a39ec55ecd
Reviewed: 2aff9548e2dbd8eddd3927269eeb58b28940e373
Prior review: 81759493-72a4-4695-ae2d-e2bd26e4186d at 95a36707062c392939853f8b6abb593edb5c2540 (7 findings, all re-checked below)

Script check on this revision: `python3 scripts/keymap-check.py docs/spec/09-keyboard-commands.md` exits 0 with `RESULT=PASS`, and its output matches the check-summary block exactly. `--fixture` emits the resolved mac/win `riffle` keymap as JSON when given after the path, as its usage line says. I read the script, then seeded three faults by hand to confirm it checks what 09 claims:
- Print rebound to `cmd-w` in Reader gives `kept_violations=8`.
- A bare `b` in ComposeText gives `text_leaks=8`.
- Actual size on Windows `ctrl-shift-0` gives `reserved_hits=2`.

Each of the three made the script report `RESULT=FAIL`.
## Findings
- Status: closed — Key conflicts with 03 are resolved: Mute `shift-m` in both presets (D70), Screener `y`/`n` (D71), Reclassify `shift-c 1`–`4` and `shift-c s` with `c` kept for Compose (D72). Tested by REQ-KEY-20 and REQ-KEY-02.
- Status: closed — Attachment keys: there are now `AttachmentStrip` and `AttachmentLibrary` contexts, and `G F` is the library with `G A` for Agent Drafts (D66, D73). `Space` and `⌘Y` on a chip are declared overrides. Save all moved to `⌥⇧⌘S`, Sidebar on Windows to `Ctrl+Shift+E`, and `⌘Y` has no Windows key. REQ-KEY-03 now names these contexts, and REQ-KEY-28 tests them.
- Status: closed — Text undo: `text.undo` and `text.redo` are bound in ComposeText, SearchText, TextInput and Palette as declared overrides (D77). An undo-send hold is covered too. The prior reviewer's Acceptance is REQ-KEY-25.
- Status: closed — `Esc` and the quote keys: `escape` is in ComposeText. There is a new `QuoteBlock` context with `space`, `delete`, `up` and `escape`, and an `Autocomplete` context. Tested by REQ-KEY-26 and REQ-KEY-27.
- Status: closed — Completeness and fallback: the `Banner` context `r`/`enter` and `shift-r` in Mail (D75), `agents.toggle_pause` `cmd-shift-.` (D79), the `AgentDrafts` keys, and every go-to (D73) are all present. Fallback to the parent context is stated in Model and tested by REQ-KEY-24 (Screener `J`/`E`).
- Status: closed — Windows Actual size is now `ctrl-shift-backspace` (D78). `ctrl-shift-[0-9]` is in the reserved-win block, which the script enforces (seeded `ctrl-shift-0` fails). REQ-KEY-17 states this.
- Status: closed — Kept shortcuts: the `kept-mac` and `kept-win` blocks are resolved in every context with fallback (script check 6; seeded `cmd-w` fails). REQ-KEY-04's Acceptance now requires `kept_violations=0`, and the only declared overrides are `Cmd-Shift-C` in Compose and `Cmd-0`.
- Status: open — The context of the in-place agent-draft editor is undefined, and `Cmd-Enter` could send an unapproved draft (AgentDrafts rows, REQ-KEY-29, 05 REQ-CMP-35, decisions.md D34).
  - `I` "edits the draft in place, where it stays local and pending", but no context in the table covers that editor.
  - If it reuses the composer, focus is in `ComposeText`, whose parent `Compose` binds `cmd-enter` to `riffle.send`. That would send an agent draft that was never Approved and never became a provider draft. It breaks D34 and REQ-CMP-35 ("`Cmd-Enter` there does nothing").
  - The table notes only cover the queue list. Fix: name the editor's context. For example, an `AgentDraftEdit` text context whose parent is `AgentDrafts` rather than `Compose`, with no Send binding reachable. Add Acceptance: press `I`, type, then `Cmd-Enter`; nothing is sent and the draft stays pending in the queue.
- Status: open — REQ-KEY-32's Acceptance cannot be run as written. It says a test "extracts every backticked key from `docs/spec/*.md` … and finds each one in the binding table *with the same command*".
  - Prose in other files does not tie a backticked key to a command, so no automated test can know which command it means.
  - Backticks there also enclose many tokens that are not keys: `-- `, `> `, `cid:`, header names.
  - Fix: either make the other files machine-readable (a key in prose written next to its command name, which the D29 change list already moves toward), or restate the Acceptance as a script check the file can define. For example, every backticked token that parses as a GPUI keystroke in another spec file must appear somewhere in the binding table or in the *Changes other files must make* list. Then add that check to `keymap-check.py`, or name the reviewer checklist that replaces it.
## Verdict
Verdict: CHANGES
