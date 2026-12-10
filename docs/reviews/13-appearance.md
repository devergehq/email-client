Reviewer-session: 3a2ac403-f693-4ba6-a4b0-2d6b0d8dd624
Reviewed: c5bbb537014628c30fd78aeb3e82cacb1c500a5b
Previous reviewer: 2525689a-e941-4927-bf9d-f3262136a8ce (review 2, at f33128f); c49959ac-6ba5-4fe1-ba09-70e5f1697374 (review 1, at 74a27a1)

## Method

Re-review 2, against GOAL-BRIEF.md, VISION.md and `decisions.md` (D36, D51, D91, D92, D96, D97 and D99 binding). I wrote my own checker for this review:
- the WCAG 2.x ratio uses IEC 61966-2-1 linearisation and `(L1+0.05)/(L2+0.05)`;
- HSL hue and saturation come from `colorsys`;
- CIEDE2000 runs over CIELAB D65.

I validated the checker before use. It returns 21.00 for white on black and 4.54 for `#767676` on white, and it reproduces four of Sharma, Wu and Dalal's CIEDE2000 test pairs to 4 decimals (2.0425, 1.0000, 27.1492 and 1.2644).

### Contrast summary (own script, run on this commit)

```
MATRIX recomputed=112 mismatches=0                      (every cell of the Light and Dark usage matrices, Riffle Blue)
own-fill light: accent.on/fill 5.73  danger.on/fill 5.87  text.secondary/badge 5.42   (all = spec)
own-fill dark:  accent.on/fill 5.45  danger.on/fill 5.40  text.secondary/badge 5.72   (all = spec)
old failures (old hex): tert/sidebar L 4.33, tert/inactive L 4.00 / D 4.40, border/sidebar L 2.99, border/raised D 2.93  (= review 1)
ACCENT SETS (8): every light on/fill, dark on/fill and dark text/window ratio = spec; every listed `selected` tint
  re-derived exactly (light fill 12 % over #FFFFFF, dark fill 30 % over #1C1C1E)
  Riffle Blue 5.73/5.45/7.05  Indigo 6.29/5.54/7.36  Purple 6.13/5.90/7.89  Pink 5.97/5.92/7.57
  Teal 5.60/5.90/8.48  Green 5.39/6.11/8.52  Sky 5.93/6.23/8.44  Graphite 6.73/6.42/8.26
MIN OVER 8 SETS: light text.tertiary/sel 4.72 (Pink), text.secondary 5.24 (Pink), critical.text 5.44 (Pink),
  unread.dot/own sel 4.57 (Green), accent.text/sidebar 4.95 (Green); dark text.tertiary 4.78, text.secondary 5.39,
  critical.text 5.58, dot/sel 5.27 (Riffle Blue)  -> all >= threshold, = spec
ACCOUNTS: vs window, dE00 to Riffle Blue, lowest dE00 to an alternative, dE00 to critical.text, hues: all = spec
  lowest non-text overall 3.08 (Ochre on Pink selection, light) = REQ-APP-04; closest account pair 12.5 (Ochre/Mustard L)
  lowest dE00: 22.7 vs Riffle Blue, 10.4 vs an alternative, 21.2 vs critical.text = REQ-APP-17
CRITICAL BAND (345-25 deg, S>=20 %): only critical.text L/D, danger.fill L/D, bg.critical.tint L/D  = REQ-APP-05
DISCREPANCY (no pass/fail change): the account table's light "lowest" column is high for 6 of 8 colours; the true minima
  (all on the Pink selection) are Cyan 3.48 (spec 3.55), Orchid 3.42 (3.49), Forest 7.62 (7.76), Mauve 4.74 (4.82),
  Olive 3.39 (3.45), Umber 7.61 (7.75), Mustard 3.57 (3.63). All still clear 3:1; Ochre 3.08 and every dark value are exact.
```

**Accents (fully specified?).** Yes. Each of the seven alternatives (Indigo, Purple, Pink, Teal, Green, Sky and Graphite) gives:
- light `fill` = `text` = `ring`, `on`, and `selected`;
- dark `fill`, `on`, `text` = `ring`, and `selected`;
- the computed ratios for all of these.

All of them reproduce. The macOS mapping is an explicit nine-row table (Red → Pink, Orange and Yellow → Graphite), and REQ-APP-07 tests it.

## Re-review 3

