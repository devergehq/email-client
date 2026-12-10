# 11 — Menus (MNU)

Status: draft for review, 2026-12-10. Prefix `MNU`. Related: `09-keyboard-commands.md` (KEY: the authoritative keymap and conflict check), `10-window-layout.md` (WIN), `12-settings.md` (SET). Design frames: `Menu Bar — App, File, Edit, View`, `Menu Bar — Go, Message, Mailbox, Window, Help`, `Context Menus — Message Row`.

## Context

A native Mac app is judged first by its menu bar. Apple Mail sets the conventions Mac users' fingers already know: ⌘R Reply, ⇧⌘D Send, ⇧⌘N Get New Mail, ⌥⌘U Raw Source. Mimestream is the reference for keeping those conventions in a Gmail client. Superhuman and Gmail add single-key triage (`E`, `S`, `J/K`, `G I`), which VISION.md makes Riffle's primary input.

Riffle's menus do two jobs:

1. **Discoverability.** Every command is in a menu, with its shortcut shown, so the menu bar plus Help › Search teaches the app.
2. **One command registry.** Each menu item is a GPUI `Action`, the same action the keymap, command palette, footer hints and context menus invoke. A command cannot exist in one surface and not the others.

### Shortcut columns

- **⌘ shortcut** is the modifier key equivalent shown at the right of the menu item. It is registered with the OS and works even while a text field has focus.
- **Key** is the single-key or sequence binding from KEY (Riffle preset). It works only when the list or reader has focus, never while typing. It is shown in the footer and the command palette, and it is drawn in the menu item only when the item has no ⌘ shortcut.

A blank cell means no binding. Every action can still be reached from the command palette (⌘K). "Enabled when" uses these terms:

| Term | Meaning |
|---|---|
| *selection* | One or more threads selected in the list, or a thread open in the reader |
| *single* | Exactly one thread selected or open |
| *compose* | A compose window or inline composer has focus |
| *reader* | A message is displayed |
| *online* | At least one account is reachable |

Menu items that only apply to compose (Send, Attach) are disabled outside compose rather than hidden, so the menu's shape stays stable (Apple HIG). Items for features not yet shipped (Snooze) are **hidden**, not disabled, until the feature ships.

## App menu (Riffle)

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| About Riffle | | | always |
| Check for Updates… | | | always (hidden in Mac App Store builds) |
| — | | | |
| Settings… | ⌘, | | always |
| Accounts… | | | always; opens Settings › Accounts |
| Make Riffle the Default Mail App | | | Riffle is not the default `mailto:` handler |
| — | | | |
| Pause Agents / Resume Agents | | | MCP server enabled |
| — | | | |
| Services ▸ | | | system |
| — | | | |
| Hide Riffle | ⌘H | | always |
| Hide Others | ⌥⌘H | | always |
| Show All | | | always |
| — | | | |
| Quit Riffle | ⌘Q | | always; if the outbox has unsent mail, asks "Send queued mail first?" |
| Quit and Keep Windows | ⌥⌘Q | | always (alternate of Quit, shown when ⌥ is held) |

## File

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| New Message | ⌘N | `C` | at least one account |
| New Viewer Window | ⌥⌘N | | always |
| Open Thread in New Window | | `⌥⏎` | *single* |
| Open in Window (pop out draft) | ⇧⌘O | | *compose*, inline |
| — | | | |
| Close Window | ⌘W | | a window is key |
| Close All | ⌥⌘W | | 2+ windows open (alternate) |
| Save Draft | ⌘S | | *compose* |
| Discard Draft | ⇧⌘⌫ | | *compose* |
| — | | | |
| Attach Files… | ⇧⌘A | | *compose* |
| Save Attachments… | | | *reader*, and the message has attachments |
| Quick Look Attachments | ⌘Y | | *reader*, and the message has attachments |
| — | | | |
| Save As… (.eml or PDF) | ⇧⌘S | | *single* |
| Export as PDF… | | | *single* |
| — | | | |
| Add Account… | | | always |
| — | | | |
| Print… | ⌘P | | *reader* |

