Reviewer-session: c49959ac-6ba5-4fe1-ba09-70e5f1697374
Reviewed: 74a27a1bbbbc33e35ad04638757805b034f574bd
## Findings
- Status: open — The token pairs the design actually uses fail contrast, but the table omits them, so REQ-APP-04 passes vacuously. I recomputed every ratio in the "Text and state colours" and "Account colours" tables with the WCAG 2.x relative-luminance formula, and all 50 listed values reproduce exactly. The failures are in pairs the tables leave out:
  - `text.tertiary` on `bg.sidebar` (sidebar counts, footer status): 4.33:1 in light. Fails 4.5.
  - `text.tertiary` on `bg.row.selected` (timestamps and counts on the selected row): 3.94:1 light, 3.98:1 dark. Both fail.
  - `text.tertiary` on `bg.row.selected.inactive`: 4.00:1 light, 4.40:1 dark. Both fail.
  - `border.strong` on `bg.sidebar`: 2.99:1 in light. Fails 3:1.
  - `border.strong` on `bg.raised` (inputs in the palette, compose card and popovers): 2.93:1 in dark. Fails 3:1.

  Add a usage matrix to 13 listing every foreground token against every surface it is drawn on, including `bg.sidebar`, `bg.raised`, both selected-row states and `bg.critical.tint`. Adjust the failing tokens (for example darken light `text.tertiary` to about `#6A6A70`, or use `text.secondary` on selected rows), and rewrite REQ-APP-04's Acceptance so the test iterates that matrix, not the current list.
- Status: open — The account palette breaks "one accent" and the red reservation:
  - **Blue.** Account colour Blue `#2563EB` is visually the same as the accent `#1F5FD6`, and it is the first colour auto-assigned, so the first account's dots are "accent-coloured pixel clusters". REQ-APP-06's Acceptance then fails on the Unified Inbox frame.
  - **Orange.** Account Orange `#C2410C` has hue about 17°, against `critical.text` `#B42318` at about 4°. That falls within the red family REQ-APP-05 reserves, and "the critical hue" is not defined numerically, so REQ-APP-05 cannot be tested.

  Required:
  - define a critical hue band (for example 345°–25°) and a minimum distance from the accent (for example CIEDE2000 ΔE ≥ 20);
  - replace Blue and Orange in the account palette;
  - require every account colour to clear both limits against Riffle Blue and all seven alternative accents;
  - add that check to the `theme_contrast` test.
- Status: open — The seven alternative accents are not specified, so REQ-APP-07 cannot be tested. 13 and D51 promise "Riffle Blue + 7 alternatives", each a precomputed four-value set (`fill`, `text`, `on`, `ring`), but no hex values or ratios are given. "Follow system accent" maps to the "nearest" set with no metric. List all seven sets with light and dark hex values and their computed ratios. Map each macOS accent value (Multicolor, Blue, Purple, Pink, Red, Orange, Yellow, Green, Graphite) to a named set explicitly, and say what Red maps to, since red is reserved for Critical.
- Status: open — The class treatment contradicts 03, and 03 contradicts 13:
  - 13's class table says Marketing appears in "Feed view only; never in Important". 03 has no Feed view (it has Other › Marketing), and REQ-TRI-05 puts a starred marketing thread in Important. Change 13's table to 03's views and the starred exception.
  - 03's REQ-TRI-28 shows the Critical count "in the accent colour", which breaks 13's rule that the accent never marks a mail class. 03 should change to `critical.text`.
- Status: open — Tokens referenced elsewhere are missing from 13:
  - **`critical.tint`** (10's Auth-expired banner). 13 names it `bg.critical.tint`.
  - **A warning banner surface** for 10's provider-error banner (13 has `warning.text` only).
  - **Destructive button fill and its text colour** (REQ-APP-05 allows red destructive buttons, but no token exists).
  - **The 3 pt Critical row bar.**
  - **The Critical toolbar chip.** 10 calls it a "red chip", while 13 implies a tint background with `critical.text`.
  - **The agent summary block tint** (04: "a distinct tinted background").
  - **The "new sender" and "possibly critical" markers** (03).

  Add each token, in light and dark, with contrast rows, and make 10's token names match 13's.
- Status: open — Density does not hold up at larger text sizes, and two zoom mechanisms are undefined:
  - Row heights are fixed (32, 56 and 76 pt), while the base size goes up to 18 pt and "every token scales". At 18 pt in Comfortable, subject plus snippet line heights alone come to about 47 pt before padding.
  - 11's View › Make Text Bigger (`⌘+`) is a second zoom that 13 does not define.
  - The Compact `toolbar.height` of 44 pt conflicts with 10's fixed 52 pt band and its traffic-light position (see the 10 review).

  State that row, sidebar and footer heights scale with the text-size factor, or cap the size per density. Define how `⌘+` relates to `appearance.font_size` (reader and compose zoom only, or a global factor). Make REQ-APP-09's Acceptance cover one non-default text size.
- Status: open — REQ-APP-12 and the dark-mode HTML modes are incomplete. The Adapt mode first honours `prefers-color-scheme: dark` or `color-scheme` styles, but REQ-APP-12 tests only the plain branch and the paper-card branch. Its Acceptance also depends on "the 20 test emails from the RDR spike", which 13 does not define. In addition, 04 (REQ-RDR-14) describes a two-state Original/Adapted toggle, while 13 has three modes. Required:
  - add the dark-styles branch to REQ-APP-12, with a named fixture whose dark media query must render with its own dark palette;
  - name the fixture files or link the corpus;
  - state which states the per-message toggle cycles through, and align 04's wording.
## Verdict
Verdict: CHANGES
