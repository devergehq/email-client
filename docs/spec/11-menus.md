# 11 — Menus (MNU)

Status: revised after review 1, 2026-12-10. Prefix `MNU`. Related: `09-keyboard-commands.md` (KEY, which owns every key binding, D29), `03-inbox-triage.md` (TRI, which owns every view and class name, D36), `10-window-layout.md` (WIN), `12-settings.md` (SET), `14-platform-architecture.md` (PLT). Design frames: `Menu Bar — App, File, Edit, View`, `Menu Bar — Go, Message, Mailbox, Window, Help`, `Context Menus — Message Row`.

## Context

A native Mac app is judged first by its menu bar. Apple Mail sets the conventions Mac users' fingers already know: ⌘R Reply, ⇧⌘R Reply All, ⇧⌘N Get New Mail, ⌥⌘U Raw Source. Mimestream is the reference for keeping those conventions in a Gmail client. Superhuman and Gmail add single-key triage (`E`, `S`, `J/K`, `G I`), which VISION.md makes Riffle's primary input.

Riffle's menus do two jobs:

1. **Discoverability.** Every command is in a menu, with its shortcut shown, so the menu bar plus Help › Search teaches the app.
2. **One command registry.** Each menu item is a GPUI `Action` named by its 09 command (`riffle.done`), the same action the keymap, command palette, footer hints and context menus invoke. A command cannot exist in one surface and not the others.

### Where the shortcuts come from

**This file assigns no keys.** Every ⌘ shortcut and every single key or chord below is copied from 09's tables for the named command, or from 09's macOS conflict table where 09 keeps a system shortcut ("Kept", for example `Cmd-C`, `Cmd-H`, `Cmd-Shift-/`). Menus read the live keymap at run time (REQ-MNU-05), so a user override or the `superhuman` preset changes what the menus show.

A command marked † is **not yet in 09's tables**. It has a name so the palette and menus can carry it, but **no key** until 09 adds one; each † command is listed under Cross-file dependencies for 09.

### Columns

- **Command** is the 09 command name (or `system` for an AppKit-provided item).
- **⌘ shortcut** is the modifier shortcut 09 gives the command. It is registered as the NSMenuItem key equivalent and works even while a text field has focus. When 09 gives a command two modifier bindings, the menu shows the first in 09's table order and the second still works.
- **Key** is the single key or chord 09 gives the command (default `riffle` preset). It is never registered as a key equivalent (Decisions), works only in 09's List, Reader and Screener contexts, and is drawn in the menu item only when the item has no ⌘ shortcut.

A blank cell means 09 has no binding. Every command can still be reached from the command palette. "Enabled when" uses these condition terms:

| Term | Meaning |
|---|---|
| *selection* | One or more threads selected in the list, or a thread open in the reader |
| *single* | Exactly one thread selected or open |
| *compose* | A compose window or inline composer has focus |
| *reader* | A message is displayed |
| *online* | At least one account is reachable |

Compose-only items (Send, Attach, the Format menu) are disabled outside compose rather than hidden, so the menu's shape stays stable (Apple HIG). Items for features not yet shipped (Snooze, Snoozed, Send Later, Redirect) are **hidden**, not disabled, until the feature ships.

## App menu (Riffle)

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| About Riffle | `riffle.about` † | | | always |
| Check for Updates… | `riffle.check_updates` † | | | always |
| — | | | | |
| Settings… | `riffle.settings` | ⌘, | | always |
| Accounts… | `riffle.settings.accounts` † | | | always; opens Settings › Accounts |
| Make Riffle the Default Mail App | `riffle.make_default_mail_app` † | | | Riffle is not the default `mailto:` handler |
| — | | | | |
| Pause Agents / Resume Agents | `agents.toggle_pause` (08) † | | | MCP server enabled; 08's global pause (REQ-AGT-35) |
| — | | | | |
| Services ▸ | `system` | | | system |
| — | | | | |
| Hide Riffle | `system` | ⌘H | | always (09 conflict table: kept) |
| Hide Others | `system` | ⌥⌘H | | always (09 conflict table: kept) |
| Show All | `system` | | | always |
| — | | | | |
| Quit Riffle | `system` | ⌘Q | | always (09 conflict table: kept); if the outbox has unsent mail, asks "Send queued mail first?" |

## File

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| New Message | `riffle.compose` | ⌘N | `C` | at least one account |
| New Viewer Window | `riffle.window.new_viewer` † | | | always |
| Open Thread in New Window | `riffle.open_in_window` † | | | *single* (also by double-clicking a row) |
| Open in Window (pop out draft) | `riffle.compose.pop_out` | ⇧⌘O | | *compose*, inline composer |
| — | | | | |
| Close Window | `system` / `riffle.compose.close` in a compose window | ⌘W | | a window is key (09: `Cmd-W` kept; in a compose window it closes and keeps the draft) |
| Save Draft | `riffle.compose.save` | ⌘S | | *compose* |
| Discard Draft | `riffle.compose.discard` | ⇧⌘⌫ | | *compose* |
| — | | | | |
| Attach Files… | `riffle.compose.attach` | ⇧⌘A | | *compose* |
| Save Attachments… | `riffle.attachments.save_all` † | | | *reader*, and the message has attachments |
| Quick Look Attachments | `riffle.attachments.quick_look` † | | | *reader*, and the message has attachments |
| — | | | | |
| Save As… (.eml) | `riffle.save_as` † | | | *single* |
| Export as PDF… | `riffle.export_pdf` † | | | *single* |
| — | | | | |
| Add Account… | `riffle.account.add` † | | | always |
| — | | | | |
| Page Setup… | `system` | ⇧⌘P | | *reader* (09 conflict table: kept for this item) |
| Print… | `riffle.print` | ⌘P | | *reader* |

## Edit