## Edit

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Undo *\<action\>* | ⌘Z | `U` | the triage undo stack is not empty (list or reader focus) or text undo is available (*compose*); the title names the action, for example "Undo Done" |
| Redo | ⇧⌘Z | | an undone action exists |
| — | | | |
| Cut | ⌘X | | text selection in an editable field |
| Copy | ⌘C | | text selection, or *selection* (copies subject, from and link) |
| Paste | ⌘V | | an editable field has focus |
| Paste and Match Style | ⌥⇧⌘V | | *compose* |
| Delete | ⌫ | | text selection, or *selection* (moves to Trash, confirms above 25 threads) |
| Select All | ⌘A | | always (selects all loaded threads in the list) |
| — | | | |
| Find ▸ Search Mail… | ⌥⌘F | `/` | *online*, or local cache available |
| Find ▸ Find in Message… | ⌘F | | *reader* or *compose* |
| Find ▸ Find Next | ⌘G | | an active find |
| Find ▸ Find Previous | ⇧⌘G | | an active find |
| Find ▸ Use Selection for Find | ⌘E | | text selection |
| Find ▸ Jump to Selection | ⌘J | | text selection |
| — | | | |
| Spelling and Grammar ▸ (Show ⌘:, Check Now ⌘;, Check While Typing, Check Grammar) | | | *compose* |
| Substitutions ▸ (system) | | | *compose* |
| Transformations ▸ (system) | | | text selection in *compose* |
| Speech ▸ (system) | | | text selection |
| — | | | |
| AutoFill ▸ / Start Dictation… / Emoji & Symbols ⌃⌘Space | | | system-provided |

## View

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Show Sidebar / Hide Sidebar | ⌃⌘S | | main window |
| Reader ▸ Right / Below / Off | | | main window; radio items |
| Show Shortcut Bar / Hide Shortcut Bar | ⌥⌘/ | | main window |
| — | | | |
| Density ▸ Compact / Comfortable / Roomy | | | always; radio items |
| Appearance ▸ System / Light / Dark | | | always; radio items |
| — | | | |
| Show Metadata Panel | ⌥⌘I | `H` | *reader* |
| All Headers | ⇧⌘H | | *reader* |
| Raw Source | ⌥⌘U | | *reader* |
| Load Remote Content | ⇧⌘I | | *reader*, and the message has blocked remote content |
| Show Original Colours / Adapt Colours | ⌥⇧⌘D | | *reader*, dark mode, HTML message (APP-13) |
| Expand All Messages | ⌥⌘→ | `;` | *reader*, thread of 2+ messages |
| Collapse All Messages | ⌥⌘← | `:` | *reader*, thread of 2+ messages |
| — | | | |
| Make Text Bigger | ⌘+ | | *reader* or *compose* |
| Make Text Smaller | ⌘− | | *reader* or *compose* |
| Actual Size | ⌥⌘0 | | text zoom is not 100 % |
| — | | | |
| Enter Full Screen / Exit Full Screen | ⌃⌘F | | a main or thread window is key |

## Go

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Command Palette… | ⌘K | | always |
| — | | | |
| Important | ⌘1 | `G I` | always |
| Other | ⌘2 | `G O` | always |
| Critical | ⌘3 | `G C` | always |
| Notifications | ⌘4 | `G N` | always |
| Feed | ⌘5 | `G F` | always |
| Screener | ⌘6 | `G E` | Screener enabled (SET) |
| Starred | ⌘7 | `G S` | always |
| Drafts | ⌘8 | `G D` | always |
| Sent | ⌘9 | `G T` | always |
| Agent Drafts | | `G A` | MCP server enabled |
| All Mail | | `G M` | always |
| Snoozed | | `G Z` | hidden until snooze ships |
| Go to Label or View… | ⇧⌘L | `G L` | always |
| Account ▸ *each account* (⌃1 to ⌃9) | ⌃1–⌃9 | | the account exists; filters the current view to one account |
| All Accounts | ⌃0 | | an account filter is active |
| — | | | |
| Next Thread | | `J` | list has more threads |
| Previous Thread | | `K` | not at the top |
| Next Message in Thread | | `N` | *reader*, not the last message |
| Previous Message in Thread | | `P` | *reader*, not the first message |
| Open Thread | | `⏎` | *single*, list focus |
| Back to List | | `Esc` | *reader* focus |
| Back | ⌘[ | | navigation history exists |
| Forward | ⌘] | | forward history exists |
| Top of List | ⌘↑ | | list focus |
| Bottom of List | ⌘↓ | | list focus |

