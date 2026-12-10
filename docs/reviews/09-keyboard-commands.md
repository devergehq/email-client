Reviewer-session: 81759493-72a4-4695-ae2d-e2bd26e4186d
Reviewed: 95a36707062c392939853f8b6abb593edb5c2540
## Findings
- Status: open — Three key conflicts with `03-inbox-triage.md` (Triage table, preset table).
  - Mute: 03 binds `Shift-M` (action table, REQ-TRI-23, references). 09 binds `M` in the `riffle` preset and `Shift-M` only in `superhuman`.
  - Screen out: 03 uses `N` in Screener (REQ-TRI-19), and 09 uses `B`.
  - Reclassify: 03 uses `C` then `1`–`4` (REQ-TRI-15), and 09 has no reclassify command at all while binding `C` to Compose.

  Pick one binding for each action, and record it in 09's tables and in 03. Add a reclassify command with a key that does not collide with Compose; the 03 review asks for the same. REQ-KEY-02's fixture is meaningless while the two files disagree.
- Status: open — Attachment keys clash with 09, and 09 has no context for them. `06-attachments.md` states its keys are "confirmed in 09", but 09 does not contain them:
  - `G A` is the attachment library in 06 and the Agent Drafts queue in 09 (and in CMP). That is the same chord in the same contexts.
  - `V` switches library layout in 06 and is Move in 09's List context.
  - The strip uses `Space` (preview), `Enter`, `⌘S`, `⇧⌘S` and `⌘Y`. `Space` in Reader is already Page Down in 09.

  Add `AttachmentStrip` and `AttachmentLibrary` contexts with these bindings, and give one of the two views a different chord. Check the Windows side as well:
  - `⇧⌘S` maps to `Ctrl+Shift+S`, which 09 already gives to Show/hide sidebar.
  - `⌘Y` maps to `Ctrl+Y`, which is Redo on Windows.

  Extend REQ-KEY-03's test to the new contexts.
- Status: open — `Cmd-Z` and `Cmd-Shift-Z` break text undo (Triage table, Context model). Both are bound only in `Global` to `riffle.undo` / `riffle.redo`. `TextInput` declares no binding for them, so under "innermost context wins, else Global", `Cmd-Z` in the compose body or the search box reverses a triage action instead of the last typing.
  - Bind `Cmd-Z` and `Cmd-Shift-Z` in `TextInput` to text undo and redo.
  - Define what `Cmd-Z` does in a text field during an undo-send hold.
  - Add Acceptance: type in a reply, archive another thread with the mouse, refocus the body and press `Cmd-Z`; the typing is undone and the thread stays archived.
- Status: open — `Esc` and the quote keys are missing from the compose text context (Compose table, REQ-CMP-04, REQ-CMP-20). `Esc` (close inline composer) is bound only in `Compose`, which by definition excludes text fields. REQ-CMP-04's Acceptance presses `Esc` while typing in the body, so it cannot pass. REQ-CMP-20's `Space` (expand quote) and `Delete` (remove focused quote) appear nowhere in 09. Bind `Esc` in `TextInput (compose)` for inline drafts, and add a quote-block focus context with `Space` and `Delete`.
- Status: open — The shortcut map is not complete (brief: full shortcut map; REQ-KEY-01, REQ-KEY-02). Actions defined elsewhere have no key or context here:
  - `R` re-auth on the account banner (REQ-PRV-10), which collides with Reply unless a banner context is defined.
  - The "Pause all agents" shortcut (REQ-SEC-24).
  - Approve, Edit and Discard in the Agent Drafts queue (REQ-CMP-35).
  - Go-to destinations for Inbox (unified), the Notifications and Marketing sub-views, Snoozed, Muted (03 Views), Outbox (REQ-CMP-31) and the attachment library.
  - Navigation inside the Screener context: `J`, `K`, `Enter` and `E` are not listed for it.

  Add these, and state explicitly whether an unbound key in an inner context (Screener, Reader) falls back to its parent (List, Global). The model table implies it but never says so.
- Status: open — The Windows Actual size key is taken by the system (Windows mapping table). `Ctrl+Shift+0` is consumed on systems with more than one input language, where it is the default keyboard-layout hotkey; this is the known reason Excel's Unhide Columns shortcut fails. Choose a different Windows binding, and add a Windows-reserved list, which already exists in prose under "Never bound on Windows", to the REQ-KEY-17 test.
- Status: open — REQ-KEY-04's Acceptance does not test the "Kept" shortcuts. It checks bindings only against rows marked Reserved or Never bound. The "Kept" rows (`Cmd-H`, `Cmd-Opt-H`, `Cmd-M`, `Cmd-Q`, `Cmd-W`, `Cmd-,`, `Cmd-Shift-/`, `Cmd-C/V/X`) could be rebound to other commands by a default and the test would still pass. That leaves Context goal 2 ("never steal a system shortcut") untested. Extend the Acceptance line: every Kept shortcut resolves to its standard command in every context, apart from the overrides listed in the table (`Cmd-Shift-C` in Compose, `Cmd-0`).
## Verdict
Verdict: CHANGES