The Edit menu lists only what Riffle implements. GPUI has no native text view (14), so AppKit's text-system submenus are not free and are not shown.

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Undo *\<action\>* | `riffle.undo` | ⌘Z | `U` | the triage undo stack is not empty (list or reader focus) or text undo is available (*compose*); the title names the action, for example "Undo Done" |
| Redo | `riffle.redo` | ⇧⌘Z | | an undone action exists |
| — | | | | |
| Cut | `system` | ⌘X | | text selection in an editable field (09 conflict table: kept) |
| Copy | `system` | ⌘C | | text selection, or *selection* (copies subject, from and link) |
| Paste | `system` | ⌘V | | an editable field has focus |
| Delete | text delete in a field; `riffle.trash` in the list | | `#` | text selection, or *selection*. It has **no** key equivalent: a bare `⌫` key equivalent would fire while typing. In the list it is dispatched through 09's List context only |
| Select All | `riffle.select_all` (List) / text select-all (fields) | ⌘A | | always |
| — | | | | |
| Find ▸ Search Mail… | `riffle.search` | ⌥⌘F | `/` | always (local cache or *online*) |
| Find ▸ Find in Message… | `riffle.find` | ⌘F | | *reader* |
| Find ▸ Find Next | `riffle.find_next` | ⌘G | | an active find |
| Find ▸ Find Previous | `riffle.find_previous` | ⇧⌘G | | an active find |
| — | | | | |
| Spelling ▸ Check Spelling While Typing | `riffle.compose.spellcheck_toggle` † | | | *compose*; a check-marked item mirroring Settings `compose.spellcheck` |

**What each kept text feature runs on.** Check Spelling While Typing runs through `riffle-platform`'s spell-check trait: `NSSpellChecker` on macOS (14's planned mechanism) and `ISpellChecker` on Windows. It checks the compose body and subject and draws a dotted underline under each misspelt word, with suggestions in the word's context menu (REQ-MNU-20).

**What is removed, and why.** Show Spelling and Grammar, Check Document Now, Check Grammar, Substitutions, Transformations, Speech, AutoFill, Paste and Match Style, Use Selection for Find and Jump to Selection need AppKit's text system or have no 09 binding. Riffle does not implement them in v1. AppKit adds "Start Dictation…" and "Emoji & Symbols" to any menu titled Edit; `riffle-platform` suppresses both at launch by setting the `NSDisabledDictationMenuItem` and `NSDisabledCharacterPaletteMenuItem` user defaults to `true`. The system emoji viewer still works in compose (09 keeps `Ctrl-Cmd-Space` reserved for the system), because GPUI text inputs accept text from it through `NSTextInputClient`.

## View

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Show Sidebar / Hide Sidebar | `riffle.view.sidebar` | ⌃⌘S | | main window |
| Reader ▸ Right / Below / Off | `riffle.view.reader_position` † | | | main window; radio items |
| Show Shortcut Bar / Hide Shortcut Bar | `riffle.view.footer` † | | | main window |
| — | | | | |
| Density ▸ Compact / Comfortable / Roomy | `riffle.view.density` † | | | always; radio items |
| Appearance ▸ System / Light / Dark | `riffle.view.theme` † | | | always; radio items |
| — | | | | |
| Show Metadata Panel | `riffle.view.metadata` | | `H` | *reader* (the panel shows every header, so there is no separate All Headers item) |
| Raw Source | `riffle.view.raw_source` | ⌥⌘U | | *reader* |
| Load Remote Content | `riffle.view.load_images` | ⇧⌘I | | *reader*, and the message has blocked remote content |
| Show Original Colours / Adapt Colours | `riffle.view.dark_html_toggle` † | | | *reader*, dark mode, HTML message (13) |
| Expand All Messages | `riffle.view.expand_all` † | | | *reader*, thread of 2+ messages |
| Collapse All Messages | `riffle.view.collapse_all` † | | | *reader*, thread of 2+ messages |
| — | | | | |
| Make Text Bigger | `riffle.view.zoom_in` | ⌘= | | *reader* or *compose* (13: reader and compose content only) |
| Make Text Smaller | `riffle.view.zoom_out` | ⌘− | | *reader* or *compose* |
| Actual Size | `riffle.view.zoom_reset` | ⌥⌘0 | | zoom is not 100 % |
| — | | | | |
| Enter Full Screen / Exit Full Screen | `system` | ⌃⌘F | | a main or thread window is key (09: kept, system) |

## Go