## Message

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Send | ⇧⌘D | `⌘⏎` | *compose*, a recipient and an account selected, never available to MCP |
| — | | | |
| Reply | ⌘R | `R` | *single* |
| Reply All | ⇧⌘R | `A` | *single*, and the message has 2+ recipients |
| Forward | ⇧⌘F | `F` | *single* |
| Forward as Attachment | | | *single* |
| Redirect… | | | hidden until CMP supports redirect |
| — | | | |
| Done | | `E` | *selection* in the inbox |
| Move to Inbox | | `⇧E` | *selection* not in the inbox |
| Star / Unstar | ⌥⌘S | `S` | *selection* |
| Mark as Read / Mark as Unread | ⇧⌘U | `⇧U` | *selection* |
| Mute Thread / Unmute | | `M` | *selection* |
| Snooze… | | `Z` | hidden until snooze ships |
| — | | | |
| Label… | | `L` | *selection* |
| Move to… | | `V` | *selection* |
| Mark as Critical / Not Critical | | `⇧C` | *selection*; trains the rules layer (TRI) |
| Screener ▸ Allow Sender / Block Sender / Send to Feed | | `Y` / `X` / `⇧F` | *selection* from a screened sender |
| Mark as Spam | ⇧⌘J | `!` | *selection* |
| Move to Trash | ⌘⌫ | `#` | *selection* |
| — | | | |
| Unsubscribe… | | | *single*, and the message has a `List-Unsubscribe` header |
| Create Rule from Message… | | | *single* |
| — | | | |
| Approve Agent Draft (open in compose) | | `⏎` in Agent Drafts | an agent draft is selected; opens it for human review and send |
| Reject Agent Draft | | `⌫` in Agent Drafts | an agent draft is selected |
| — | | | |
| Copy Message-ID | ⌥⇧⌘C | | *single* |
| Copy Link to Message (Gmail web) | ⌥⌘L | | *single*, Gmail account |
| Open in Gmail | ⌥⌘G | | *single*, Gmail account |

The Done row has no ⌘ shortcut. ⌘⏎ is Send in compose, and binding it to Done elsewhere would make a mis-focused keystroke archive a thread instead of sending a reply. Done is bound to `E` only; ⌘E is already Use Selection for Find. This is recorded in Decisions.

## Mailbox

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Sync All Accounts | ⇧⌘N | | *online* |
| Sync Account ▸ *each account* | | | that account is online and authorised |
| Go Offline / Go Online | | | always |
| — | | | |
| Mark All as Read in View | | | the view has unread threads; confirms above 25 |
| Done All in View… | | | inbox view with threads; always confirms, with a count |
| — | | | |
| New Saved Search… | | | a search is active |
| Edit Saved Searches… | | | 1+ saved searches |
| Rules… | | | always; opens Settings › Inbox & Triage › Rules |
| — | | | |
| Empty Trash ▸ *each account* | | | that account's Trash is not empty; confirms |
| Empty Spam ▸ *each account* | | | that account's Spam is not empty; confirms |
| — | | | |
| Account ▸ Re-authenticate… | | | the selected account; always enabled (highlighted when auth has expired) |
| Account ▸ Full Resync… | | | the selected account, *online* |
| Account ▸ Pause Sync / Resume Sync | | | the selected account |
| Account ▸ Revoke Access and Remove… | | | the selected account; destructive, confirms with the account address |
| — | | | |
| Sync Status… | | | always; opens per-account sync details (last history ID, errors) |

## Window

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Minimize | ⌘M | | a window is key |
| Minimize All | ⌥⌘M | | (alternate) |
| Zoom | | | a window is key |
| Fill / Centre / Move & Resize ▸ (system, macOS 15) | system | | a window is key |
| — | | | |
| Message Viewer | ⌘0 | | always; focuses the frontmost viewer, or opens one |
| Agent Activity | ⌥⌘A | | always |
| Agent Drafts Review | ⌥⌘D | | MCP server enabled |
| Sync Activity | ⌥⌘Y | | always |
| — | | | |
| Bring All to Front | | | always |
| *open windows list* (system) | | | |

## Help

| Item | ⌘ shortcut | Key | Enabled when |
|---|---|---|---|
| Search (system field) | ⇧⌘/ | | always |
| Riffle Help | | | always |
| Keyboard Shortcuts | ⌘/ | `?` | always; opens the Keyboard Shortcuts Overlay frame |
| Connect an Agent (MCP Guide) | | | always |
| What's New in Riffle | | | always |
| — | | | |
| Report an Issue… | | | always; pre-fills app version and OS, never mail content |
| Export Diagnostics… | | | always; logs with addresses and subjects redacted (SEC) |

## Dock menu

Set with GPUI `cx.set_dock_menu`. The system adds the open-windows list and Options, Show All Windows, Hide and Quit.

