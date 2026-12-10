# 10 — Window and layout (WIN)

Status: draft for review, 2026-12-10. Prefix `WIN`. Related: `11-menus.md` (MNU), `13-appearance.md` (APP tokens and density), `03-inbox-triage.md` (TRI views), `05-compose.md` (CMP), `09-keyboard-commands.md` (KEY, the authoritative keymap). Design frames: `Window — Unified Inbox`, `Window — Thread Reading`, `Window — Empty, Loading, Offline States`, `Compose — New Message`, `Compose — Reply Inline`.

## Context

The window is where *keyboard first, calm, fail visibly* (VISION.md) become pixels. Patrick's references pull two ways:

- **Superhuman** has a single list that becomes a full-width thread on `Enter`. Focus stays on one thing, and the keyboard always knows where it is.
- **Mimestream and Apple Mail** use a classic three-pane layout (sidebar, list, reader), which feels native on a wide Mac display and suits machine mail you skim rather than read.

Riffle ships **three-pane by default, and the reader can be hidden** (`View › Reader › Off`) for the Superhuman mode. In that mode `Enter` opens the thread full-width and `Esc` returns to the list. The same window serves both, so nothing about triage changes between them.

### Anatomy (Comfortable density, 1440 × 900 window)

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│ ● ● ●   [✎]        │ Important · 12   [⌕ Search mail  /]   ⚠ 2 │ ✓ ☆ ⏰ ↩ ↩↩ ↪ ⋯ ⓘ │ 52 pt unified toolbar
├────────────────────┼─────────────────────────────────────────┼───────────────────┤
│ VIEWS              │ ▍● Acme Legal    Contract for signature  │ Contract for sig… │
│  ⚑ Critical     2  │   ● GitHub       Review requested: #412   │ Acme Legal <…>    │
│  ★ Important   12  │   ● Stripe       Invoice paid             │ to me · 09:14     │
│  ◦ Other       48  │   ⋯ 14 CI notifications (bundled)         │                   │
│  ⚙ Notifications   │                                           │  body…            │
│  ▤ Feed            │                                           │                   │
│  ? Screener     3  │                                           │                   │
│  ✎ Agent drafts 1  │                                           │                   │
│ ACCOUNTS           │                                           │                   │
│  ▍Personal  ✓      │                                           │                   │
│  ▍Deverge   ⟳      │                                           │                   │
│  ▍Acme      ⚠ auth │                                           │                   │
├────────────────────┴─────────────────────────────────────────┴───────────────────┤
│ E Done  S Star  R Reply  J/K Move  H Headers  ⌘K Commands   │ ⟳ 30 s · Bob: 3 labelled │ 28 pt footer
└──────────────────────────────────────────────────────────────────────────────────┘
   sidebar 232 pt          list 400 pt                         reader flexible
