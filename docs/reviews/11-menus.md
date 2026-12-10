Reviewer-session: c49959ac-6ba5-4fe1-ba09-70e5f1697374
Reviewed: 74a27a1bbbbc33e35ad04638757805b034f574bd
## Findings
- Status: open — The account and view number shortcuts contradict the decision log and 09 (the Go table, Window › Message Viewer, and the "Go shortcuts" decision). `decisions.md` D23 and 09's D4 / REQ-KEY-23 set `⌘0` to unified and `⌘1`–`⌘9` to account N, and 09 rejects `⌃1`–`⌃9` because they map to Spaces. 11 assigns `⌘1`–`⌘9` to views, `⌃1`–`⌃9` and `⌃0` to accounts, and `⌘0` to Message Viewer. 02's REQ-PRV-27 adds a third scheme, `G 1`–`G 9`. Change 11 to follow D23: accounts on `⌘0`–`⌘9`, views on `G` chords only (or on an unreserved combination recorded in 09), and Message Viewer with no `⌘0`. Separately, 02's REQ-PRV-27 must change to `⌘1`–`⌘9`.
- Status: open — The Go menu chords and the Screener keys disagree with 09 and 03. 09 has `G E` for Done (archived) and `G N` for Screener. 11 has `G E` for Screener and `G N` for Notifications, and adds `G C`, `G F`, `G M` and `G Z`, none of which are in 09. For Screener actions, 11 uses `Y` / `X` / `⇧F`. 09 uses `Y` / `B`, and `X` is already Select thread in 09's List context. 03 uses `Y` / `N`. 11 also adds `⇧C` (Mark as Critical), which 09 does not have and 03 does not use (03 reclassifies with `C` plus a digit, which collides with `C` for New Message). Change 11 so every single key and chord matches 09 exactly. Raise the `C` collision and the Screener keys against 03 and 09 so one set is chosen; 09 is the file that decides.
- Status: open — Some ⌘ shortcuts collide with system shortcuts or with 09:
  - **`⌥⌘D` (Window › Agent Drafts Review)** is macOS "Turn Dock hiding on/off". 09's conflict table lists it as never bound.
  - **`⌥⌘→` / `⌥⌘←` (Expand / Collapse All Messages)** are already 09's next/previous account.
  - **`⇧⌘L` (Go to Label or View)** is 09's Send Later in compose. Menu key equivalents fire whatever has focus, so this one is ambiguous inside a composer.

  Rebind these in 11, then run the 09 conflict check (REQ-KEY-03, REQ-KEY-04) over the menu shortcuts.
- Status: open — Many ⌘ shortcuts in 11 exist nowhere in 09: `⌥⌘S`, `⇧⌘U`, `⇧⌘J`, `⌘⌫`, `⌥⌘I`, `⇧⌘H`, `⌥⇧⌘D`, `⌘[`, `⌘]`, `⌥⌘N`, `⇧⌘S`, `⌘Y`, `⌘/`, `⌥⌘/`, `⌥⌘A`, `⌥⌘Y`, `⌥⌘G`, `⌥⌘L`, `⌥⇧⌘C`, `⌥⌘W` and `⌘J`. REQ-KEY-02 ("binds exactly the keys in this file's tables") and REQ-MNU-02 ("present with the listed ⌘ shortcut") therefore cannot both pass. Add every one of these bindings to 09's tables, with the macOS conflict check (09 is the file to change), or remove them from 11.
- Status: open — Compose commands are missing from the menu bar, which breaks 11's own rule that "every command is in a menu". These 09/05 commands have no menu item: Send and Done (`⇧⌘⏎`), Choose From (`⇧⌘M`), Show Cc (`⇧⌘C`), Show Bcc (`⇧⌘B`), Toggle HTML Preview (`⌥⌘P`, REQ-CMP-18), Plain Text Only, Bold (`⌘B`), Italic (`⌘I`) and Insert Link (`⇧⌘K`). Add a Format menu (Apple Mail convention: between Message and Window, holding Bold, Italic, Link, Quote Level and Plain Text Only), and add Send and Done, Choose From, Cc and Bcc to Message. Update REQ-MNU-01's menu list and its Acceptance to match, and record the departure from the brief's nine-menu list in Decisions.
- Status: open — The Windows mapping contradicts 09's Windows rules. 09 forbids every `Ctrl+Alt` default (AltGr) and every `Win+` combination. 11 maps `⌥⌘` to `Ctrl+Alt`, maps `⌃⌘` to `Ctrl+Win`, and REQ-MNU-15's Acceptance expects "Raw Source Ctrl+Alt+U" where 09 has `Ctrl+U`. The exception rows also disagree:
  - sidebar: `Ctrl+Shift+B` in 11, `Ctrl+Shift+S` in 09;
  - Sync All: `F9` in 11, nothing in 09, so the mechanical `Ctrl+Shift+N`;
  - `F10`: 11 opens the menu with it, 09 lists it as never bound.

  Change 11 so its Windows mapping defers to 09's exception table, fix REQ-MNU-15's Acceptance to `Ctrl+U`, and add `F9` and the `F10` menu-key rule to 09 if they are kept.