| Item | Enabled when |
|---|---|
| New Message | at least one account |
| New Viewer Window | always |
| Sync All Accounts | *online* |
| Go Offline / Go Online | always |
| Pause Agents / Resume Agents | MCP server enabled |
| — | |
| *one line per account needing attention*, for example "Acme: sign-in expired" (click re-authenticates) | shown only when an account is in an error or auth-expired state |

The Dock badge (count source set in SET › General) and the menu agree: an account that needs re-auth appears in the Dock menu as well as in the sidebar.

## Context menus

Context menus contain only actions that apply to the clicked object, grouped as Apple's HIG recommends: most frequent first, destructive last. Right-clicking a row that is not in the selection selects it first, as Finder does.

### Message row (list)

| Item | Key | Notes |
|---|---|---|
| Open in New Window | `⌥⏎` | *single* only |
| — | | |
| Reply / Reply All / Forward | `R` / `A` / `F` | *single* only |
| — | | |
| Done | `E` | label reads "Done (n)" for multi-selection |
| Star / Unstar | `S` | |
| Mark as Read / Unread | `⇧U` | |
| Mute | `M` | |
| — | | |
| Label ▸ (recent five labels, then "Other…") | `L` | |
| Move to ▸ (recent five, then "Other…") | `V` | |
| Mark as Critical / Not Critical | `⇧C` | |
| — | | |
| From *sender* ▸ Show All from Sender, Allow Sender, Block Sender, Send to Feed, Create Rule… | | |
| Copy Sender Address | | |
| Copy Message-ID | | *single* |
| Show Metadata | `H` | *single* |
| — | | |
| Mark as Spam | `!` | |
| Move to Trash | `#` | destructive, last |

### Attachment (reader chip or attachment library)

| Item | Notes |
|---|---|
| Quick Look | Space also works |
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
| Show Only This Account | the same as ⌃1–⌃9 |
| Sync Now | |
| Pause Sync / Resume Sync | |
| — | |
| Compose from This Account | |
| Account Colour ▸ (eight swatches) | APP account colours |
| — | |
| Re-authenticate… | highlighted when auth has expired |
| Account Settings… | opens Settings › Accounts with this account selected |
| — | |
| Revoke Access and Remove… | destructive, confirms |

### Other context menus

- **Link in a message:** Open Link, Open in Background, Copy Link, and Show Real Address (reveals the `href` when it differs from the link text; SEC).
- **Sidebar view:** Mark All as Read, Done All…, and Hide View from Sidebar.
- **Recipient token in compose:** Copy Address, Edit, Remove, and Send from Alias ▸.

## Windows mapping

Windows has no global menu bar. Zed's Windows build sets the pattern Riffle follows.

- **Menu button.** A `≡` button at the left of the 52 pt titlebar band opens the same menu tree as a drop-down: File, Edit, View, Go, Message, Mailbox, Window and Help, with the App menu's items folded in. `Alt` (or `F10`) opens it, and each top-level menu gets an underlined mnemonic (`Alt+F` File, `Alt+E` Edit, `Alt+V` View, `Alt+G` Go, `Alt+M` Message, `Alt+B` Mailbox, `Alt+W` Window, `Alt+H` Help).
- **Modifier translation:**
  - `⌘` becomes `Ctrl`.
  - `⌥` becomes `Alt`.
  - `⌃⌘` becomes `Ctrl+Win`, but only where Windows does not reserve the combination; otherwise it falls back to `Ctrl+Alt`.
  - Single-key bindings are unchanged.
- **Item moves:**
  - About moves to Help.
  - Settings becomes File › Options… (`Ctrl+,`).
  - Quit becomes File › Exit (`Alt+F4`).
  - Hide, Hide Others, Show All and Services are dropped.
  - Window › Minimize and Zoom are left to the system caption buttons.
- **Command palette (`Ctrl+K`)** is the primary discovery surface on Windows. It lists every menu item with its Windows shortcut, so nothing is reachable only through the menu tree.
- **Context menus** are identical, drawn by GPUI with Windows 11 styling (Fluent, 8 pt radius).

