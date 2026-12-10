# 09 — Keyboard and commands (KEY)

The complete default shortcut map, chords, the command palette (`Cmd-K`), the shortcut overlay (`?`), the user keymap file, keymap presets, and the mapping to Windows.

Related: triage semantics in `03-inbox-triage.md` (TRI), compose behaviour in `05-compose.md` (CMP), menu items that carry these shortcuts in `11-menus.md` (MNU), the Keyboard settings pane in `12-settings.md` (SET), the footer key hints in `10-window-layout.md` (WIN).

## Context

"Keyboard first, mouse possible" is a VISION principle, and keyboard-everything is the first thing Patrick named as what Superhuman got right. He used Superhuman for years, so its single-letter triage keys are already muscle memory. He also lives in macOS apps and in Allele, Zed and Linear, which all use a `Cmd-K` palette and a JSON keymap. The keyboard layer has to:

1. Make triage single keystrokes (`E`, `S`, `J`/`K`) with no modifier.
2. Keep every standard macOS shortcut working as a Mac user expects (`Cmd-W`, `Cmd-,`, `Cmd-Z`, `Cmd-F`), and never steal a system shortcut.
3. Put every action, including those with no key, one `Cmd-K` away.
4. Be rebindable in a plain file, in the same format GPUI apps (Zed, Allele) already use.
5. Map to Windows mechanically, with a short, explicit list of exceptions.

## Model

**Commands.** Every user action is a named command (`riffle.done`, `riffle.reply_all`, `riffle.go_to.important`). Menus (MNU), the palette, toolbar buttons, the keymap and the MCP-facing `core` actions all refer to the same command names. A command has a title, aliases (search synonyms), a category, and an *enabled-when* predicate.

**Contexts.** A binding applies in one context. The innermost focused context wins.

| Context | Active when |
|---|---|
| `Global` | always, unless a more specific context binds the same keystroke |
| `List` | the thread list has focus |
| `Reader` | the reading pane has focus |
| `Compose` | a composer (inline or window) has focus, outside its text fields |
| `TextInput` | any editable text field, including the compose body, recipients and the search box |
| `Palette` | the command palette is open |
| `Overlay` | the shortcut overlay is open |
| `Screener` | the Screener view (TRI) has focus |

Bindings with no modifier (single letters, `#`, `!`, `?`, `/`) are registered only in `List`, `Reader` and `Screener`. They never fire in `TextInput`, so typing an `e` in a reply never marks anything done.

**Notation.** `Cmd` = ⌘, `Opt` = ⌥, `Ctrl` = ⌃, `Shift` = ⇧. `G I` means press `G`, release, then press `I` (a chord). Letters are shown in upper case but mean the unshifted key unless `Shift` is written.

## Default shortcut map (macOS)

Source column: **SH** = same as Superhuman, **≠SH** = deliberately different from Superhuman (see D2), **AM** = same as Apple Mail, **MS** = same as Mimestream, **VIS** = fixed by VISION.md, **macOS** = system or Cocoa standard, **New** = Riffle's own.

### Navigation

| Action | Command | Key | Context | Source |
|---|---|---|---|---|
| Next thread | `riffle.next` | `J`, `↓` | List, Reader | SH |
| Previous thread | `riffle.previous` | `K`, `↑` | List, Reader | SH |
| Open thread | `riffle.open` | `Enter`, `O` | List | SH |
| Back to list / close panel | `riffle.back` | `Esc` | List, Reader | SH |
| Next message in thread | `riffle.next_message` | `N` | Reader | SH |
| Previous message in thread | `riffle.previous_message` | `P` | Reader | SH |
| Scroll reader down / up a page | `riffle.page_down` / `page_up` | `Space` / `Shift-Space` | Reader | macOS |
| First / last thread | `riffle.first` / `last` | `Cmd-↑` / `Cmd-↓` | List | macOS |
| Next / previous split (Important ↔ Other) | `riffle.next_split` / `previous_split` | `Tab` / `Shift-Tab` | List | SH |
| Select thread | `riffle.select` | `X` | List | SH |
| Extend selection down / up | `riffle.select_next` / `select_previous` | `Shift-J` / `Shift-K` | List | SH |
| Select all in view | `riffle.select_all` | `Cmd-A` | List | macOS |
| Move focus between sidebar, list and reader | `riffle.focus_next_pane` / `previous` | `Ctrl-Tab` / `Ctrl-Shift-Tab` | Global | New |