- Status: open — The Edit menu assumes AppKit text-system features that GPUI does not have. 14's capability table says GPUI has no native text view, so spell check, autocorrect and the Services menu are not free, and only spell check is planned (via `NSSpellChecker`). 11 still lists Spelling and Grammar (including Check Grammar), Substitutions, Transformations, Speech, AutoFill and Start Dictation as working "system" submenus. In 11, either:
  - remove the ones Riffle will not implement;
  - or name the `riffle-platform` mechanism for each one and add a REQ with an Acceptance line (for example, Check Spelling While Typing underlines "teh" in the compose body).

  Edit › Delete is also bound to a bare `⌫`, a single key, which contradicts 11's own decision that single keys are never NSMenu key equivalents. Dispatch it through the keymap's List context only.
- Status: open — 14's REQ-PLT-04 Acceptance contradicts 11. It expects rebinding Done to `D` to change "the Message → Done menu item's key equivalent to `D`". 11 decides that single keys are never registered as key equivalents, and that they are drawn only when an item has no ⌘ shortcut. Change 14's Acceptance to use a ⌘ binding (for example, rebinding Reply to `⌥⌘R`), or make it assert that the drawn hint changes and no key equivalent is registered.
- Status: open — Dynamic menu state is unspecified. These items need their titles or check states to change at runtime:
  - "Undo *<action>*";
  - Show/Hide Sidebar and Show/Hide Shortcut Bar;
  - Star/Unstar and Pause/Resume Agents;
  - the radio groups Reader ▸, Density ▸ and Appearance ▸.

  The Limitations section covers rebuilding only when accounts change, and says nothing about whether GPUI menu items can show a checkmark. Add a limitation with its mitigation (rebuild `set_menus` on each relevant state change, and how radio state is drawn if GPUI has no checked-item support), plus a REQ whose Acceptance reads: after View › Reader › Below, reopening the menu shows the check on Below, and Edit shows "Undo Star" after `S`.
- Status: open — The Go and Message menus use views that do not exist in 03. Go lists Critical, Notifications and Feed as views, and Message has Screener ▸ "Send to Feed". 03 defines Inbox (the Critical band plus Important), Other › Notifications / Marketing, Screener, Starred, Snoozed, Muted and Screened Out, and has no "Feed". Align Go with 03's views (add Inbox, Marketing, Muted and Screened Out; drop Feed), rename "Send to Feed" to 03's screen-in class choice, and make Mailbox › Done All in View exclude the Critical band unless included, as REQ-TRI-27 requires.
- Status: open — Some Acceptance lines are too narrow, or conflict with 09:
  - REQ-MNU-03 checks four items, but its statement covers every "Enabled when" rule. Make its Acceptance a table-driven test that sets up each condition term (*selection*, *single*, *compose*, *reader*, *online*) and asserts the enabled state of every row in 11.
  - REQ-MNU-16 expects the overlay's section headings to be the nine menu names, while 09 says the overlay is grouped as 09's tables (Navigation, Triage, Compose, …). Choose one grouping and change the other file.
## Verdict
Verdict: CHANGES