| macOS | Windows | Reason |
|---|---|---|
| ⌃⌘S Show Sidebar | Ctrl+Shift+B | Ctrl+Win+S is a system shortcut |
| ⌃⌘F Full Screen | F11 | Windows convention |
| ⇧⌘D Send | Ctrl+Enter | Outlook convention; Ctrl+Shift+D has no meaning to Windows users |
| ⌘H Hide | not present | no Windows equivalent |
| ⇧⌘N Sync All | F9 | Outlook "Send/Receive All" convention |

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Shortcut base | Apple Mail ⌘ conventions plus Superhuman/Gmail single keys | Gmail keys only (Mac users expect ⌘R and ⇧⌘D); Superhuman's full set (several of its ⌘ keys clash with macOS, such as ⌘⇧I) |
| Menu model | Every menu item is a GPUI `Action` shared with palette, keymap and footer | Separately defined NSMenu items (they drift from the keymap, and a rebound key would show stale in menus) |
| Single keys in menus | Shown only when the item has no ⌘ equivalent; always dispatched by GPUI keymap contexts | Registered as NSMenuItem key equivalents (AppKit would fire them while typing in a text field, so typing "e" in a reply would archive the thread) |
| Done and ⌘⏎ | No ⌘ shortcut for Done; ⌘⏎ is Send only | ⌘⏎ for Done outside compose (one misplaced focus sends or archives the wrong thing) |
| Unshipped features | Hidden | Disabled with "coming soon" (the menu promises what is not there, against *calm*) |
| Windows menus | `≡` drop-down plus command palette | Classic Win32 menu bar (looks dated next to a custom titlebar; Zed, VS Code and Windows 11 Mail use a menu button or palette) |
| Go shortcuts | ⌘1–⌘9 for views, ⌃1–⌃9 for accounts | ⌘1–⌘9 for accounts (Apple Mail does this for favourites, but Riffle's primary axis is the view, not the account) |

## Limitations and how they are overcome

- **GPUI menus are a thin wrapper over NSMenu.** Dynamic items such as the account submenus and the Dock's per-account error lines need rebuilding when state changes. Overcome: `cx.set_menus` is called again whenever the account list or account health changes, debounced to at most once per second. Menus are small, so rebuilding is cheap.
- **Alternate items (⌥ variants)** such as "Close All" and "Quit and Keep Windows" are an NSMenuItem feature that GPUI may not expose. Overcome: if GPUI lacks `isAlternate`, these become ordinary items listed below their primary item. The shortcut is unchanged.
- **A shortcut collision with macOS or another app** (for example ⌃⌘Space, or Spotlight on ⌘Space) cannot be detected at runtime for every user. Overcome: KEY maintains a checked list of macOS-reserved combinations, Settings › Keyboard flags user bindings that hit them, and every action remains reachable from ⌘K.
- **Gmail-style sequences (`G I`) cannot be drawn by NSMenu.** Overcome: the menu draws the ⌘ equivalent, and sequences appear in the footer, the palette and the Keyboard Shortcuts Overlay.

## Requirements

- **REQ-MNU-01** The macOS menu bar contains exactly these top-level menus in order: Riffle, File, Edit, View, Go, Message, Mailbox, Window, Help.
  Acceptance: Reading `NSApp.mainMenu` through the accessibility API returns those nine titles in that order.
- **REQ-MNU-02** Every menu item in this file's tables is present with the listed ⌘ shortcut, and each is bound to a GPUI `Action` that is also listed in the command palette.
  Acceptance: An integration test enumerates the menu tree and the palette registry, and every menu item's action id appears in the palette with the same shortcut.
- **REQ-MNU-03** Each menu item's enabled state matches its "Enabled when" rule.
  Acceptance: With no thread selected, Reply, Forward, Done and Move to Trash are disabled; selecting one thread enables them; Reply All is enabled only if that message has 2+ recipients.
- **REQ-MNU-04** Single-key and sequence bindings fire only when the list or reader has focus and never while a text field, composer or search field has focus.
  Acceptance: Typing "es" in a reply body inserts "es" and leaves the thread in the inbox and unstarred.
- **REQ-MNU-05** Menu shortcuts are read from the live keymap, so rebinding a command in Settings › Keyboard updates the menu immediately.
  Acceptance: Rebind Reply from ⌘R to ⌥⌘R: the Message menu shows ⌥⌘R next to Reply without relaunch, and ⌘R no longer replies.
- **REQ-MNU-06** Edit › Undo names the last action ("Undo Done", "Undo Star") and reverses it through the triage undo stack when the list or reader has focus.
  Acceptance: Press `E` on a thread, open the Edit menu: the item reads "Undo Done"; choosing it returns the thread to the inbox in Gmail.
- **REQ-MNU-07** Send exists only in the Message menu and compose context and is never exposed as an MCP tool or palette command callable by an agent.
  Acceptance: The MCP `tools/list` response contains no send, forward or redirect tool, and the Send action's handler rejects any invocation whose origin is not a human UI event.
- **REQ-MNU-08** Items for unshipped features (Snooze, Snoozed, Redirect) are absent from menus, the palette and context menus until their feature flag is enabled.
  Acceptance: In an MVP build, searching the menu tree and the palette for "Snooze" returns no results.
- **REQ-MNU-09** The Dock menu offers New Message, New Viewer Window, Sync All Accounts, Go Offline/Online, Pause/Resume Agents, and one line per account in an error or auth-expired state.
  Acceptance: With the Acme token revoked, right-clicking the Dock icon shows "Acme: sign-in expired", and clicking it opens the Acme OAuth flow.
- **REQ-MNU-10** The message-row context menu contains the items in the message-row table in that order, applies to the whole selection, and selects the clicked row first if it was not selected.
  Acceptance: With threads A and B selected, right-clicking C selects only C, and the menu's Done item reads "Done"; right-clicking A instead shows "Done (2)".
- **REQ-MNU-11** The attachment context menu offers Quick Look, Open, Open With, Save to Downloads, Save As, Save All (2+ attachments), Copy, Share, Forward Attachment, Show in Attachment Library and Show File Details.
  Acceptance: Right-clicking an attachment chip on a message with three attachments shows all eleven items; on a message with one attachment, Save All is absent.
- **REQ-MNU-12** The account context menu offers Show Only This Account, Sync Now, Pause/Resume Sync, Compose from This Account, Account Colour, Re-authenticate, Account Settings and Revoke Access and Remove, with Revoke requiring typed confirmation of the account address.
  Acceptance: Choosing Revoke Access and Remove shows a dialog whose Remove button stays disabled until the exact account address is typed.
- **REQ-MNU-13** Menus that depend on accounts (Go › Account, Mailbox › Sync Account, Empty Trash, Empty Spam, Dock error lines) rebuild within one second of an account being added, removed or changing health.
  Acceptance: Adding a fourth account makes Go › Account list it with ⌃4 within 1 s, without relaunch.
- **REQ-MNU-14** On Windows, a `≡` titlebar button and the `Alt`/`F10` keys open the same menu tree, with the App menu folded in and modifiers translated as in the Windows mapping table.
  Acceptance: On Windows 11, pressing `Alt` then `M` opens the Message menu, which shows Reply as Ctrl+R and Send as Ctrl+Enter.
- **REQ-MNU-15** Every menu command is reachable from the command palette (⌘K or Ctrl+K), which shows each command's current shortcut on the active platform.
  Acceptance: Typing "raw" in the palette lists "Raw Source ⌥⌘U" on macOS and "Raw Source Ctrl+Alt+U" on Windows.
- **REQ-MNU-16** Help › Keyboard Shortcuts (⌘/ or `?`) opens the Keyboard Shortcuts Overlay, listing every binding grouped by menu.
  Acceptance: Pressing `?` in the list opens the overlay, and its section headings match the nine menu names.
- **REQ-MNU-17** Destructive menu items (Move to Trash above 25 threads, Done All in View, Empty Trash, Empty Spam, Revoke Access) ask for confirmation, and every confirmation states the count or the account affected.
  Acceptance: Choosing Empty Trash › Deverge shows a dialog naming Deverge and the number of messages, and Cancel leaves Trash unchanged.

## References

- Apple HIG, The menu bar: https://developer.apple.com/design/human-interface-guidelines/the-menu-bar
- Apple HIG, Context menus: https://developer.apple.com/design/human-interface-guidelines/context-menus
- Apple HIG, Dock menus: https://developer.apple.com/design/human-interface-guidelines/dock-menus
- Apple, Mac keyboard shortcuts (system-reserved combinations): https://support.apple.com/en-us/102650
- Apple Mail keyboard shortcuts: https://support.apple.com/guide/mail/keyboard-shortcuts-mlhlb94f262b/mac
- Gmail keyboard shortcuts: https://support.google.com/mail/answer/6594
- Superhuman (single-key triage, ⌘K): https://superhuman.com
- Mimestream (menu structure in a native Gmail client): https://mimestream.com
- GPUI `set_menus` and `set_dock_menu` (Zed repository): https://github.com/zed-industries/zed/tree/main/crates/gpui
- Microsoft, Windows menus and context menus: https://learn.microsoft.com/en-us/windows/apps/design/controls/menus
- Microsoft, Keyboard accelerators: https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-accelerators