### Triage

| Action | Command | Key | Context | Source |
|---|---|---|---|---|
| Done (remove `INBOX`) | `riffle.done` | `E` | List, Reader | SH, VIS |
| Move back to inbox | `riffle.undone` | `Shift-E` | List, Reader | SH |
| Star / unstar | `riffle.star` | `S` | List, Reader | SH, VIS |
| Undo last action | `riffle.undo` | `U` | List, Reader | ≠SH, VIS |
| Undo last action | `riffle.undo` | `Cmd-Z` | Global | macOS |
| Redo | `riffle.redo` | `Cmd-Shift-Z` | Global | macOS |
| Toggle read / unread | `riffle.toggle_read` | `Shift-U` | List, Reader | ≠SH |
| Snooze *(Later)* | `riffle.snooze` | `Z` | List, Reader | ≠SH, VIS |
| Mute thread | `riffle.mute` | `M` | List, Reader | New |
| Apply label | `riffle.label` | `L` | List, Reader | SH |
| Move (label, then Done) | `riffle.move` | `V` | List, Reader | SH |
| Trash | `riffle.trash` | `#` | List, Reader | SH |
| Report spam | `riffle.spam` | `!` | List, Reader | SH |
| Allow sender (Screener) | `riffle.screener.allow` | `Y` | Screener | New |
| Screen out sender (Screener) | `riffle.screener.block` | `B` | Screener | New |

### Compose

| Action | Command | Key | Context | Source |
|---|---|---|---|---|
| New message | `riffle.compose` | `C` | List, Reader | SH |
| New message | `riffle.compose` | `Cmd-N` | Global | AM, macOS |
| Reply | `riffle.reply` | `R` | List, Reader | SH |
| Reply | `riffle.reply` | `Cmd-R` | Global | AM |
| Reply all | `riffle.reply_all` | `A` | List, Reader | SH |
| Reply all | `riffle.reply_all` | `Cmd-Shift-R` | Global | AM |
| Forward | `riffle.forward` | `F` | List, Reader | SH |
| Forward | `riffle.forward` | `Cmd-Shift-F` | Global | AM |
| Send | `riffle.send` | `Cmd-Enter` | Compose, TextInput (compose) | SH, MS |
| Send (Apple Mail alternate) | `riffle.send` | `Cmd-Shift-D` | Compose, TextInput (compose) | AM |
| Send and mark Done | `riffle.send_and_done` | `Cmd-Shift-Enter` | Compose, TextInput (compose) | MS |
| Send later *(Later)* | `riffle.send_later` | `Cmd-Shift-L` | Compose, TextInput (compose) | New |
| Pop out inline draft | `riffle.compose.pop_out` | `Cmd-Shift-O` | Compose, TextInput (compose) | New |
| Choose From address | `riffle.compose.from` | `Cmd-Shift-M` | Compose, TextInput (compose) | New |
| Show and focus Cc | `riffle.compose.cc` | `Cmd-Shift-C` | Compose, TextInput (compose) | SH |
| Show and focus Bcc | `riffle.compose.bcc` | `Cmd-Shift-B` | Compose, TextInput (compose) | SH |
| Attach files | `riffle.compose.attach` | `Cmd-Shift-A` | Compose, TextInput (compose) | AM |
| Toggle HTML preview | `riffle.compose.preview` | `Cmd-Opt-P` | Compose, TextInput (compose) | New |
| Bold / italic (Markdown wrap) | `riffle.compose.bold` / `italic` | `Cmd-B` / `Cmd-I` | TextInput (compose body) | macOS |
| Insert link (Markdown wrap) | `riffle.compose.link` | `Cmd-Shift-K` | TextInput (compose body) | New |
| Save draft now | `riffle.compose.save` | `Cmd-S` | Compose, TextInput (compose) | macOS |
| Discard draft | `riffle.compose.discard` | `Cmd-Shift-Delete` | Compose, TextInput (compose) | New |
| Close composer, keep draft | `riffle.compose.close` | `Esc` (inline), `Cmd-W` (window) | Compose | macOS |
| Undo send (during hold) | `riffle.undo` | `U` / `Cmd-Z` | as Undo | VIS |

