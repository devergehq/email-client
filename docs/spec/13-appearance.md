# 13 — Appearance (APP)

Status: draft for review, 2026-12-10. Prefix `APP`. Related: `10-window-layout.md` (WIN), `12-settings.md` (SET › Appearance), `04-reading-rendering.md` (RDR, HTML rendering engine), design frame `Design Tokens — Light & Dark`.

## Context

Riffle's look follows from three lines in VISION.md: *calm, not empty*; *one accent colour*; *dense where data is dense, no decoration*. Patrick lived in Superhuman for years and wants the same quiet, professional surface, with the native feel of Mimestream and Apple Mail rather than a web app in a frame.

This file defines the visual system as **design tokens**: named values that every GPUI view reads from one `Theme` struct. No view hard-codes a colour, size or font. Tokens exist in two themes, Light and Dark, and the app follows the macOS appearance unless the person overrides it.

What appearance must do for the four mail classes (GOAL-BRIEF):

| Class | Visual treatment |
|---|---|
| 1 Critical | The only red in the app outside errors: a 3 pt left bar on the row and a red count chip in the toolbar. You cannot miss it, and nothing else competes for that colour. |
| 2 Important notifications | Normal weight, normal contrast. |
| 3 Unimportant notifications | Collapsed into a bundled row by default, secondary text colour. |
| 4 Marketing | Feed view only; never in Important. Secondary text colour, no unread bold. |

## Design tokens

Tokens are named `group.role[.state]`. The tables are the source of truth; `riffle-app/src/theme/tokens.rs` mirrors them, and a unit test asserts the contrast ratios below so a token change that breaks contrast fails CI.

Contrast ratios are WCAG 2.x relative-luminance ratios, computed by script from the hex values (not estimated). Text pairs must reach **4.5:1** (WCAG 1.4.3 AA); non-text UI such as borders, focus rings and account markers must reach **3:1** (WCAG 1.4.11).

### Surfaces and borders

| Token | Light | Dark | Use |
|---|---|---|---|
| `bg.window` | `#FFFFFF` | `#1C1C1E` | List and reader background |
| `bg.sidebar` | `#F5F5F7` | `#151517` | Sidebar background, footer bar |
| `bg.toolbar` | `#FFFFFF` | `#1C1C1E` | Unified titlebar/toolbar (blends with the content below it) |
| `bg.raised` | `#FFFFFF` | `#242427` | Popovers, palette, menus drawn by Riffle, compose card |
| `bg.row.hover` | `#F2F2F5` | `#232326` | Row under the pointer |
| `bg.row.selected` | `#E3EBFD` | `#22314F` | Selected row when the list has focus |
| `bg.row.selected.inactive` | `#ECECEF` | `#2A2A2D` | Selected row when another pane has focus |
| `bg.critical.tint` | `#FDECEA` | `#3A1F1E` | Critical banner and chip background |
| `bg.overlay.scrim` | `#000000` at 24 % | `#000000` at 48 % | Behind the palette and modal sheets |
| `border.subtle` | `#E5E5EA` | `#2C2C2F` | Hairline pane dividers (decorative, exempt from 3:1) |
| `border.strong` | `#8E8E93` | `#6B6B72` | Input outlines, checkbox borders |
| `focus.ring` | `#1F5FD6` | `#7EA6F8` | 2 pt keyboard focus ring |

### Text and state colours, with contrast

