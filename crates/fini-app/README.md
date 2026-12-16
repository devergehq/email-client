# fini-app

The GPUI application: the only crate that depends on gpui (14 "Crate layout").
The shell (window, keymap, menus, theme) is owned by **build-app-shell**;
each feature area is owned by its own worker and lives in files no one else
edits.

## Areas: where files go

| Area | Logic (no GPUI) | Drawing | Spec |
|---|---|---|---|
| compose | `src/compose/` | `src/views/compose/` | CMP (07) |
| search | `src/search/` | `src/views/search/` | SRC |
| attachments | `src/attachments/` | `src/views/attachments/` | ATT |
| settings | `src/settings/` | `src/views/settings/` | SET (12) |
| reader view | `src/reader/` | `src/views/reader/` | RDR (04) |
| inbox / triage views | `src/inbox/` | `src/views/main/` (`MainView::list`, the one list renderer) | TRI (03) |

Each area's `mod.rs` defines one type implementing `areas::Area`. Add
submodules inside your own directories only. Tests go in
`tests/<area>*.rs`, one file per area, so test files never collide either.

## The one registration point

`src/areas/mod.rs` → `areas::all()` lists every area, one line each, and
already contains all six. `src/lib.rs` and `src/views/mod.rs` already carry
each area's `mod` line. A new area (not one of the six) adds one line in each
of those three places; nothing else in the shell changes.

An `Area` has three hooks, all optional:

- `run(&mut self, w, cmd, arg) -> bool`: handle a 09 command id. Areas are
  asked **before** the shell, so returning `true` replaces the shell's
  placeholder for that command (the shell's `fini.send` only closes the
  host, for example).
- `render(&self, slot, w, cx) -> Option<AnyElement>`: draw `Slot::List`,
  `Slot::Reader`, `Slot::Compose` or `Slot::Overlay`. `None` keeps the shell's
  drawing.
- `menu_state(&self, w, &mut MenuState)`: add facts the menus' "Enabled
  when" rules read.

## Commands and keys

09 owns every key and command id (D29). The keymap (`src/keymap/`) is parsed
from 09's tables at build time, so every binding in 09 already resolves to its
command id, and every unbound id in 09's registry is in the palette. Keys,
menu items, the palette, footer hints and context menus all end in
`WindowModel::run_arg(cmd, arg)`, which asks the areas and then the shell. To
make a key work, implement its command in your area's `run`; never edit the
keymap. User overrides come from `keymap.json` (REQ-KEY-15).

## Shell modules (build-app-shell)

| Module | What |
|---|---|
| `app.rs` | GPUI glue: global state, keystroke interceptor, menu bar and Dock sync, window options, requests |
| `areas/` | the `Area` trait and `all()` |
| `commands.rs` | command registry, titles, categories, aliases, unshipped list |
| `keymap/` | 09's keymap: parse, contexts, resolution, chords, user file, checks |
| `menus/` | 11's menu tree and "Enabled when" predicates, Dock and context menus |
| `palette.rs` | palette ranking and frecency |
| `platform/` | traits fini-platform does not have yet (spell check) |
| `spec.rs` | compile-time readers of 09 and 11 |
| `state/` | mailbox (fixture until wired to fini-triage), layout, session restore, text buffer, compose host |
| `theme/` | every colour, font, size and radius (13); views read nothing else |
| `views/main/` | the shell views and `WindowModel` |

Rules for every area: colours, fonts, sizes, spacing and radii come only
from `crate::theme` (REQ-APP-01, checked by a test that scans `src/`); every
interactive element gets an AccessKit role and label (REQ-PLT-05).