### View

| Action | Command | Key | Context | Source |
|---|---|---|---|---|
| Metadata panel (headers, auth results) | `riffle.view.metadata` | `H` | List, Reader | ≠SH, VIS |
| Raw source | `riffle.view.raw_source` | `Cmd-Opt-U` | Global | AM |
| Load remote images for this message | `riffle.view.load_images` | `Cmd-Shift-I` | Reader | New |
| Show / hide sidebar | `riffle.view.sidebar` | `Ctrl-Cmd-S` | Global | macOS |
| Enter / exit full screen | system | `Ctrl-Cmd-F` | Global | macOS |
| Zoom in / out | `riffle.view.zoom_in` / `zoom_out` | `Cmd-=` / `Cmd--` | Global | macOS |
| Actual size | `riffle.view.zoom_reset` | `Cmd-Opt-0` | Global | New (D4) |
| Shortcut overlay | `riffle.shortcuts` | `?` | List, Reader, Screener | SH, Linear |
| Command palette | `riffle.palette` | `Cmd-K` | Global (including TextInput) | SH, Linear |
| Settings | `riffle.settings` | `Cmd-,` | Global | macOS |
| Sync now | `riffle.sync_now` | `Cmd-Shift-N` | Global | AM |
| Print | `riffle.print` | `Cmd-P` | Reader | macOS |

### Search

| Action | Command | Key | Context | Source |
|---|---|---|---|---|
| Focus search | `riffle.search` | `/` | List, Reader | SH |
| Focus search | `riffle.search` | `Cmd-Opt-F` | Global | AM |
| Find in open message | `riffle.find` | `Cmd-F` | Reader | macOS |
| Find next / previous | `riffle.find_next` / `find_previous` | `Cmd-G` / `Cmd-Shift-G` | Reader | macOS |
| Leave search, restore previous view | `riffle.back` | `Esc` | TextInput (search) | SH |

### Go to (chords)

| Destination | Command | Chord | Context | Source |
|---|---|---|---|---|
| Important split | `riffle.go_to.important` | `G I` | List, Reader | SH, VIS |
| Other split | `riffle.go_to.other` | `G O` | List, Reader | VIS |
| Starred | `riffle.go_to.starred` | `G S` | List, Reader | SH |
| Drafts | `riffle.go_to.drafts` | `G D` | List, Reader | SH |
| Sent | `riffle.go_to.sent` | `G T` | List, Reader | SH |
| Done (archived mail) | `riffle.go_to.done` | `G E` | List, Reader | SH |
| Agent Drafts queue | `riffle.go_to.agent_drafts` | `G A` | List, Reader | New |
| Screener (new senders) | `riffle.go_to.screener` | `G N` | List, Reader | New |
| Any label (opens picker) | `riffle.go_to.label` | `G L` | List, Reader | New |

### Account switching

| Action | Command | Key | Context | Source |
|---|---|---|---|---|
| Unified view (all accounts) | `riffle.account.all` | `Cmd-0` | Global | New |
| Account 1 to 9, in sidebar order | `riffle.account.n` | `Cmd-1` … `Cmd-9` | Global | AM (position-numbered, as Favorites) |
| Next / previous account | `riffle.account.next` / `previous` | `Cmd-Opt-→` / `Cmd-Opt-←` | Global | New |