I checked each review-2 open finding against the spec at this commit. `python3 scripts/keymap-check.py docs/spec/09-keyboard-commands.md --crossref` returns `CROSSREF ids=173 unknown_ids=0 registry=36 registry_errors=0 menu_rows=201 menu_keys=174 menu_mismatch=0 RESULT=PASS`. A spec-wide grep finds no stale `riffle.view.footer`, `dark_html_toggle`, `label`/`triage`/`draft` scope, "accent colour" Critical count, or ⌘W card dismissal. I found no new defects.

## Findings

- Status: closed — The usage matrix lists every foreground against each surface it is drawn on, in both themes. That covers `bg.sidebar`, `bg.raised`, both selected states, and the critical, warning and agent tints. The five failing pairs are fixed (`text.tertiary` `#66666C` / `#9E9EA5`; `border.strong` `#86868C` / `#77777E`), and my recomputation confirms all 112 cells. REQ-APP-04's Acceptance iterates the matrix for both themes and all eight accent sets.
- Status: closed — The account palette is replaced: Cyan, Ochre, Orchid, Forest, Mauve, Olive, Umber and Mustard (D91), with no blue and no orange.
  - The critical hue band is defined numerically as 345°–25° with S ≥ 20 % (REQ-APP-05).
  - The accent limit is ΔE00 ≥ 20 from Riffle Blue and ≥ 10 from the alternatives, with the search result recorded in D97 (REQ-APP-17).
  - Both limits are in `theme_contrast`, and my script confirms 22.7, 10.4 and 21.2, and that no account colour is in the band.
- Status: closed — The seven alternative accents are fully specified in the Accent table: hex values, `selected` tints and ratios for both themes (D92). "Follow system accent" uses a fixed nine-value table, not a distance metric, and Red maps to Pink. REQ-APP-07's Acceptance covers Red, Orange and Yellow.
- Status: closed — Re-review 3: 03 REQ-TRI-28 now shows the Critical count "in `critical.text`", and REQ-TRI-04 specifies "a distinct `critical.bar` edge". This agrees with 13 and REQ-APP-06. No "accent" wording remains in 03. Original finding follows. — 13's half is fixed: the class table uses 03's Other › Notifications and Other › Marketing, there is no Feed, and a starred Marketing thread shows in Important (REQ-TRI-05). The 03 half is not. REQ-TRI-28 still reads "the Critical count is shown in the accent colour when greater than zero". That contradicts 13 (`critical.text` for the sidebar Critical count, and "the accent never marks a mail class") and REQ-APP-06. Still missing: change REQ-TRI-28 to "in `critical.text`". REQ-TRI-04's "distinct accent edge" should also become the `critical.bar` edge.
- Status: closed — Every missing token now exists in both themes (REQ-APP-19):
  - `bg.critical.tint`, `bg.warning.tint`, `danger.fill` / `danger.on` and `critical.bar`;
  - `chip.critical`, a tinted chip rather than a solid red fill;
  - `bg.agent.tint` / `summary.block`;
  - `marker.new_sender` and `marker.possibly_critical`.

  Each has a contrast row. 10 now uses 13's names (`chip.critical`, `banner.critical`, `banner.warning`, `bg.critical.tint`).
- Status: closed — Density and zoom are defined:
  - Text size scales every density height by `f`, except the 52 pt toolbar (D96, D99), with a worked example at 18 pt.
  - Zoom covers reader and compose content only, 50–300 % (REQ-APP-18).
  - REQ-APP-09's Acceptance covers 18 pt.
  - 11's Make Text Bigger / Smaller / Actual Size use 09's `riffle.view.zoom_*` keys.
- Status: closed — REQ-APP-12 covers branch 1a (`dark-mq.eml`), branch 1b (`plain.eml`) and branch 1c (`branded-bg.eml`), with the corpus path named. The per-message toggle has two states, Adapted and Original, which matches 04's REQ-RDR-14 Original/Adapted wording.
- Status: closed — Re-review 3: 13 "The per-message toggle" (REQ-APP-12 / REQ-RDR-14) is now `riffle.view.original_colours` on `⌥⇧⌘D`, with no Windows key. That matches 09's Reader row `cmd-alt-shift-d` and 11's View menu. No `dark_html_toggle` remains in the spec. Original finding follows. — "The per-message toggle" names the command `riffle.view.dark_html_toggle` and says "it has no key in 09". 09 has no such command. It binds the same item, View › Show Original Colours / Adapt Colours, as `riffle.view.original_colours` on `cmd-alt-shift-d`, and 11 shows that command with `⌥⇧⌘D`. 13 therefore names a command that does not exist and denies a key that does. Fix: use `riffle.view.original_colours` and quote `⌥⇧⌘D` from 09.

## Verdict
Verdict: PASS