| Token | Light hex | on | Ratio | Dark hex | on | Ratio |
|---|---|---|---|---|---|---|
| `text.primary` | `#1D1D1F` | `bg.window` | 16.83 | `#F2F2F4` | `bg.window` | 15.22 |
| `text.primary` | `#1D1D1F` | `bg.sidebar` | 15.46 | `#F2F2F4` | `bg.sidebar` | 16.31 |
| `text.primary` | `#1D1D1F` | `bg.row.selected` | 14.08 | `#F2F2F4` | `bg.row.selected` | 11.59 |
| `text.secondary` | `#5F5F66` | `bg.window` | 6.33 | `#A8A8AF` | `bg.window` | 7.20 |
| `text.secondary` | `#5F5F66` | `bg.sidebar` | 5.82 | `#A8A8AF` | `bg.sidebar` | 7.72 |
| `text.secondary` | `#5F5F66` | `bg.row.selected` | 5.30 | `#A8A8AF` | `bg.row.selected` | 5.48 |
| `text.tertiary` | `#737379` | `bg.window` | 4.71 | `#8E8E95` | `bg.window` | 5.23 |
| `accent.text` (links) | `#1F5FD6` | `bg.window` | 5.73 | `#7EA6F8` | `bg.window` | 7.05 |
| `accent.on` (text on accent fill) | `#FFFFFF` | `accent.fill` `#1F5FD6` | 5.73 | `#FFFFFF` | `accent.fill` `#2F64D0` | 5.45 |
| `critical.text` | `#B42318` | `bg.window` | 6.57 | `#FF8A80` | `bg.window` | 7.45 |
| `critical.text` | `#B42318` | `bg.critical.tint` | 5.75 | `#FF8A80` | `bg.critical.tint` | 6.60 |
| `warning.text` | `#8A4B00` | `bg.window` | 6.80 | `#F2B45A` | `bg.window` | 9.28 |
| `success.text` | `#17693A` | `bg.window` | 6.73 | `#6CCB8F` | `bg.window` | 8.57 |
| `border.strong` (non-text) | `#8E8E93` | `bg.window` | 3.26 | `#6B6B72` | `bg.window` | 3.22 |
| `focus.ring` (non-text) | `#1F5FD6` | `bg.window` | 5.73 | `#7EA6F8` | `bg.window` | 7.05 |
| `unread.dot` (non-text) | `#1F5FD6` | `bg.window` | 5.73 | `#7EA6F8` | `bg.window` | 7.05 |

Every text pair passes AA, and `text.tertiary` (timestamps and counts) is the closest at 4.71:1. No token is meant to fail contrast. Disabled controls use `text.tertiary` at 60 % opacity, which WCAG exempts as an inactive component.

### Accent

One accent colour, **Riffle Blue** (`accent.fill` `#1F5FD6` light, `#2F64D0` dark; `accent.text` as above). It marks only: the focused selection, unread dots, links, the default button and the focus ring. It never marks a mail class; red is kept for Critical, so the two cannot be confused.

The person can choose one of seven alternative accents in Settings › Appearance (SET). Each alternative ships as a precomputed four-value set (`fill`, `text`, `on`, `ring`) that has been checked against the same thresholds, so no choice can break contrast. **Follow system accent** maps the macOS accent (`NSColor.controlAccentColor`) to the nearest precomputed set; it never uses the raw system colour.

### Account colours

Each account gets one colour, shown as a 6 pt dot on list rows, a 3 pt bar in the sidebar account section, and the tint of the account badge in compose's From field. The colours are auto-assigned in this order, and the person can reassign them in Settings › Accounts.

| Name | Light hex | vs `#FFFFFF` | Dark hex | vs `#1C1C1E` |
|---|---|---|---|---|
| Blue | `#2563EB` | 5.17 | `#6B9BFF` | 6.29 |
| Green | `#15803D` | 5.02 | `#4ADE80` | 9.76 |
| Purple | `#7C3AED` | 5.70 | `#B794F6` | 6.95 |
| Orange | `#C2410C` | 5.18 | `#FB923C` | 7.52 |
| Pink | `#BE185D` | 6.04 | `#F472B6` | 6.42 |
| Teal | `#0F766E` | 5.47 | `#2DD4BF` | 9.14 |
| Amber | `#A16207` | 4.92 | `#FACC15` | 11.11 |
| Slate | `#475569` | 7.58 | `#A3B1C6` | 7.83 |