Switching account filters the current view (Important, Other, Starred and so on) to that account. It does not change which view is shown.

## Conflict check against macOS

Each standard macOS shortcut from Apple's *Mac keyboard shortcuts* page and the Cocoa text system, and what Riffle does with it.

| macOS shortcut | System meaning | Riffle |
|---|---|---|
| `Cmd-Space`, `Ctrl-Space`, `Ctrl-Cmd-Space` | Spotlight, input source, emoji viewer | Never bound. Reserved. |
| `Cmd-Tab`, `` Cmd-` `` | Switch app, switch window | Never bound. Reserved. |
| `Cmd-H`, `Cmd-Opt-H` | Hide app, hide others | Kept. The metadata panel is the bare `H`, never `Cmd-H`. |
| `Cmd-M` | Minimise | Kept |
| `Cmd-Q`, `Cmd-W`, `Cmd-,` | Quit, close window, settings | Kept with their standard meaning |
| `Cmd-Shift-3/4/5` | Screenshots | Never bound. Reserved. |
| `Cmd-Shift-/` | Help menu search | Kept. The overlay is the bare `?` in List/Reader. |
| `Ctrl-Cmd-Q`, `Cmd-Shift-Q`, `Cmd-Opt-Esc` | Lock, log out, force quit | Never bound. Reserved. |
| `Ctrl-Cmd-F` | Full screen | Kept (system) |
| `Ctrl-↑/↓/←/→` | Mission Control, Spaces | Never bound |
| `Cmd-Opt-D` | Show/hide Dock | Never bound |
| `Cmd-C/V/X/A/Z`, `Cmd-Shift-Z` | Edit | Kept. `Cmd-A` in List selects all threads. |
| `Cmd-F/G/Shift-G`, `Cmd-E` | Find, find next/previous, use selection for find | Kept. `Cmd-E` left unbound so Cocoa's meaning stands. |
| `Cmd-B/I` | Bold / italic | Kept, as Markdown wrap (CMP L1) |
| `Cmd-Shift-C` | Show Colors panel (rich text) | Overridden in Compose only, for Cc. Riffle has no rich-text editor, so the Colors panel has no use (SH parity). |
| `Cmd-T` | Show Fonts panel | Never bound |
| `Cmd-Shift-P` | Page Setup | Kept for MNU's File menu, which is why preview uses `Cmd-Opt-P` |
| `Cmd-0` | Actual size (browsers) | Overridden for Unified view (D4). Actual size moves to `Cmd-Opt-0`. |
| `Ctrl-A/E/F/B/N/P/K/D/H/T/O/Y` | Emacs-style text editing in every Cocoa text field | Never bound. Riffle has no `Ctrl-letter` defaults, and text editing keeps these. |
| `Tab` | Focus traversal with Full Keyboard Access | Used for split switching only in List. Pane focus moves with `Ctrl-Tab`, and Tab traversal works in every other context. |

## Chords

`G` starts a chord in `List`, `Reader` and `Screener`. The second key must come within 1,500 ms. After 300 ms without a second key, the footer shows `G …` and the valid continuations (`I Important · O Other · S Starred · …`). `Esc`, the timeout, or a key with no continuation cancels the chord, and the cancelling key is discarded, not passed on. Pressing `G` then an unbound `E`-like key must never mark something Done by accident. `G` has no meaning on its own.

## Command palette (`Cmd-K`)

- **Opens everywhere,** including inside compose fields, because `Cmd-K` has no system meaning. It captures the current selection (the threads it will act on) when it opens and shows "Acting on 3 threads" in its header.
- **Searches:** every command (by title and aliases), go-to destinations, labels, accounts and saved searches. The last row is always *Search mail for "…"*, which runs the query as a mail search.
- **Empty query:** the five most recently used commands, then the most useful ones for the current context (on an open thread: Reply, Done, Star, Metadata).
- **Ranking:** each candidate gets the best match tier, then boosts:

  | Tier | Score | Example (`query` → match) |
  |---|---|---|
  | Exact title or alias | 1000 | `done` → Done |
  | Title prefix | 800 | `rep` → Reply |
  | Word-initial acronym | 600 | `sad` → **S**end **a**nd **D**one |
  | Prefix of a later word | 500 | `all` → Reply All |
  | Substring | 300 | `ply` → Reply |
  | Fuzzy subsequence | 100 − 5 × gaps | `rpl` → Reply |

  Boosts: frecency up to +200 (each use adds weight that halves every 7 days), and +100 for commands that apply to the captured selection. Ties are broken alphabetically by title, so the order is deterministic.
- **Aliases carry other clients' vocabulary:** `archive` → Done, `remind` / `later` → Snooze, `trash` / `delete` → Trash, `headers` / `source` → Metadata / Raw source, `inbox` → Important.
- **Unavailable commands** are hidden unless the query matches their title or alias exactly. Then they are shown dimmed with the reason ("Needs a selected thread").
- **Every row shows its shortcut,** so the palette teaches the keys (Superhuman and Linear do the same).
- **Keys inside the palette:** `↑`/`↓` move, `Enter` runs, `Esc` closes, and `Tab` on a label or account row runs the go-to.

## Shortcut overlay (`?`)

A sheet over the main window lists every binding in the active keymap, user overrides included, grouped as in the tables above. The section for the focused context comes first. Chords are written "G then I". Typing filters the list by action or key. `Esc` or `?` closes it.

## User keymap

- **File:** `~/Library/Application Support/Riffle/keymap.json` (macOS) and `%APPDATA%\Riffle\keymap.json` (Windows). It is a JSON array of `{ "context": "<Context>" | null, "bindings": { "<keystroke>": "<command>" | null } }`, the same shape as Zed's and Allele's keymaps (GPUI keystroke syntax: `cmd-shift-enter`, `g i` for chords). `null` as the value unbinds a default. `//` line comments are allowed.
- **Merging:** user entries override the preset per `(context, keystroke)`. Every other default stays.
- **Presets** (`base_keymap` in settings): `riffle` (default, the tables above) and `superhuman`. Like Mimestream's shortcut sets, a preset changes a fixed list of bindings:

  | Key | `riffle` | `superhuman` |
  |---|---|---|
  | `Z` | Snooze *(Later)* | Undo |
  | `U` | Undo | Toggle read / unread |
  | `H` | Metadata panel | Snooze (Superhuman's Remind Me) |
  | `I` | (unbound) | Metadata panel |
  | `Shift-U` | Toggle read / unread | (unbound) |
  | `M` | Mute | (unbound) |
  | `Shift-M` | (unbound) | Mute |

- **Live reload:** saving the file applies it within one second, without a restart.
- **Errors:** an unparseable file leaves the previous keymap in force. An unknown command or context skips that entry. Both show a banner naming the line, and the rest of the file applies.
- **Settings → Keyboard** (SET) edits the same file. It shows every command with its bindings, records a new keystroke, and warns about a conflict in the same context before saving.

## Windows mapping

The rule: `Cmd` → `Ctrl`, `Opt` → `Alt`, `Shift` → `Shift`. Keys with no modifier, and chords, are unchanged. Windows treats `Ctrl+Alt` as AltGr on many European layouts, which types characters such as `@` and `€`, so no Windows default may use `Ctrl+Alt`. Every macOS binding that would map to one, or that would clash with Windows, has an explicit Windows binding:

| Action | macOS | Windows |
|---|---|---|
| Toggle HTML preview | `Cmd-Opt-P` | `Ctrl+Shift+P` (free: Windows apps put Page Setup on no shortcut, so MNU gives it none on Windows) |
| Raw source | `Cmd-Opt-U` | `Ctrl+U` (browser view-source convention) |
| Focus search | `Cmd-Opt-F` | `Ctrl+E` (Outlook convention) |
| Actual size | `Cmd-Opt-0` | `Ctrl+Shift+0` |
| Next / previous account | `Cmd-Opt-→/←` | `Ctrl+PageDown` / `Ctrl+PageUp` (tab-switch convention). `Ctrl+Shift+→` stays word selection in text fields. |
| Show / hide sidebar | `Ctrl-Cmd-S` | `Ctrl+Shift+S` |
| Full screen | `Ctrl-Cmd-F` | `F11` |
| Hide app | `Cmd-H` | none (no Windows equivalent) |
| Minimise | `Cmd-M` | system (`Win+↓`) |
| Quit | `Cmd-Q` | `Ctrl+Q` and `Alt+F4` |
| Move focus between panes | `Ctrl-Tab` | `F6` / `Shift+F6` (Windows pane convention) |

Never bound on Windows: `Ctrl+Alt+Del`, `Ctrl+Shift+Esc`, `Alt+Tab`, `Alt+F4` (other than Quit), `Alt+Space`, `Ctrl+Esc`, any `Win+` combination, `F10`, and `Alt+letter` (menu access keys).

## Decisions

- **D1. Single-letter triage keys, as in Superhuman.**
  - *Rejected:* modifier-only keys in the Apple Mail style (`Cmd-Ctrl-A` to archive). Too slow for triage to zero, and against the persona.
  - *Rejected:* Gmail's web set (`E` archive, `#` delete). It mostly overlaps with Superhuman already, and where the two differ Patrick's memory is Superhuman's.
- **D2. VISION's `U` = Undo, `Z` = Snooze, `H` = Metadata, over Superhuman's `Z` = Undo, `H` = Remind, `U` = Read.** VISION.md fixes these keys. They read well (U for Undo, H for Headers) and serve the "developer's view of a message" goal.
  - *Rejected:* matching Superhuman exactly by default. It would contradict VISION, and those keys are also covered by the `superhuman` preset.
  - Whether the default should be the `superhuman` preset instead is a decision only Patrick can make (listed in the report back).
- **D3. A palette with tiered ranking and frecency** (Linear and Superhuman).
  - *Rejected:* pure fuzzy scoring (VS Code style). It ranks `Reply` and `Reply All` unpredictably for short queries.
  - *Rejected:* recency-only ordering. It hides commands the user has never run.
- **D4. `Cmd-0` = Unified and `Cmd-1`…`9` = account N.**
  - *Rejected:* `Ctrl-1`…`9`. It maps to Spaces on macOS when enabled, and on Windows has no translation free of the Cmd→Ctrl rule.
  - Cost: Actual size moves to `Cmd-Opt-0`.
- **D5. A JSON keymap in Zed's shape.** GPUI already parses this keystroke syntax and context model, and Patrick knows the format from Allele.
  - *Rejected:* a settings-UI-only keymap (Superhuman allows no remapping at all, and Patrick wants settings he can version).
  - *Rejected:* a TOML keymap (a second format to learn).
- **D6. Chord prefix `G` with a 1,500 ms window.**
  - *Rejected:* Vim-style unbounded pending state. It leaves the app in a mode the user cannot see.
  - *Rejected:* 1,000 ms (Superhuman feel). It is too short for a first-week learner who reads the footer hint.
- **D7. Send always needs a modifier.**
  - *Rejected:* allowing single-key Send in a user keymap. A stray keystroke would send mail, which cannot be taken back once the undo window ends.

## Limitations and how they are overcome

- **Non-US keyboard layouts.** `#`, `!`, `?` and `/` sit on different keys, or need `AltGr`, on many layouts. Superhuman documents the same problem. Overcome by binding by the character produced, not the physical key, so `?` works wherever the layout puts it. Every such command is also in the palette and the menus.
- **WebView focus (if RDR picks WKWebView).** A WebView in the reader takes key events, so single-letter keys would stop working while it has focus. Overcome by the RDR requirement that the reader forwards unhandled keys to GPUI. If the spike cannot meet it, the `Reader` context bindings fall back to the List focus model: the reader is never focused for keys, and only `Tab`/click into it scrolls.
- **Discoverability of single-letter keys.** Overcome by the footer hints (WIN), the palette showing a shortcut on every row, and the `?` overlay.
- **Windows has no `Cmd` key.** Overcome by the mechanical mapping, with an explicit exception table checked by a test (REQ-KEY-17).

## Requirements

- **REQ-KEY-01** Every user-facing action is a named command reachable from the command palette, including actions that have no default key.
  Acceptance: A test lists all registered commands and finds each one when its exact title is typed into the palette.
- **REQ-KEY-02** The default keymap binds exactly the keys in this file's tables, in the contexts listed.
  Acceptance: A test loads the `riffle` preset and compares every binding to a fixture generated from these tables, with zero differences.
- **REQ-KEY-03** No two default bindings share the same keystroke in the same context.
  Acceptance: A test over the default preset and the `superhuman` preset finds no duplicate `(context, keystroke)` pairs.
- **REQ-KEY-04** No default binding uses a shortcut marked "Never bound" or "Reserved" in the macOS conflict table.
  Acceptance: A test checks every default macOS binding against the reserved list and finds no match.
- **REQ-KEY-05** Single-key bindings (no modifier) never fire while a text input has focus.
  Acceptance: Typing "ejsur#!?/g" into the compose body inserts those characters and changes no thread state or view.
- **REQ-KEY-06** `E`, `S`, `U`, `J` and `K` act on the focused thread in List and Reader within one frame of the key press.
  Acceptance: With 1,000 threads loaded, `E` removes the row and focuses the next thread in under 16 ms of UI time, measured by the frame timer.
- **REQ-KEY-07** `G` starts a chord that resolves with the second key within 1,500 ms. After 300 ms the footer shows the valid continuations.
  Acceptance: `G` then `I` within 1 s opens Important. Holding after `G` shows the hint at 300 ms (±50 ms). `G` then nothing for 2 s returns to normal with no action.
- **REQ-KEY-08** A chord cancelled by `Esc`, timeout or an unmapped key discards the cancelling key instead of passing it on.
  Acceptance: With thread 5 focused, `G` then `J` (no `G J` chord exists) leaves focus on thread 5. The `J` is not passed on as Next thread.
- **REQ-KEY-09** `Cmd-K` opens the palette in every context, including text inputs, and captures the current selection, shown as "Acting on N threads".
  Acceptance: Select 3 threads, press `Cmd-K`, and the header shows "Acting on 3 threads". Running Done from it removes all three.
- **REQ-KEY-10** Palette results are ranked by the tier table plus frecency and context boosts, with alphabetical tie-break.
  Acceptance: A unit test with fixed usage history gives `sad` → Send and Done first, `rep` → Reply before Reply All, and identical order across 100 runs.
- **REQ-KEY-11** Palette aliases map other clients' terms onto Riffle commands (`archive` → Done, `remind` → Snooze, `headers` → Metadata).
  Acceptance: Typing `archive` puts Done as the first result.
- **REQ-KEY-12** The palette shows the bound shortcut on every command row, taken from the active keymap, user overrides included.
  Acceptance: After rebinding Done to `D` in `keymap.json`, the Done row shows `D`.
- **REQ-KEY-13** The palette returns results for any query within 16 ms with 2,000 indexed entries (commands, labels, accounts, saved searches).
  Acceptance: A benchmark over 2,000 synthetic entries reports p95 query time under 16 ms on an M1 machine.
- **REQ-KEY-14** `?` opens an overlay listing every active binding, grouped by category, with the focused context's section first. Typing filters it.
  Acceptance: Pressing `?` in the Reader shows the Reader-relevant section first, and typing "star" leaves only the Star rows.
- **REQ-KEY-15** The user keymap at the platform path overrides the preset per `(context, keystroke)`, and `null` unbinds.
  Acceptance: A file binding `"d": "riffle.done"` in List and `"e": null` makes `D` mark done and `E` do nothing, with every other default unchanged.
- **REQ-KEY-16** Saving `keymap.json` applies it within 1 s without restart. A malformed file keeps the previous keymap and shows a banner naming the error line.
  Acceptance: Saving invalid JSON shows the banner with the line number, and the old bindings still work. Fixing it clears the banner within 1 s.
- **REQ-KEY-17** On Windows, bindings map `Cmd`→`Ctrl` and `Opt`→`Alt`, the explicit exception table takes precedence, and no default uses `Ctrl+Alt`.
  Acceptance: A test that generates the Windows keymap finds no `ctrl-alt` keystroke and matches every row of the exception table.
- **REQ-KEY-18** Bindings with no modifier match by the character produced by the active keyboard layout, not by physical key position.
  Acceptance: On a German layout, `Shift-ß` (which types `?`) opens the shortcut overlay.
- **REQ-KEY-19** Send, Send and Done, and Send later cannot be bound to a keystroke without a `Cmd` (Windows `Ctrl`) modifier. Such entries are rejected with a banner.
  Acceptance: A keymap entry `"s": "riffle.send"` in Compose is ignored, and the banner says Send requires a modifier.
- **REQ-KEY-20** The `superhuman` preset differs from `riffle` only in the bindings listed in the preset table.
  Acceptance: A test diffing the two presets finds exactly the seven listed keys changed.
- **REQ-KEY-21** Settings → Keyboard records a new keystroke for any command, warns when it conflicts with another binding in the same context, and writes the result to `keymap.json`.
  Acceptance: Recording `S` for Mute warns "S is Star in List", and confirming writes both entries to `keymap.json`.
- **REQ-KEY-22** Every menu item that has a binding shows the same keystroke the keymap resolves for it, including user overrides.
  Acceptance: After rebinding Reply All to `Cmd-Opt-R`, the Message menu shows `⌥⌘R` beside Reply All.
- **REQ-KEY-23** `Cmd-0` shows the unified view and `Cmd-1`…`Cmd-9` filter the current view to the account at that position in the sidebar.
  Acceptance: With three accounts, `Cmd-2` in Important shows only the second account's Important threads, and `Cmd-0` shows all three again.

## References

- Superhuman, Speed Up With Shortcuts: https://help.superhuman.com/hc/en-us/articles/45191759067411-Speed-Up-With-Shortcuts
- Superhuman, Shortcuts and Cmd+K: https://help.superhuman.com/article/478-superhuman-command
- Superhuman, Desktop Shortcuts: https://help.superhuman.com/hc/en-us/articles/43658258433299-Desktop-Shortcuts
- Mimestream, keyboard shortcuts and shortcut sets (Default, Apple Mail, Gmail): https://mimestream.com/help/user-guide/keyboard-shortcuts
- Mimestream, navigating between messages: https://mimestream.com/help/user-guide/navigating-between-messages
- Linear, navigating Linear (command menu, `?`): https://linear.app/enablement/guide/navigating-linear
- Linear changelog, the command menu: https://linear.app/changelog/2019-12-18-new-command-menu
- Linear changelog, keyboard shortcuts help: https://linear.app/changelog/2021-03-25-keyboard-shortcuts-help
- Apple, Mac keyboard shortcuts: https://support.apple.com/en-us/102650
- Apple Mail keyboard shortcuts: https://support.apple.com/guide/mail/keyboard-shortcuts-mlhlb94f262b/mac
- Apple Human Interface Guidelines, keyboards: https://developer.apple.com/design/human-interface-guidelines/keyboards
- Zed, key bindings (GPUI keymap format and contexts): https://zed.dev/docs/key-bindings
- Microsoft, keyboard shortcuts in Windows: https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec
- AltGr and `Ctrl+Alt` on Windows: https://en.wikipedia.org/wiki/AltGr_key