The views are 03's, in 03's order, with 03's names (D36). There is no Critical view and no Feed: Critical mail is the band at the top of every inbox view, and 03's Marketing is the old "Feed".

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Command Palette… | `riffle.palette` | ⌘K | | always |
| — | | | | |
| Inbox | `riffle.go_to.inbox` † | | | always |
| Important | `riffle.go_to.important` | | `G I` | always |
| Other | `riffle.go_to.other` | | `G O` | always; repeating cycles Other › Notifications › Marketing (03) |
| Other › Notifications | `riffle.go_to.notifications` † | | | always |
| Other › Marketing | `riffle.go_to.marketing` † | | | always |
| Screener | `riffle.go_to.screener` | | `G N` | the Screener is on for at least one account (SET) |
| Possibly Critical | `riffle.open_possibly_critical` † | | | at least one possibly-critical item (03, REQ-TRI-39) |
| Starred | `riffle.go_to.starred` | | `G S` | always |
| Snoozed | `riffle.go_to.snoozed` † | | | hidden until snooze ships |
| Muted | `riffle.go_to.muted` † | | | always |
| Screened Out | `riffle.go_to.screened_out` † | | | always |
| — | | | | |
| Drafts | `riffle.go_to.drafts` | | `G D` | always |
| Sent | `riffle.go_to.sent` | | `G T` | always |
| Done (archived mail) | `riffle.go_to.done` | | `G E` | always (03's "Go to All Mail" is taken to be this command; see Cross-file dependencies) |
| Agent Drafts | `riffle.go_to.agent_drafts` | | `G A` | MCP server enabled |
| Label… | `riffle.go_to.label` | | `G L` | always |
| — | | | | |
| All Accounts | `riffle.account.all` | ⌘0 | | an account filter is active |
| Account ▸ *each account, in position order* | `riffle.account.n` | ⌘1 … ⌘9 | | the account exists; filters the current view to that account (D23) |
| Next Account | `riffle.account.next` | ⌥⌘→ | | 2+ accounts |
| Previous Account | `riffle.account.previous` | ⌥⌘← | | 2+ accounts |
| — | | | | |
| Next Thread | `riffle.next` | | `J` | list has more threads |
| Previous Thread | `riffle.previous` | | `K` | not at the top |
| Next Message in Thread | `riffle.next_message` | | `N` | *reader*, not the last message |
| Previous Message in Thread | `riffle.previous_message` | | `P` | *reader*, not the first message |
| Open Thread | `riffle.open` | | `⏎` | *single*, list focus |
| Back to List | `riffle.back` | | `Esc` | *reader* focus |
| Next Split | `riffle.next_split` | | `Tab` | list focus, in Inbox or Other |
| Previous Split | `riffle.previous_split` | | `⇧Tab` | list focus, in Inbox or Other |
| Focus Next Pane | `riffle.focus_next_pane` | ⌃Tab | | main window |
| Focus Previous Pane | `riffle.focus_previous_pane` | ⌃⇧Tab | | main window |
| First Thread | `riffle.first` | ⌘↑ | | list focus |
| Last Thread | `riffle.last` | ⌘↓ | | list focus |

## Mailbox

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Sync All Accounts | `riffle.sync_now` | ⇧⌘N | | *online* |
| Sync Account ▸ *each account* | `riffle.sync_account` † | | | that account is online and authorised |
| Go Offline / Go Online | `riffle.toggle_offline` † | | | always |
| — | | | | |
| Mark All as Read in View | `riffle.mark_all_read` † | | | the view has unread threads; confirms above the bulk threshold |
| Mark All in View Done… | `riffle.done_all_in_view` † | | | an inbox view with threads. Always confirms with a count, and **excludes the Critical band**: the dialog has an "Also mark the N Critical threads done" checkbox, off by default (REQ-TRI-27) |
| — | | | | |
| New Saved Search… | `riffle.search.save` † | | | a search is active |
| Edit Saved Searches… | `riffle.search.edit_saved` † | | | 1+ saved searches |
| Rules… | `riffle.rules` † | | | always; opens Settings › Inbox & Triage › Rules |
| — | | | | |
| Empty Trash ▸ *each account* | `riffle.empty_trash` † | | | that account's Trash is not empty; confirms |
| Empty Spam ▸ *each account* | `riffle.empty_spam` † | | | that account's Spam is not empty; confirms |
| — | | | | |
| Account ▸ Re-authenticate… | `riffle.account.reauth` † | | | the selected account; always enabled (highlighted when auth has expired) |
| Account ▸ Full Resync… | `riffle.account.resync` † | | | the selected account, *online* |
| Account ▸ Pause Sync / Resume Sync | `riffle.account.toggle_sync` † | | | the selected account |
| Account ▸ Revoke Access and Remove… | `riffle.account.remove` † | | | the selected account; destructive, confirms with the account address |
| — | | | | |
| Sync Status… | `riffle.sync_status` † | | | always; opens per-account sync details (Gmail history ID or Graph delta age, errors) |

## Message

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Send | `riffle.send` | ⌘⏎ | | *compose*, a recipient and an account selected; never available to MCP. 09's Apple Mail alternate `Cmd-Shift-D` also sends |
| Send and Done | `riffle.send_and_done` | ⇧⌘⏎ | | as Send, and the draft is a reply |
| Send Later… | `riffle.send_later` | ⇧⌘L | | hidden until send-later ships (09 marks it Later); *compose* only, so it never collides with a list command |
| — | | | | |
| Reply | `riffle.reply` | ⌘R | `R` | *single* |
| Reply All | `riffle.reply_all` | ⇧⌘R | `A` | *single*, and the message has 2+ recipients |
| Forward | `riffle.forward` | ⇧⌘F | `F` | *single* |
| Forward as Attachment | `riffle.forward_as_attachment` † | | | *single* |
| Redirect… | `riffle.redirect` † | | | hidden until CMP supports redirect |
| — | | | | |
| Choose From Address… | `riffle.compose.from` | ⇧⌘M | | *compose* |
| Show Cc Field | `riffle.compose.cc` | ⇧⌘C | | *compose* |
| Show Bcc Field | `riffle.compose.bcc` | ⇧⌘B | | *compose* |
| — | | | | |
| Done | `riffle.done` | | `E` | *selection* in an inbox view |
| Move to Inbox | `riffle.undone` | | `⇧E` | *selection* not in the inbox |
| Star / Unstar | `riffle.star` | | `S` | *selection* |
| Mark as Read / Mark as Unread | `riffle.toggle_read` | | `⇧U` | *selection* |
| Mute Thread / Unmute Thread | `riffle.mute` | | `M` | *selection* |
| Snooze… | `riffle.snooze` | | `Z` | hidden until snooze ships |
| — | | | | |
| Label… | `riffle.label` | | `L` | *selection* |
| Move to… | `riffle.move` | | `V` | *selection* |
| Reclassify ▸ Critical / Important / Notifications / Marketing | `riffle.reclassify` † | | | *selection*; 03's Reclassify… with "Always for this sender" in the sub-sheet (REQ-TRI-15) |
| Screener ▸ Screen In… | `riffle.screener.allow` | | `Y` | *selection* from a sender waiting in the Screener; asks which class the sender's mail goes to: Important (default), Notifications or Marketing (03) |
| Screener ▸ Screen Out | `riffle.screener.block` | | `B` | *selection* from a sender waiting in the Screener |
| Mark as Spam | `riffle.spam` | | `!` | *selection* |
| Move to Trash | `riffle.trash` | | `#` | *selection* |
| — | | | | |
| Unsubscribe… | `riffle.unsubscribe` † | | | *single*, and the message has a `List-Unsubscribe` header |
| Create Rule from Message… | `riffle.rule_from_message` † | | | *single* |
| — | | | | |
| Approve Agent Draft (open in compose) | `riffle.agent_draft.approve` † | | | an agent draft is selected in Agent Drafts; opens it for human review and send |
| Reject Agent Draft… | `riffle.agent_draft.reject` † | | | an agent draft is selected; asks for a reason (optional text field), then reports the outcome `rejected` with that reason to the authoring agent (D81) |
| Discard Agent Draft | `riffle.agent_draft.discard` † | | | an agent draft is selected; reports `discarded` (D81) |
| — | | | | |
| Copy Message-ID | `riffle.copy_message_id` † | | | *single* |
| Copy Link to Message (Gmail web) | `riffle.copy_web_link` † | | | *single*, Gmail account |
| Open in Gmail | `riffle.open_in_web` † | | | *single*, Gmail account |

The Done row has no ⌘ shortcut. ⌘⏎ is Send in compose, and binding it to Done elsewhere would make a mis-focused keystroke archive a thread instead of sending a reply. 09 binds Done to `E` only; ⌘E is left to its Cocoa meaning by 09.

## Format

Shown between Message and Window, as in Apple Mail (D90). Compose writes Markdown (05), so each item inserts or wraps Markdown syntax.

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Bold | `riffle.compose.bold` | ⌘B | | *compose* body |
| Italic | `riffle.compose.italic` | ⌘I | | *compose* body |
| Insert Link… | `riffle.compose.link` | ⇧⌘K | | *compose* body |
| — | | | | |
| Quote Level ▸ Increase | `riffle.compose.quote_increase` † | | | *compose* body; adds `> ` to the selected lines |
| Quote Level ▸ Decrease | `riffle.compose.quote_decrease` † | | | *compose* body, selected lines start with `>` |
| — | | | | |
| Plain Text Only | `riffle.compose.plain_text` † | | | *compose*; check-marked when on (REQ-CMP-18) |
| Show HTML Preview | `riffle.compose.preview` | ⌥⌘P | | *compose* (REQ-CMP-18) |

## Window

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Minimize | `system` | ⌘M | | a window is key (09: kept) |
| Zoom | `system` | | | a window is key |
| Fill / Centre / Move & Resize ▸ (system, macOS 15) | `system` | system | | a window is key |
| — | | | | |
| Message Viewer | `riffle.window.viewer` † | | | always; focuses the frontmost viewer, or opens one |
| Agent Activity | `riffle.window.agent_activity` † | | | always |
| Sync Activity | `riffle.window.sync_activity` † | | | always |
| — | | | | |
| Bring All to Front | `system` | | | always |
| *open windows list* | `system` | | | |

Agent Drafts is reached through Go › Agent Drafts (`G A`), so the Window menu has no second entry for it.

## Help

| Item | Command | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|---|
| Search (system field) | `system` | ⇧⌘/ | | always (09 conflict table: kept) |
| Riffle Help | `riffle.help` † | | | always |
| Keyboard Shortcuts | `riffle.shortcuts` | | `?` | always; opens the Keyboard Shortcuts Overlay |
| Connect an Agent (MCP Guide) | `riffle.help.mcp` † | | | always |
| What's New in Riffle | `riffle.help.whats_new` † | | | always |
| — | | | | |
| Report an Issue… | `riffle.report_issue` † | | | always; pre-fills app version and OS, never mail content |
| Export Diagnostics… | `riffle.export_diagnostics` † | | | always; logs with addresses and subjects redacted (SEC) |

## Dock menu

Set with GPUI `cx.set_dock_menu`. The system adds the open-windows list and Options, Show All Windows, Hide and Quit.

| Item | Command | Enabled when |
|---|---|---|
| New Message | `riffle.compose` | at least one account |
| New Viewer Window | `riffle.window.new_viewer` † | always |
| Sync All Accounts | `riffle.sync_now` | *online* |
| Go Offline / Go Online | `riffle.toggle_offline` † | always |
| Pause Agents / Resume Agents | `agents.toggle_pause` † | MCP server enabled |
| — | | |
| *one line per account needing attention*, for example "Acme: sign-in expired" (click re-authenticates) | `riffle.account.reauth` † | shown only when an account is in an error or auth-expired state |

The Dock badge (count source set in SET › General) and the menu agree: an account that needs re-auth appears in the Dock menu as well as in the sidebar.

## Context menus

Context menus contain only actions that apply to the clicked object, grouped as Apple's HIG recommends: most frequent first, destructive last. Right-clicking a row that is not in the selection selects it first, as Finder does. The Key column is 09's binding for the command, drawn as a hint.

### Message row (list)

| Item | Command | Key | Notes |
|---|---|---|---|
| Open in New Window | `riffle.open_in_window` † | | *single* only |
| — | | | |
| Reply / Reply All / Forward | `riffle.reply` / `reply_all` / `forward` | `R` / `A` / `F` | *single* only |
| — | | | |
| Done | `riffle.done` | `E` | label reads "Done (n)" for multi-selection |
| Star / Unstar | `riffle.star` | `S` | |
| Mark as Read / Unread | `riffle.toggle_read` | `⇧U` | |
| Mute | `riffle.mute` | `M` | |
| — | | | |
| Label ▸ (recent five labels, then "Other…") | `riffle.label` | `L` | |
| Move to ▸ (recent five, then "Other…") | `riffle.move` | `V` | |
| Reclassify ▸ Critical / Important / Notifications / Marketing | `riffle.reclassify` † | | |
| — | | | |
| From *sender* ▸ Show All from Sender, Screen In…, Screen Out, Create Rule… | `riffle.search` (prefilled), `riffle.screener.allow`, `riffle.screener.block`, `riffle.rule_from_message` † | | Screen In and Screen Out only when the sender waits in the Screener |
| Copy Sender Address | `riffle.copy_sender` † | | |
| Copy Message-ID | `riffle.copy_message_id` † | | *single* |
| Show Metadata | `riffle.view.metadata` | `H` | *single* |
| — | | | |
| Mark as Spam | `riffle.spam` | `!` | |
| Move to Trash | `riffle.trash` | `#` | destructive, last |

### Agent draft row (Agent Drafts)

| Item | Command | Notes |
|---|---|---|
| Approve (open in compose) | `riffle.agent_draft.approve` † | opens the draft for human review and send |
| Reject… | `riffle.agent_draft.reject` † | asks for an optional reason; reports `rejected` (D81) |
| Discard | `riffle.agent_draft.discard` † | reports `discarded` |

### Attachment (reader chip or attachment library)

| Item | Notes |
|---|---|
| Quick Look | Space also works (ATT) |
| Open | default app |
| Open With ▸ | Launch Services list |
| — | |
| Save to Downloads | to the folder set in SET › General |
| Save As… | |
| Save All Attachments… | the message has 2+ attachments |
| Copy | file onto the pasteboard |
| Share ▸ | macOS share sheet |
| — | |
| Forward Attachment… | new compose with the file attached |
| Show in Attachment Library | ATT |
| Show File Details | MIME type, size, SHA-256, and a scan result per ATT safety rules |

### Account (sidebar account row)

| Item | Notes |
|---|---|
| Show Only This Account | `riffle.account.n` (⌘ + the account's position) |
| Sync Now | |
| Pause Sync / Resume Sync | |
| — | |
| Compose from This Account | |
| Account Colour ▸ (the eight account colours of 13) | |
| — | |
| Re-authenticate… | highlighted when auth has expired |
| Account Settings… | opens Settings › Accounts with this account selected |
| — | |
| Revoke Access and Remove… | destructive, confirms |

### Other context menus

- **Link in a message:** Open Link, Open in Background, Copy Link, and Show Real Address (reveals the `href` when it differs from the link text; SEC).
- **Sidebar view:** Mark All as Read, Mark All in View Done… (excludes the Critical band unless included, as in Mailbox), and Hide View from Sidebar (not offered on Inbox).
- **Recipient token in compose:** Copy Address, Edit, Remove, and Send from Alias ▸.
- **Misspelt word in compose:** up to five suggestions, Ignore Spelling, Learn Spelling.

## Dynamic menu state

These items change their title or check state at run time:

| Item | What changes | Driven by |
|---|---|---|
| Edit › Undo *\<action\>* | title ("Undo Star", "Undo Done") | the top of the triage undo stack, or text undo in *compose* |
| View › Show/Hide Sidebar, Show/Hide Shortcut Bar | title | pane visibility |
| Message › Star/Unstar, Mute/Unmute, Mark as Read/Unread | title | the state of the *selection* (when mixed, the action that applies to most) |
| App and Dock › Pause/Resume Agents | title | 08's global pause |
| View › Reader ▸, Density ▸, Appearance ▸ | radio check | the current setting |
| Edit › Spelling ▸ Check Spelling While Typing, Format › Plain Text Only | check | the setting or the draft |
| Go › Account ▸, Mailbox › Sync Account ▸, Empty Trash ▸, Empty Spam ▸, Dock account lines | items | accounts added, removed, reordered or changing health |

How: GPUI builds NSMenu from `cx.set_menus`, and its `MenuItem` carries a name and an action but no checked state. Riffle therefore:

1. **Rebuilds** the menus with `cx.set_menus` whenever any driver in the table changes, coalesced to at most one rebuild per frame. Titles are part of each rebuild. Menus are small, so this is cheap.
2. **Draws checks** through `riffle-platform`: right after each rebuild it walks `NSApp.mainMenu`, finds the items whose action is a radio or check command, and sets `NSMenuItem.state` to on or off. On Windows, where GPUI draws the `≡` menu itself, Riffle's menu renderer draws the check mark.
3. **Falls back** if the walk cannot find an item (for example after a GPUI change): the radio item's title carries a leading "✓ ", so the state is still visible. A test (REQ-MNU-18) fails if the fallback is ever used in CI.

## Windows mapping

Windows has no global menu bar. Zed's Windows build sets the pattern Riffle follows.

- **Menu button.** A `≡` button at the left of the 52 pt titlebar band opens the same menu tree as a drop-down: File, Edit, View, Go, Mailbox, Message, Format, Window and Help, with the App menu's items folded in. Pressing and releasing `Alt` alone opens it, and each top-level menu has an underlined access key (`Alt+F` File, `Alt+E` Edit, `Alt+V` View, `Alt+G` Go, `Alt+B` Mailbox, `Alt+M` Message, `Alt+O` Format, `Alt+W` Window, `Alt+H` Help). 09 reserves every `Alt+letter` for menu access keys, so none of these clashes with a binding. `F10` is not used: 09 lists it as never bound.
- **Shortcuts defer to 09.** The Windows shortcut for every menu item is the one 09's Windows mapping produces: 09's rule (`Cmd` → `Ctrl`, `Opt` → `Alt`, `Shift` → `Shift`), with 09's exception table taking precedence. 11 adds no exception of its own. No menu shortcut uses `Ctrl+Alt` or `Win+`.
- **What that gives for the ⌃⌘ and ⌥⌘ items in these menus** (all from 09's exception table): Show/Hide Sidebar `Ctrl+Shift+S`; Full Screen `F11`; Raw Source `Ctrl+U`; Search Mail `Ctrl+E`; Actual Size `Ctrl+Shift+0`; Next/Previous Account `Ctrl+PageDown` / `Ctrl+PageUp`; Show HTML Preview `Ctrl+Shift+P` (Page Setup has no shortcut on Windows); Focus Next/Previous Pane `F6` / `Shift+F6`; Quit `Ctrl+Q`. Hide and Hide Others are not present. Sync All Accounts follows the mechanical rule: `Ctrl+Shift+N`.
- **Item moves:**
  - About moves to Help.
  - Settings becomes File › Options… (`Ctrl+,`).
  - Quit becomes File › Exit.
  - Hide, Hide Others, Show All and Services are dropped.
  - Window › Minimize and Zoom are left to the system caption buttons.
- **Command palette (`Ctrl+K`)** is the primary discovery surface on Windows. It lists every menu item with its Windows shortcut, so nothing is reachable only through the menu tree.
- **Context menus** are identical, drawn by GPUI with Windows 11 styling (Fluent, 8 pt radius).

## Conflict check

Every ⌘ shortcut in this file is a binding in 09's tables or a "Kept" row of 09's macOS conflict table, so it is covered by 09's checks: no duplicate in a context (REQ-KEY-03) and nothing reserved (REQ-KEY-04). The review's collisions are gone:

| Old 11 shortcut | Collision | Now |
|---|---|---|
| ⌥⌘D Agent Drafts Review | macOS Dock hiding (09: never bound) | removed; Go › Agent Drafts is `G A` |
| ⌥⌘→ / ⌥⌘← Expand / Collapse All | 09's Next / Previous Account | Expand and Collapse have no key (†); the keys are Next / Previous Account |
| ⇧⌘L Go to Label or View | 09's Send Later in compose | removed; Go › Label… is `G L`. ⇧⌘L appears only on Send Later, a compose-only item |
| ⌘1–⌘9 views, ⌃1–⌃9 accounts, ⌘0 Message Viewer | D23 and 09 (⌘0 unified, ⌘1–⌘9 accounts; ⌃digits are Spaces) | ⌘0 All Accounts, ⌘1–⌘9 accounts; views on `G` chords; Message Viewer has no key |
| `⌥⌘S`, `⇧⌘U`, `⇧⌘J`, `⌘⌫`, `⌥⌘I`, `⇧⌘H`, `⌥⇧⌘D`, `⌘[`, `⌘]`, `⌥⌘N`, `⇧⌘S`, `⌘Y`, `⌘/`, `⌥⌘/`, `⌥⌘A`, `⌥⌘Y`, `⌥⌘G`, `⌥⌘L`, `⌥⇧⌘C`, `⌥⌘W`, `⌘J` | not in 09 | removed. Items that need a command keep it as a † entry for 09 to decide |
| `G C`, `G F`, `G M`, `G Z`, `G E` = Screener, `G N` = Notifications, `X` / `⇧F` Screener, `⇧C` Mark as Critical, `⏎` / `⌫` in Agent Drafts | not 09's chords and keys | 09's `G E` (Done), `G N` (Screener), `Y` / `B`; the rest have no key until 09 adds one |

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Key ownership | 11 copies 09's keys for named commands and assigns none (D29) | Menu-defined shortcuts (they drifted from 09: 21 ⌘ shortcuts and 6 chords existed nowhere else) |
| Shortcut base | Apple Mail ⌘ conventions plus Superhuman/Gmail single keys, as 09 chose them | Gmail keys only (Mac users expect ⌘R); Superhuman's full set (several of its ⌘ keys clash with macOS) |
| Menu model | Every menu item is a GPUI `Action` shared with palette, keymap and footer | Separately defined NSMenu items (they drift from the keymap, and a rebound key would show stale in menus) |
| Single keys in menus | Drawn only when the item has no ⌘ shortcut; never registered as key equivalents; dispatched by GPUI keymap contexts | Registered as NSMenuItem key equivalents (AppKit would fire them while typing, so typing "e" in a reply would archive the thread) |
| Done and ⌘⏎ | No ⌘ shortcut for Done; ⌘⏎ is Send only | ⌘⏎ for Done outside compose (one misplaced focus sends or archives the wrong thing) |
| Menu set and order | Riffle, File, Edit, View, Go, Mailbox, Message, Format, Window, Help: Apple Mail's order with Go added after View (D90) | The brief's nine menus with no Format (compose formatting commands would have no menu); Format after Mailbox with Mailbox after Message (Format would not sit next to Message, where Apple Mail puts it) |
| Edit menu text features | Only what Riffle implements: Check Spelling While Typing; AppKit's auto-added Dictation and Emoji items suppressed | Listing AppKit's Spelling, Substitutions, Transformations, Speech and AutoFill submenus (GPUI has no NSTextView, so they would be dead items) |
| Views in Go | 03's views and names (D36) | Critical and Feed views (03 rejects a Critical tab; Feed is 03's Marketing) |
| Shortcut overlay grouping | 09's tables (Navigation, Triage, Compose, View, Search, Go to, Account switching) | Grouped by the menus (09 owns the overlay, and a menu grouping would split one table across several menus) |
| Unshipped features | Hidden | Disabled with "coming soon" (the menu promises what is not there, against *calm*) |
| Windows menus | `≡` drop-down plus command palette, shortcuts from 09's Windows mapping | Classic Win32 menu bar (looks dated next to a custom titlebar); a separate 11 exception table (it contradicted 09) |
| Dynamic state | Rebuild per change plus check marks set through `riffle-platform` | Static titles ("Toggle Sidebar"), which lose the Mac convention of naming the next action |

## Limitations and how they are overcome

- **GPUI menus are a thin wrapper over NSMenu with no checked state.** Titles and items that depend on state need rebuilding, and radio items need checks. Overcome: see Dynamic menu state (rebuild per change, checks set through `riffle-platform`, a visible fallback).
- **No alternate (⌥) items.** NSMenuItem's `isAlternate` is not exposed by GPUI. Overcome: Riffle has no alternate items; the old Close All, Minimize All and Quit and Keep Windows alternates are dropped.
- **No AppKit text system.** Spelling, substitutions and the rest of AppKit's text submenus are not free in GPUI. Overcome: only spell checking is offered, through `riffle-platform`'s `NSSpellChecker` / `ISpellChecker` trait, and AppKit's auto-added items are suppressed.
- **A shortcut collision with another app** (a global hotkey from a utility) cannot be detected for every user. Overcome: 09 keeps a checked list of macOS-reserved combinations, Settings › Keyboard flags user bindings that hit them, and every action remains reachable from the palette.
- **Chords (`G I`) cannot be drawn by NSMenu as key equivalents.** Overcome: the chord is drawn as hint text on the item when it has no ⌘ shortcut, and chords appear in the footer, the palette and the Keyboard Shortcuts Overlay.

## Requirements

- **REQ-MNU-01** The macOS menu bar contains exactly these top-level menus in order: Riffle, File, Edit, View, Go, Mailbox, Message, Format, Window, Help.
  Acceptance: Reading `NSApp.mainMenu` through the accessibility API returns those ten titles in that order.
- **REQ-MNU-02** Every menu item in this file's tables is present and bound to the named command, and its ⌘ shortcut is exactly the modifier binding 09's active keymap resolves for that command (or 09's "Kept" system shortcut); an item whose command has no modifier binding in 09 shows none.
  Acceptance: An integration test enumerates the menu tree and, for every item, compares its key equivalent with the keymap's resolved binding for its command; it finds zero differences, and every item's command appears in the palette with the same shortcut.
- **REQ-MNU-03** Each menu item's enabled state matches its "Enabled when" rule.
  Acceptance: A table-driven test builds one fixture state per condition term (*selection* with 0, 1 and 3 threads; *single*; *compose* inline and in a window; *reader* with and without a displayed message; *online* true and false; plus each item-specific condition such as "2+ recipients" and "has attachments") and, for every state, asserts the enabled flag of every row in this file's menu tables against the expected value generated from the "Enabled when" column; it reports zero mismatches.
- **REQ-MNU-04** Single-key and chord bindings fire only in 09's List, Reader and Screener contexts and never while a text field, composer or search field has focus.
  Acceptance: Typing "es" in a reply body inserts "es" and leaves the thread in the inbox and unstarred.
- **REQ-MNU-05** Menu shortcuts are read from the live keymap, so rebinding a command in Settings › Keyboard updates the menu immediately.
  Acceptance: Rebind Reply from ⌘R to ⌥⌘R: the Message menu shows ⌥⌘R next to Reply without relaunch, and ⌘R no longer replies.
- **REQ-MNU-06** Edit › Undo names the last action ("Undo Done", "Undo Star") and reverses it through the triage undo stack when the list or reader has focus.
  Acceptance: Press `E` on a thread, open the Edit menu: the item reads "Undo Done"; choosing it returns the thread to the inbox in Gmail.
- **REQ-MNU-07** Send exists only in the Message menu and compose context and is never exposed as an MCP tool or palette command callable by an agent.
  Acceptance: The MCP `tools/list` response contains no send, forward or redirect tool, and the Send action's handler rejects any invocation whose origin is not a human UI event.
- **REQ-MNU-08** Items for unshipped features (Snooze, Snoozed, Send Later, Redirect) are absent from menus, the palette and context menus until their feature flag is enabled.
  Acceptance: In an MVP build, searching the menu tree and the palette for "Snooze" and "Send Later" returns no results.
- **REQ-MNU-09** The Dock menu offers New Message, New Viewer Window, Sync All Accounts, Go Offline/Online, Pause/Resume Agents, and one line per account in an error or auth-expired state.
  Acceptance: With the Acme token revoked, right-clicking the Dock icon shows "Acme: sign-in expired", and clicking it opens the Acme OAuth flow.
- **REQ-MNU-10** The message-row context menu contains the items in the message-row table in that order, applies to the whole selection, and selects the clicked row first if it was not selected.
  Acceptance: With threads A and B selected, right-clicking C selects only C, and the menu's Done item reads "Done"; right-clicking A instead shows "Done (2)".
- **REQ-MNU-11** The attachment context menu offers Quick Look, Open, Open With, Save to Downloads, Save As, Save All (2+ attachments), Copy, Share, Forward Attachment, Show in Attachment Library and Show File Details.
  Acceptance: Right-clicking an attachment chip on a message with three attachments shows all eleven items; on a message with one attachment, Save All is absent.
- **REQ-MNU-12** The account context menu offers Show Only This Account, Sync Now, Pause/Resume Sync, Compose from This Account, Account Colour, Re-authenticate, Account Settings and Revoke Access and Remove, with Revoke requiring typed confirmation of the account address.
  Acceptance: Choosing Revoke Access and Remove shows a dialog whose Remove button stays disabled until the exact account address is typed.
- **REQ-MNU-13** Menus that depend on accounts (Go › Account, Mailbox › Sync Account, Empty Trash, Empty Spam, Dock error lines) rebuild within one second of an account being added, removed, reordered or changing health.
  Acceptance: Adding a fourth account makes Go › Account list it with ⌘4 within 1 s, without relaunch.
- **REQ-MNU-14** On Windows, a `≡` titlebar button and a press of `Alt` alone open the same menu tree, with the App menu folded in and every shortcut produced by 09's Windows mapping.
  Acceptance: On Windows 11, pressing `Alt` then `M` opens the Message menu, which shows Reply as Ctrl+R and Send as Ctrl+Enter; a test over the Windows menu tree finds no `Ctrl+Alt` or `Win+` shortcut and no use of `F10`.
- **REQ-MNU-15** Every menu command is reachable from the command palette (⌘K or Ctrl+K), which shows each command's current shortcut on the active platform.
  Acceptance: Typing "raw" in the palette lists "Raw Source ⌥⌘U" on macOS and "Raw Source Ctrl+U" on Windows.
- **REQ-MNU-16** Help › Keyboard Shortcuts (`?`) opens the Keyboard Shortcuts Overlay, which is grouped as 09's tables.
  Acceptance: Pressing `?` in the list opens the overlay, and its section headings are 09's table names (Navigation, Triage, Compose, View, Search, Go to, Account switching), with the List section's bindings first.
- **REQ-MNU-17** Destructive menu items (Move to Trash above the bulk threshold, Mark All in View Done, Empty Trash, Empty Spam, Revoke Access) ask for confirmation, and every confirmation states the count or the account affected.
  Acceptance: Choosing Empty Trash › Deverge shows a dialog naming Deverge and the number of messages, and Cancel leaves Trash unchanged.
- **REQ-MNU-18** Menu titles and check marks track state: titles change with the state that drives them, and radio and check items show a check on the current value, without relaunch.
  Acceptance: After View › Reader › Below, reopening View › Reader shows the check on Below and not on Right; after pressing `S` on an unstarred thread, Edit shows "Undo Star" and Message shows "Unstar"; in CI the "✓ " title fallback is never used.
- **REQ-MNU-19** Single-key and chord bindings are never registered as NSMenuItem key equivalents; a menu item whose command has only a single-key binding draws that key as a hint, and the hint follows the live keymap.
  Acceptance: Rebinding Done from `E` to `D` in `keymap.json` makes Message › Done draw "D" within 1 s, and reading the item through the accessibility API shows an empty key equivalent.
- **REQ-MNU-20** Edit › Spelling › Check Spelling While Typing underlines misspelt words in the compose body through `riffle-platform`'s spell-check trait, and the Edit menu contains no AppKit text-system submenu Riffle does not implement.
  Acceptance: With the item checked, typing "teh" in a compose body draws a dotted underline under it and its context menu offers "the"; reading the Edit menu shows no Substitutions, Transformations, Speech, AutoFill, Start Dictation or Emoji & Symbols item.
- **REQ-MNU-21** Mark All in View Done excludes the Critical band unless the user ticks "Also mark the N Critical threads done" in its confirmation.
  Acceptance: In Inbox with 3 critical and 10 important threads, confirming with the box unticked clears the 10 and leaves the 3; ticking it clears all 13.
- **REQ-MNU-22** The Format menu holds Bold, Italic, Insert Link, Quote Level, Plain Text Only and Show HTML Preview, and the Message menu holds Send and Done, Choose From Address, Show Cc Field and Show Bcc Field, each with 09's shortcut and enabled only in compose.
  Acceptance: In a compose window, Format shows Bold ⌘B, Italic ⌘I, Insert Link ⇧⌘K and Show HTML Preview ⌥⌘P, and Message shows Send and Done ⇧⌘⏎, Choose From Address ⇧⌘M, Show Cc Field ⇧⌘C and Show Bcc Field ⇧⌘B; with the list focused, all of them are disabled.
- **REQ-MNU-23** Message › Reject Agent Draft asks for an optional reason and reports the outcome `rejected` with that reason to the authoring agent.
  Acceptance: Selecting a draft by `bob` in Agent Drafts, choosing Reject Agent Draft… and entering "wrong tone" removes the draft from the queue, and `bob` receives a `draft_reviewed` event with outcome `rejected` and reason "wrong tone".

## Cross-file dependencies

**For the 09 fixer.** Commands 11 needs that 09's tables do not list. 11 shows no key for any of them until 09 decides.

| Command | Menu | What 09 needs to decide |
|---|---|---|
| `riffle.open_in_window` | File, message row | A key; the WIN review asks for `Opt-Enter` in List and Reader |
| `riffle.go_to.inbox`, `riffle.go_to.notifications`, `riffle.go_to.marketing`, `riffle.go_to.snoozed`, `riffle.go_to.muted`, `riffle.go_to.screened_out` | Go | Chords. REQ-TRI-44 requires a key for every inbox and label view. 09 also needs to say whether 03's "Go to All Mail" is `riffle.go_to.done` (`G E`) |
| `riffle.open_possibly_critical` | Go | A single key (REQ-TRI-39) |
| `riffle.reclassify` | Message, message row | A key that is not `C` (D14, REQ-TRI-15); 03 and 09 must settle one key, and 09 decides |
| `riffle.view.expand_all`, `riffle.view.collapse_all` | View | Keys, if any (the old `⌥⌘→/←` are 09's account keys) |
| `riffle.view.reader_position`, `riffle.view.footer`, `riffle.view.density`, `riffle.view.theme`, `riffle.view.dark_html_toggle` | View | Registration as named commands; keys optional |
| `riffle.window.new_viewer`, `riffle.window.viewer`, `riffle.window.agent_activity`, `riffle.window.sync_activity` | File, Window | Registration; keys optional |
| `riffle.compose.quote_increase`, `riffle.compose.quote_decrease`, `riffle.compose.plain_text`, `riffle.compose.spellcheck_toggle` | Format, Edit | Registration; keys optional |
| `riffle.agent_draft.approve`, `riffle.agent_draft.reject`, `riffle.agent_draft.discard` | Message, agent draft row | Keys in the Agent Drafts list, if any |
| `agents.toggle_pause` | App, Dock | 08 names it; 09 registers it (keys optional) |
| Every other † command (About, updates, saved searches, rules, account actions, sync, trash and spam, copy and export items, help items) | various | Registration as named commands so REQ-KEY-01 covers them; no keys needed |

**For other files.**

| File | What 11 needs |
|---|---|
| 14 | REQ-PLT-04's Acceptance expects rebinding Done to `D` to change the menu item's key equivalent to `D`. Under 11's rule single keys are never key equivalents; change it to assert the drawn hint changes and no key equivalent is registered (as REQ-MNU-19), or to use a ⌘ binding such as Reply → `⌥⌘R`. |
| 14 | The `riffle-platform` spell-check trait (`NSSpellChecker`, `ISpellChecker`), the menu check-state walk, and suppression of AppKit's Dictation and Emoji Edit items (Dynamic menu state, Edit). |
| 02 | REQ-PRV-27 uses `G 1`–`G 9` for accounts; D23 and 09 use `Cmd-1`…`Cmd-9`. |
| 03 | Reclassify… and the Screener keys: 03 names them as commands only; 09 decides the keys. |

## References

- Apple HIG, The menu bar: https://developer.apple.com/design/human-interface-guidelines/the-menu-bar
- Apple HIG, Context menus: https://developer.apple.com/design/human-interface-guidelines/context-menus
- Apple HIG, Dock menus: https://developer.apple.com/design/human-interface-guidelines/dock-menus
- Apple, Mac keyboard shortcuts (system-reserved combinations): https://support.apple.com/en-us/102650
- Apple Mail keyboard shortcuts and menu order: https://support.apple.com/guide/mail/keyboard-shortcuts-mlhlb94f262b/mac
- Apple, `NSSpellChecker`: https://developer.apple.com/documentation/appkit/nsspellchecker
- Gmail keyboard shortcuts: https://support.google.com/mail/answer/6594
- Superhuman (single-key triage, ⌘K): https://superhuman.com
- Mimestream (menu structure in a native Gmail client): https://mimestream.com
- GPUI `set_menus` and `set_dock_menu` (Zed repository): https://github.com/zed-industries/zed/tree/main/crates/gpui
- Microsoft, Windows menus and context menus: https://learn.microsoft.com/en-us/windows/apps/design/controls/menus
- Microsoft, Keyboard accelerators and access keys: https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-accelerators
- Microsoft, `ISpellChecker`: https://learn.microsoft.com/en-us/windows/win32/api/spellcheck/nn-spellcheck-ispellchecker