```

## Window chrome

- **Unified titlebar and toolbar.** A single 52 pt band; there is no separate title strip. In GPUI this is `TitlebarOptions { appears_transparent: true, traffic_light_position: Some(point(px(18.), px(18.))) }`, which centres the traffic lights in the band (as Mimestream and Apple Mail do on macOS 14 and later).
- **The toolbar is segmented by pane.** Each segment sits over the column it acts on (Apple's guidance for split views):
  - **Sidebar segment:** traffic lights, then the Compose button (`✎`, ⌘N).
  - **List segment:** view title with count, the search field (`/` focuses it), and the Critical chip (red; visible from every view, and clicking it opens Critical).
  - **Reader segment:** Done, Star, Snooze (hidden until snooze ships), Reply, Reply All, Forward, More (`⋯`), and Metadata (`ⓘ`, `H`).
- **The window title** (VoiceOver, Window menu, Mission Control) is `<View> — Riffle`, for example `Important — Riffle`. A thread window uses the subject.
- **Dragging:** every empty toolbar region drags the window; double-click follows the system "double-click title bar to" setting (zoom or minimise).

## Columns and resizing

| Column | Default | Min | Max | Collapsible | Notes |
|---|---|---|---|---|---|
| Sidebar | 232 pt | 180 pt | 320 pt | Yes (⌃⌘S) | Views, then accounts; per-account folders/labels on disclosure |
| List | 400 pt | 300 pt | 600 pt | No | Virtualised; row height from APP density |
| Reader | flexible | 420 pt | none | Yes (`View › Reader › Off`) | Message body capped at 720 pt readable width, centred |

- Dividers are 1 pt `border.subtle` hairlines with an 8 pt invisible hit area. The pointer becomes a resize cursor. Double-clicking a divider restores that column's default width.
- Column widths persist per window and are restored at launch.
- **Narrowing the window** is handled in order:
  1. Below 232 + 400 + 420 + 2 = 1054 pt, the sidebar auto-collapses into a 52 pt icon rail (view icons with counts as badges).
  2. Below 52 + 300 + 420 = 772 pt, the layout switches to **stacked mode**: one pane at a time, as in Superhuman's list → thread. `Enter` opens and `Esc` goes back.
  3. Widening the window reverses each step. The person's explicit collapse choices are remembered separately from the automatic ones.
- **Reader position:** Right (default), Below (list on top at 40 %, reader below, for portrait or narrow displays), or Off (stacked mode at any width).

## Minimum sizes

| Window | Minimum | Default | Rationale |
|---|---|---|---|
| Main (viewer) | 640 × 480 pt | 1280 × 800 pt, centred on the active screen | 640 pt fits stacked mode with a 300 pt list and 340 pt of margins and toolbar |
| Thread window | 480 × 400 pt | 820 × 760 pt | Reader-only, 720 pt body plus padding |
| Compose window | 520 × 400 pt | 720 × 640 pt | Recipient fields plus 8 body lines at 14 pt |
| Settings | 680 × 480 pt (fixed width) | 680 × content height | macOS settings convention: fixed width, height per pane |

## Compose: window and inline

- **New message (⌘N)** opens a separate compose window, cascading 24 pt from the last. Any number may be open. This matches Apple Mail and Mimestream, and it lets Patrick look things up in the main window while writing.
- **Reply, Reply All and Forward** open **inline** at the bottom of the reader, under the message being replied to, as Superhuman and Gmail do. `⇧⌘O` ("Open in Window") pops an inline draft out into a compose window with its content, cursor and attachments intact. Popping back in is not offered, to keep the draft-ownership rules simple.
- **Stacked mode:** an inline reply takes the full width of the stacked reader.
- **Full screen:** compose windows do not open a new Space. They appear as a centred 720 pt card over a 48 % scrim inside the full-screen window (`Compose — New Message` frame, card style), dismissed with ⌘W.
- **Closing:** closing a compose window or inline reply with content saves it as a Gmail draft, with no prompt (Mimestream behaviour). An empty draft is discarded silently. `⌘⇧⌫` discards a draft, with a 6 s undo toast.
- Send, undo-send and signature rules are in CMP; the window only hosts them.

## Multiple windows

- **File › New Viewer Window (⌥⌘N)** opens another main window with its own view, selection and column widths. It shares the account and sync state.
- **Open Thread in New Window (⌥⏎, or double-click a row)** opens a reader-only thread window. Triage keys work in it. After `E` (Done) the thread window closes, and focus returns to the window it came from.
- **No in-app tabs, and native window tabbing is disabled** (`NSWindow.allowsAutomaticWindowTabbing = false`). See Decisions.
- **State restoration:** on relaunch Riffle restores every open viewer window, thread window and compose window: frame, view, selection and draft content (compose state comes from the local draft store, so this works even offline).

## Full screen

- Native full screen (⌃⌘F, or the green traffic light) uses the system animation and its own Space.
- In full screen the toolbar stays visible; it does not auto-hide, because the search field and the Critical chip must stay reachable. The footer stays as well.
- Thread windows opened in full screen appear as a card overlay (as compose does), not as a new Space.
- macOS 15 window tiling (Fill, Centre, halves) works because Riffle uses standard NSWindow frames. Thread windows tile beside the main window for side-by-side reading.

## Footer: shortcut and status bar

The footer is 28 pt, coloured `bg.sidebar`, and on by default (`View › Show Shortcut Bar`, ⌥⌘/). It has two halves:

- **Left, context shortcuts:** 4–7 key hints for the focused pane, read from the live keymap (KEY), so a rebound key shows its new binding. Sidebar, list, reader, compose and palette each have their own set. Hints are clickable and run the action.
- **Right, status:**
  - Sync state for all accounts (`⟳ 30 s` when healthy, `✓ synced 09:14`, `⚠ 1 account needs attention`).
  - The offline badge.
  - The last agent action from the MCP audit log ("Bob via MCP: labelled 3"), which opens Agent Activity when clicked.

## States

Every state has a frame in `Window — Empty, Loading, Offline States`. States never block the keyboard: triage keys stay live wherever a list is visible.

| State | Where | What the person sees | Keys |
|---|---|---|---|
| **No accounts** | Whole window | Centred onboarding card: "Add your first account", with Google, Microsoft and Other provider buttons (`Onboarding — Add Account` frame) | `⏎` adds Google |
| **Inbox zero** | List | Centred: "All clear", the time the view was last emptied, and a line pointing to the next view with mail ("Other has 48 · G O") | `G O` |
| **Empty view** (not inbox) | List | One line: "Nothing in Screener", plus a one-sentence description of what the view collects | none |
| **Nothing selected** | Reader | Neutral `bg.window` with the view's count, plus the hint "J/K to move · ⏎ to open" in `text.tertiary` | none |
| **First sync** | List | Skeleton rows (static, no shimmer, as *calm* requires) plus a per-account progress line: "Deverge: 1,240 of 8,000 threads". Rows appear as they arrive, newest first | Triage works on loaded rows |
| **Loading more** | List bottom | A 24 pt spinner row, shown only after 300 ms | none |
| **Loading thread** | Reader | The header (from the list cache) renders at once; the body area shows a spinner after 300 ms | `Esc` |
| **Provider error** | Banner at top of list | `warning.text` banner: "Gmail returned an error for Deverge (503). Retrying in 20 s." with Retry and Details buttons | `⇧⌘N` (Sync All) retries now |
| **Rate limited** | Same banner | "Gmail rate limit for Deverge: sync paused 60 s" | none |
| **Offline** | Footer badge plus a one-line list banner | "Offline: actions are queued and will sync when you're back." Cached mail stays readable; Done, Star and label changes apply locally and queue; Send queues to the outbox with a visible count | All triage keys |
| **Auth expired** | Account row in the sidebar (`⚠ auth`), plus a banner when that account's mail is in view | `critical.tint` banner: "Acme's sign-in expired. Press ⏎ to re-authenticate." The rest of the accounts keep syncing | `⏎` on the banner, or `Mailbox › Re-authenticate` |
| **Account sync disabled** | Sidebar | Account row dimmed with the label "paused" | none |

## Focus and keyboard

- One pane has focus at a time, shown by the selected row using `bg.row.selected` (focused) or `bg.row.selected.inactive` (unfocused) from APP.
- `Tab` and `⇧Tab` cycle sidebar → list → reader. `Esc` in the reader returns focus to the list.
- Focus never sits on an invisible pane; collapsing a pane moves its focus to the list.
- An HTML body rendered by an embedded web view (if the RDR spike chooses WKWebView) must hand single-key shortcuts back to GPUI. See Limitations.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Default layout | Three-pane, with the reader collapsible to Superhuman stacked mode | Superhuman stacked only (wastes a wide display for skim-reading machine mail); three-pane only (loses the focused mode Patrick is used to) |
| Titlebar | Unified 52 pt toolbar with inset traffic lights | Standard titlebar plus a separate toolbar (costs 28 pt and looks dated); fully custom chrome with drawn traffic lights (non-native, and breaks window tiling and full-screen behaviour) |
| Tabs | None; multiple windows instead | Native NSWindow tabs (GPUI does not expose a tab bar API, a tab per mailbox duplicates the sidebar, and threads are short-lived); in-app browser-style tabs (Superhuman has none, and it adds a second navigation model next to views) |
| Compose for new mail | Separate window | Inline-only like Superhuman (you cannot read and write at once on a large display); a sheet (modal, blocks triage) |
| Compose for replies | Inline, with pop-out | Always a window (loses thread context, more windows to manage) |
| Footer | Always-on shortcut and status bar | Shortcuts only in a `?` overlay (VISION requires "the footer always shows them"); status in the toolbar (crowds the toolbar) |
| Loading visuals | Static skeleton rows | Shimmer animation (motion with no information, against *calm*); a blocking full-window spinner (VISION: never a silent stall, and triage stays available) |
| Narrow windows | Auto-collapse in order (sidebar, then stacked) | A fixed large minimum size (breaks half-screen tiling on a 13" laptop) |

## Limitations and how they are overcome

- **GPUI accessibility is immature.** VoiceOver support for custom-drawn GPUI views is limited compared with AppKit. Overcome: every interactive element is given an accessible role and label through GPUI's accessibility hooks as they land, and the list exposes the row's sender, subject, account and class as a single label. Until full support lands, the footer and menus (native NSMenu) give a complete keyboard path. This is tracked as a PLT risk.
- **A WKWebView reader would sit above the GPUI scene.** The command palette and popovers could not draw over it, and it would take keyboard focus. Overcome:
  - Overlays that intersect the reader temporarily snapshot the web view to an image and hide it.
  - A key-forwarding script returns unmodified keys to GPUI unless a text field inside the mail has focus.
  - Blitz avoids the problem entirely if the spike selects it.
- **Window frame autosave across multiple displays** can restore a window off-screen. Overcome: on restore, any frame not at least 50 % on a connected screen is moved to the main screen at its default size.
- **Full-screen apps cannot show a second window in the same Space** the way Riffle needs for compose. Overcome: compose and thread views become in-window card overlays in full screen.
- **Windows has no unified titlebar API.** Overcome: on Windows, GPUI draws the 52 pt band itself, with the caption buttons on the right and the menu button on the left (see MNU Windows mapping). The column layout is identical.

## Requirements

- **REQ-WIN-01** The main window uses a single unified titlebar/toolbar band 52 pt tall (Comfortable density), with the traffic lights vertically centred in it.
  Acceptance: A screenshot of the main window shows no separate title strip, and the traffic lights' centre lies 26 ± 1 pt from the top edge.
- **REQ-WIN-02** Toolbar controls are grouped over the column they act on: Compose over the sidebar; view title, search field and Critical chip over the list; thread actions over the reader.
  Acceptance: Resizing the list column moves the search field with the list segment, and the thread action buttons stay aligned to the reader's left edge.
- **REQ-WIN-03** The Critical chip shows the count of unhandled Critical-class threads from every view, and clicking it opens the Critical view.
  Acceptance: With 2 Critical threads and the Feed view selected, the toolbar shows a red chip "2"; clicking it selects Critical and lists those 2 threads.
- **REQ-WIN-04** Sidebar, list and reader columns use the default, minimum and maximum widths in the column table, resize by dragging the divider, and reset to the default on divider double-click.
  Acceptance: Dragging the sidebar divider stops at 180 pt and 320 pt; double-clicking it returns the sidebar to 232 pt.
- **REQ-WIN-05** Column widths, collapse state and reader position persist per window across relaunch.
  Acceptance: Set the list to 480 pt and the reader to Below, quit, relaunch: the same window reopens with list 480 pt and the reader below.
- **REQ-WIN-06** Narrowing the window collapses the sidebar to an icon rail below 1054 pt and switches to stacked single-pane mode below 772 pt, reversing as the window widens.
  Acceptance: Resizing from 1300 to 1000 pt shows the icon rail; resizing to 700 pt shows stacked mode, where `Enter` opens the thread full-width and `Esc` returns to the list.
- **REQ-WIN-07** The main window cannot be resized below 640 × 480 pt, compose windows below 520 × 400 pt, and thread windows below 480 × 400 pt.
  Acceptance: Dragging each window's corner inward stops at exactly those dimensions.
- **REQ-WIN-08** ⌘N opens a new compose window; Reply, Reply All and Forward open an inline composer in the reader; ⇧⌘O moves an inline draft into a compose window, keeping its content, cursor position and attachments.
  Acceptance: Start an inline reply with text and one attachment, press ⇧⌘O: a compose window opens with identical text, the cursor at the same offset, and the attachment present; the inline composer is gone.
- **REQ-WIN-09** Closing a compose window or inline reply that has content saves a Gmail draft without a confirmation prompt; closing an empty one discards it.
  Acceptance: Type one word in a new compose window and press ⌘W: no dialog appears, and the draft is visible in Gmail web's Drafts within one sync interval.
- **REQ-WIN-10** File › New Viewer Window opens an independent main window, and Open Thread in New Window (⌥⏎ or double-click) opens a reader-only thread window in which triage keys work.
  Acceptance: Open a thread window, press `E`: the thread is Done in Gmail, the thread window closes, and the originating window regains focus.
- **REQ-WIN-11** Riffle disables native window tabbing and offers no in-app tabs.
  Acceptance: View › Show Tab Bar does not appear, and the Window menu has no Merge All Windows item.
- **REQ-WIN-12** In native full screen the toolbar and footer stay visible, and compose and thread windows open as centred card overlays inside the full-screen window rather than in new Spaces.
  Acceptance: In full screen, ⌘N shows a 720 pt compose card over a scrim in the same Space, and Mission Control shows no additional Space.
- **REQ-WIN-13** The footer shows 4–7 shortcut hints for the focused pane, read from the live keymap, and the hints update when focus moves or a binding changes.
  Acceptance: Rebind Done from `E` to `Y` in Settings › Keyboard: the list footer immediately shows "Y Done"; focusing compose replaces the hints with compose ones.
- **REQ-WIN-14** The footer's right side shows aggregate sync state, the offline badge, and the most recent agent audit-log entry, which opens Agent Activity when clicked.
  Acceptance: After an MCP client labels 3 messages, the footer reads "<client> via MCP: labelled 3" within 2 s, and clicking it opens the Agents — Activity & Audit Log view.
- **REQ-WIN-15** First sync shows static skeleton rows and per-account progress counts, and loaded rows are triageable before sync completes.
  Acceptance: During a fresh sync of an 8,000-thread account, the progress line updates at least every 2 s, and pressing `E` on a loaded row marks it Done.
- **REQ-WIN-16** When the network is unavailable, an offline badge and banner appear within 5 s, cached mail stays readable, and triage actions apply locally and are queued.
  Acceptance: Turn Wi-Fi off, press `E` on three threads: they leave the list, the footer shows "Offline · 3 queued", and after reconnecting all three are archived in Gmail within one sync interval.
- **REQ-WIN-17** An account whose token has expired shows `⚠ auth` on its sidebar row and a banner over its mail that re-authenticates on `⏎`, while other accounts keep syncing.
  Acceptance: Revoke the Acme token at myaccount.google.com: within one sync interval the Acme row shows `⚠ auth`, other accounts' last-sync times keep advancing, and `⏎` on the banner opens the OAuth flow.
- **REQ-WIN-18** Provider errors and rate limits show a non-blocking banner with the account, the HTTP status or reason, and an automatic retry countdown.
  Acceptance: Injecting a 503 from the Gmail mock shows "Gmail returned an error for <account> (503). Retrying in N s", and the list stays scrollable and triageable.
- **REQ-WIN-19** Inbox zero shows "All clear", the time the view was emptied, and a pointer to the next non-empty view with its shortcut.
  Acceptance: Clearing Important while Other has 48 threads shows "All clear" and "Other has 48 · G O"; pressing `G O` opens Other.
- **REQ-WIN-20** On relaunch Riffle restores every open viewer, thread and compose window with its frame, view, selection and draft content, and moves any window frame that is less than 50 % on-screen onto the main display.
  Acceptance: With two viewers and one compose window open, quit, relaunch: all three reappear with the same content; after unplugging the external display, the windows that were on it open on the built-in display.
- **REQ-WIN-21** `Tab` and `⇧Tab` cycle focus between the visible panes, and the focused pane's selection uses the focused selection colour while the others use the inactive colour.
  Acceptance: Pressing `Tab` from the list moves focus to the reader, and the list row's background changes from `bg.row.selected` to `bg.row.selected.inactive`.

## References

- Apple HIG, Windows: https://developer.apple.com/design/human-interface-guidelines/windows
- Apple HIG, Toolbars: https://developer.apple.com/design/human-interface-guidelines/toolbars
- Apple HIG, Sidebars: https://developer.apple.com/design/human-interface-guidelines/sidebars
- Apple HIG, Split views: https://developer.apple.com/design/human-interface-guidelines/split-views
- Apple HIG, Going full screen: https://developer.apple.com/design/human-interface-guidelines/going-full-screen
- GPUI `TitlebarOptions` and `WindowOptions` (Zed repository): https://github.com/zed-industries/zed/tree/main/crates/gpui
- Mimestream (unified toolbar, three-pane, compose windows): https://mimestream.com
- Superhuman (stacked list → thread, inline reply, footer hints): https://superhuman.com
- Apple Mail User Guide (viewer windows, reader positions): https://support.apple.com/guide/mail/welcome/mac
- Linear (single-key navigation feel, calm empty states): https://linear.app
