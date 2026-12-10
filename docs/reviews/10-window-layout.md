Reviewer-session: c49959ac-6ba5-4fe1-ba09-70e5f1697374
Reviewed: 74a27a1bbbbc33e35ad04638757805b034f574bd
## Findings
- Status: open — The sidebar view model contradicts 03 (Anatomy diagram, REQ-WIN-03, the States table). 03 defines these views: Inbox (unified: the Critical band, then Important), Important, Other with Notifications and Marketing as sub-views, Screener, Starred, Snoozed, Muted and Screened Out. 03's decisions table also rejects a separate Critical tab ("a tab can be ignored") and rejects Notifications and Marketing as top-level views. 10 instead draws Critical, Notifications and a "Feed" view as top-level sidebar rows, has no Inbox, Marketing, Muted or Screened Out, and REQ-WIN-03 has the Critical chip open "the Critical view". Fix in 10:
  - redraw the sidebar to 03's views (Feed becomes Marketing, under Other);
  - make the Critical chip scroll to or focus the Critical band in Inbox;
  - add the missing rows: Muted, Screened Out, the "Searches" section from 07, and the per-account label/folder disclosure.

  If Patrick prefers a separate Critical view, the change belongs in 03 and in `decisions.md`, not in 10 alone.
- Status: open — REQ-WIN-21 and the "Focus and keyboard" section bind `Tab`/`⇧Tab` to pane focus. 09 (the authoritative keymap) binds `Tab`/`Shift-Tab` to the next/previous split (Important ↔ Other) in the List context and `Ctrl-Tab` to pane focus, and its conflict table keeps `Tab` for Full Keyboard Access traversal. Change 10 to `⌃Tab`/`⌃⇧Tab`, and rewrite REQ-WIN-21's Acceptance to use `⌃Tab`.
- Status: open — REQ-WIN-19 and the inbox-zero and empty-view states conflict with REQ-TRI-30. 03 requires the view name, "Nothing here", the last sync time for each account in view, and any unhealthy account. 10 shows "All clear", the time the view was emptied, and a pointer to the next view, and drops the per-account sync times that "fail visibly" depends on. Settle on one empty state. Recommended: change 10 to keep 03's content and add the next-view pointer, then change REQ-WIN-19's Acceptance to assert the per-account sync lines.
- Status: open — The toolbar height clashes with density. REQ-WIN-01 and the chrome section fix a 52 pt band with `traffic_light_position` (18, 18). APP's density table sets `toolbar.height` to 44 pt in Compact. GPUI takes `traffic_light_position` from `WindowOptions` when the window is created, and the spec gives no way to move it when density changes at runtime. Do one of these:
  - keep the toolbar at 52 pt in every density, and change the 13 density table to match;
  - or specify how the traffic lights are repositioned live (or that windows are recreated), and add Compact to REQ-WIN-01's Acceptance (centre at 22 ± 1 pt).
- Status: open — `⌥⏎` (Open Thread in New Window, REQ-WIN-10) and `⇧⌘O` both appear in 10 and 11, but `⌥⏎` is not in 09's tables, and 09's REQ-KEY-02 says the default keymap binds exactly 09's keys. Add `riffle.open_in_window` with `Opt-Enter` to 09 (the file to change is 09).
- Status: open — The account filter has no place in the window. REQ-TRI-03 requires the active account filter to be "shown in the toolbar", but 10's toolbar anatomy, list segment and window title (`<View> — Riffle`) never show which account filter is active. Add the filter's position and appearance to the list segment (for example a "DEV ×" token beside the view title) and to the window title, and add a REQ with an Acceptance line: with `⌘2` applied, the toolbar shows the second account's short label, and clicking × clears the filter.
## Verdict
Verdict: CHANGES