Every account colour exceeds 4.5:1, so it is legible even when used as badge text, not just as a marker. Colour is never the only cue: each account also has a 2–4 letter **short label** (for example `DEV`, `ME`, `ACME`). The label is shown in the badge, and its tooltip shows the full address. This covers colour-blind users and more than eight accounts.

### Typography

| Token | macOS | Windows | Size / line / weight (Comfortable) |
|---|---|---|---|
| `font.ui` | System UI (SF Pro, via `.SystemUIFont`) | Segoe UI Variable | 13 / 18 / 400 |
| `font.ui.emphasis` | same | same | 13 / 18 / 600 (unread sender, selected view) |
| `font.list.subject` | same | same | 13 / 18 / 400; 600 when unread |
| `font.list.snippet` | same | same | 12 / 16 / 400, `text.secondary` |
| `font.list.meta` | same, tabular numerals | same | 11 / 14 / 400, `text.tertiary` |
| `font.reader.body` | System UI, or New York if "Serif reader" is on | Segoe UI Variable / Georgia | 14 / 22 / 400 |
| `font.reader.subject` | same | same | 20 / 26 / 600 |
| `font.mono` | SF Mono, falling back to Menlo | Cascadia Mono, falling back to Consolas | 12 / 18 / 400 (headers, raw source, Message-ID) |
| `font.footer` | same as `font.ui` | same | 11 / 14 / 400 |

Riffle never bundles SF Pro, because Apple's licence restricts it to Apple platforms. It asks the OS for the system UI font, so Windows gets Segoe UI Variable. The base size is user-adjustable from 11 to 18 pt (SET), and every token scales by the same factor.

### Density modes

| Token | Compact | Comfortable (default) | Roomy |
|---|---|---|---|
| `list.row.height` | 32 pt (one line: sender · subject · snippet) | 56 pt (two lines) | 76 pt (three lines) |
| `list.row.padding.x` | 12 | 16 | 20 |
| `sidebar.row.height` | 24 | 28 | 32 |
| `toolbar.height` | 44 | 52 | 52 |
| `footer.height` | 24 | 28 | 28 |
| `reader.padding.x` | 24 | 32 | 40 |
| Snippet lines | 0 (inline after subject) | 1 | 2 |

Compact matches Superhuman's dense list; Comfortable matches Mimestream; Roomy matches Apple Mail's classic layout.

### Spacing, radius, motion

- **Spacing scale:** 2, 4, 8, 12, 16, 24, 32, 48 pt. No other values.
- **Radius:** 4 pt (chips and badges), 6 pt (inputs and buttons), 10 pt (popovers and palette), 12 pt (compose card in full screen).
- **Elevation:** one shadow for raised surfaces: `0 8 24` at 18 % black (light), `0 8 24` at 50 % black plus a 1 pt `border.subtle` outline (dark).
- **Motion:**
  - Row removal on Done: 120 ms collapse.
  - Palette open: 90 ms fade and scale from 98 %.
  - Pane resize: no animation.
  - When macOS *Reduce motion* is on, every duration becomes 0 ms.

## HTML mail in dark mode

Most HTML mail is designed for a white page. Riffle uses three modes; Settings › Appearance › "HTML mail in dark mode" chooses one, and a per-message toggle in the reader overrides it (shortcut in MNU).

1. **Adapt (default).** If the message declares `prefers-color-scheme: dark` styles or the `color-scheme` meta, Riffle honours them. If the message sets no background colours (plain or lightly-styled mail), Riffle renders it with `text.primary` on `bg.window`. Otherwise it falls back to mode 2. Riffle never inverts colours algorithmically: Gmail-app-style full inversion wrecks brand colours and images.
2. **Original on a paper card.** The message renders unchanged on a `#FFFFFF` card with a 12 pt inset and 10 pt radius, inside the dark reader. The dark chrome stays dark, and the mail looks as its sender intended.
3. **Always original.** The same as 2 but full-bleed, with no card inset.

The heuristic in mode 1 runs on the sanitised DOM produced by RDR, so it works with either rendering engine the RDR spike chooses.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Theme source | Follow macOS appearance by default; manual Light/Dark override | Light-only (fails the must-have); a custom theme engine with user CSS (scope creep, and contrast can no longer be guaranteed) |
| Accent | One fixed accent with seven precomputed alternatives | Raw system accent (yellow or graphite fails contrast on white); per-account accent (blurs the "one accent" principle and collides with account colours) |
| Critical colour | Red is reserved for Critical and errors | Orange for Critical (reads as "warning"); a colour per class (four competing colours makes the list noisy, against *calm*) |
| Font | System UI font via the OS | Bundled Inter (looks non-native on macOS, and Mimestream and Apple Mail use SF); a bundled serif body (personal taste, offered as an option instead) |
| Dark HTML mail | Adapt, else a paper card | Smart colour inversion (Gmail iOS style: breaks logos and brand colours); always white (a white slab in a dark app at night, which Patrick dislikes in Apple Mail) |
| Sidebar material | Opaque `bg.sidebar` | NSVisualEffectView vibrancy: GPUI exposes only window-level blur, not per-view vibrancy; it would differ on Windows, and it lowers text contrast over busy wallpapers |
| Density | Three named modes | A free spacing slider (untestable combinations, and it breaks row-height virtualisation assumptions) |

## Limitations and how they are overcome

- **GPUI has no native NSAppearance-driven controls.** Riffle draws every control itself, so they can drift from macOS. Overcome: the tokens copy macOS system colour values where one exists (for example `#F5F5F7`, `#1D1D1F`), and the Settings › Appearance frame is compared against Apple Mail at 100 % zoom during design review.
- **Accessibility settings like Increase Contrast** are not applied automatically to custom-drawn UI. Overcome: Riffle reads `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` and swaps in a high-contrast token set: borders become `text.secondary`, and `text.tertiary` becomes `text.secondary`.
- **The system accent can be any colour.** Overcome: it is mapped to the nearest precomputed set (above).
- **HTML mail can carry hostile CSS** (fixed positioning, huge fonts). Overcome: RDR sanitises the HTML, and the reader clips message content to the reader rect, so mail CSS can never restyle Riffle's chrome.
- **Windows has no Increase Contrast API that matches macOS.** Overcome: Windows *High Contrast* themes are detected, and Riffle switches to the system colours (`SystemColors`) instead of its own tokens.

## Requirements

- **REQ-APP-01** Every colour, font, size, spacing and radius used by a view is read from the `Theme` token struct; no literal colour values appear in view code.
  Acceptance: `rg '#[0-9A-Fa-f]{6}|rgb\(' crates/riffle-app/src --glob '!theme/**'` returns zero matches.
- **REQ-APP-02** Riffle follows the macOS system appearance by default and switches theme within one frame of the system change, with no relaunch.
  Acceptance: With Theme = System, toggling System Settings › Appearance from Light to Dark recolours every open Riffle window within 100 ms.
- **REQ-APP-03** A manual Light or Dark override in Settings › Appearance takes precedence over the system appearance and persists across relaunch.
  Acceptance: Set Theme = Dark with macOS in Light, quit, relaunch: windows open dark.
- **REQ-APP-04** Every text token pair listed in this file meets WCAG AA 4.5:1 in both themes, and every non-text UI token meets 3:1.
  Acceptance: The `theme_contrast` unit test computes each listed pair from the token values and fails if any ratio falls below its threshold.
- **REQ-APP-05** Red (`critical.*`) appears only on Critical-class mail and on error states; no other element uses the critical hue.
  Acceptance: A screenshot review of all manifest frames finds red only on Critical rows, the Critical chip, error banners and destructive buttons.
- **REQ-APP-06** Accent colour marks only selection, unread dots, links, the default button and the focus ring.
  Acceptance: In the Unified Inbox frame, every accent-coloured pixel cluster belongs to one of those five element types.
- **REQ-APP-07** Settings › Appearance offers Riffle Blue plus seven alternative accents and "Follow system accent", and each choice uses a precomputed token set that passes REQ-APP-04.
  Acceptance: Selecting each of the nine options and running the contrast test against the active set passes for all nine.
- **REQ-APP-08** Each account has an auto-assigned colour from the eight-colour palette, in the listed order, plus a 2–4 character short label shown wherever the colour is shown.
  Acceptance: Adding three accounts assigns Blue, Green and Purple; every unified-list row shows both the dot and the label tooltip on hover.
- **REQ-APP-09** Three density modes (Compact, Comfortable, Roomy) change row, sidebar, toolbar and footer heights to the values in the density table, and Comfortable is the default.
  Acceptance: Switching density changes the measured list row height to 32, 56 and 76 pt respectively, without relaunch.
- **REQ-APP-10** UI text uses the OS system UI font (SF Pro on macOS, Segoe UI Variable on Windows), and headers, raw source and Message-IDs use the monospace token.
  Acceptance: Inspecting the font of a list row returns the system UI family, and the raw-source view returns SF Mono (or Menlo when SF Mono is absent).
- **REQ-APP-11** The base font size is adjustable from 11 to 18 pt and scales every typography token proportionally.
  Acceptance: Setting 16 pt makes the list subject 16 pt and the reader body about 17 pt (14 × 16/13), with line heights scaled by the same factor.
- **REQ-APP-12** In dark mode, HTML mail with no background colours renders using theme text and background colours, and HTML mail with explicit backgrounds renders unmodified on a white paper card.
  Acceptance: Of the 20 test emails from the RDR spike, the plain ones render light-on-dark, the branded ones render on a `#FFFFFF` card, and none shows inverted logos.
- **REQ-APP-13** A per-message toggle in the reader switches that message between adapted and original rendering without affecting other messages.
  Acceptance: Toggling message A to Original leaves message B in the same thread in Adapt mode.
- **REQ-APP-14** When macOS Reduce Motion is enabled, all Riffle animations have zero duration.
  Acceptance: With Reduce Motion on, pressing `E` removes the row in the next frame with no collapse animation.
- **REQ-APP-15** When macOS Increase Contrast is enabled, Riffle switches to its high-contrast token set.
  Acceptance: With Increase Contrast on, pane dividers render in `text.secondary` and timestamps render at at least 5.8:1 on `bg.window`.
- **REQ-APP-16** Both themes are drawn as the `Design Tokens — Light & Dark` frame in the design file, listing every token in this file with its hex value.
  Acceptance: pen-check finds the frame, and a token-name diff between the frame and `tokens.rs` is empty.

## References

- Apple HIG, Dark Mode: https://developer.apple.com/design/human-interface-guidelines/dark-mode
- Apple HIG, Color: https://developer.apple.com/design/human-interface-guidelines/color
- Apple HIG, Typography: https://developer.apple.com/design/human-interface-guidelines/typography
- Apple fonts (SF Pro licence terms): https://developer.apple.com/fonts/
- WCAG 2.2, 1.4.3 Contrast (Minimum): https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- WCAG 2.2, 1.4.11 Non-text Contrast: https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- Litmus, dark mode for email: https://www.litmus.com/blog/the-ultimate-guide-to-dark-mode-for-email-marketers
- Mimestream (native Gmail client, density and sidebar reference): https://mimestream.com
- Superhuman (compact list, calm palette): https://superhuman.com
- Linear, the UI redesign (restrained colour, one accent): https://linear.app/now/how-we-redesigned-the-linear-ui
- Microsoft, Windows contrast themes: https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes
