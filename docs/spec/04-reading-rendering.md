# 04 — Reading and rendering (RDR)

Covers the thread view, how HTML email is drawn inside a GPUI window, remote content, dark mode for mail that was never designed for it, the metadata panel, the raw source view, and how agent summaries sit next to a message without being mistaken for it.

## Context

Reading is where Riffle earns trust. Patrick's mail is mostly machine mail: invoices, GitHub notifications, deploy failures, contracts, and marketing. Most of it is HTML built from nested tables and inline styles by an email service provider. It is written for Gmail's web view and Outlook's Word engine, not for a modern browser. Some of it is hostile: tracking pixels, phishing pages that imitate a bank, and hidden text aimed at an agent that will read the message later.

Three properties matter more than anything else here:

1. **Faithful enough.** An invoice must look like the invoice. A contract notice must show every line of its text. Pixel perfection is not the bar. "Nothing important is missing or misplaced" is.
2. **Safe by default.** No script runs, no remote request leaves the machine until Patrick allows it, and the message cannot pretend to be part of Riffle's own UI.
3. **Keyboard-owned.** The reader must never take the keyboard away from Riffle. `J`/`K`, `E`, `H` and the command palette must keep working while a message is on screen. This is the property that the obvious technical choice, an embedded WebView, puts at risk.

The developer's view is the fourth property, and the one no other client offers: the authentication results, the Received chain, the Message-ID and the labels sit one key (`H`) away from every message.

## The thread view

A thread is drawn as a vertical stack of message cards, oldest at the top, the newest expanded and in focus. Read messages above the newest are collapsed to a single line (sender, a snippet, date). Quoted history inside a message ("On Tue, X wrote:" blocks, Gmail's `gmail_quote` div, Outlook's `divRplyFwdMsg`) is collapsed behind a "…" control, because in a thread the quoted text repeats the card above it.

Each card has a header (sender with account colour, recipients, date, labels as chips), the body, the attachment strip (see `06-attachments.md`), and, when an agent has produced one, a summary block above the body.

## HTML rendering: the problem

GPUI draws everything on the GPU through its own scene graph. It has no HTML engine. There are three ways to show HTML mail in a GPUI window, and each has a different failure mode.

### Option A — native WebView (WKWebView on macOS, WebView2 on Windows) via wry

[wry](https://docs.rs/crate/wry/latest/source/src/wkwebview/mod.rs) wraps the platform WebView. [gpui-component's WebView](https://longbridge.github.io/gpui-component/docs/components/webview) and the standalone [gpui-wry](https://docs.rs/crate/gpui-wry/0.5.0/source/README.md) crate place a wry WebView inside a GPUI element. On macOS the backend is WKWebView; on Windows it is WebView2.

Strengths: WebKit renders email HTML as well as Apple Mail does, because it is the same engine. Fidelity is solved on day one.

Problems, both documented by the crate authors:

- **It draws on top of everything.** The WebView is a native `NSView` placed above GPUI's Metal layer. The gpui-wry README states that the WebView renders on top of the GPUI window and covers any GPUI element behind its bounds, and recommends a separate window or popup layer as the workaround ([gpui-wry README](https://docs.rs/crate/gpui-wry/0.5.0/source/README.md)). The command palette, the shortcut overlay, toasts, and context menus that overlap the reading pane would be hidden behind the email. This is the same class of problem other frameworks with native views report ([Fuse forum](https://forums.fusetools.com/t/render-fuse-element-on-top-of-webview/6301), [Solar2D forum](https://forums.solar2d.com/t/error-z-order-native-newwebview/343831)).
- **It takes keyboard focus.** A click inside the WebView makes it first responder; from then on `J`, `K`, `E` go to WebKit, not to GPUI. gpui-component tracks a focus handle and calls `focus_parent()` when the user clicks outside the WebView ([gpui-component webview.rs](https://docs.rs/crate/gpui-component/0.5.1/source/src/webview.rs)); wry exposes `focus_parent` for the same purpose ([gpui-wry docs](https://docs.rs/gpui-wry/0.5.0/gpui_wry/struct.WebView.html)). That handles clicks outside. It does not handle keys pressed while the WebView already has focus.
- **Engine differs per platform.** WebKit on macOS, Chromium (WebView2) on Windows. Rendering differs slightly between them, which is acceptable for email.
- **Maturity.** gpui-wry is marked experimental ([lib.rs](https://lib.rs/crates/gpui-wry)).

Mitigations, to be proven in the spike:

- **Overlay problem — snapshot swap.** When any GPUI overlay opens over the reading pane, Riffle calls `WKWebView.takeSnapshot`, paints the bitmap as a GPUI image at the same bounds, and hides the native view. When the overlay closes, the live view is shown again. The swap must complete within one frame budget so the user never sees a flash.
- **Overlay problem — reserve the pane.** Overlays that do not need to cover the message (toasts, the undo bar) are positioned outside the reading pane's rectangle.
- **Focus problem — keys back to Rust.** JavaScript is disabled for the email's own content, but Riffle injects one trusted user script in an isolated content world (`WKContentWorld`) that listens for `keydown` and posts every key that is not a text-selection or copy shortcut to Rust over a script message handler. Rust dispatches it through the same keymap as GPUI. The WebView is non-editable, so there is no text field in it that legitimately wants letter keys.
- **Focus problem — never keep focus.** After any click inside the message (to select text or follow a link), focus returns to the GPUI reader element on the next key that is not a selection shortcut.

### Option B — Blitz, an HTML/CSS renderer that draws in the GPUI scene

[Blitz](https://github.com/DioxusLabs/blitz) is DioxusLabs' Rust HTML/CSS engine: html5ever for parsing, Servo's Stylo for CSS, Taffy for layout, Parley for text. It renders to a scene that can be drawn inside a Rust GPU app, so it has neither the overlay problem nor the focus problem: the email becomes part of the GPUI scene, overlays draw above it, and every key goes to GPUI.

Problems:

- **Maturity.** The README calls it pre-alpha, with a capable renderer but bugs and missing features ([Blitz README](https://cdn.jsdelivr.net/gh/dioxuslabs/blitz@main/README.md)). `blitz-html` was at 0.3.0-alpha.4 in May 2026 ([lib.rs](https://lib.rs/crates/blitz-html)). CSS coverage is incomplete, with a published support matrix at blitz.is/status/css ([Dioxus 0.7 notes](https://github.com/DioxusLabs/dioxus/releases)).
- **Project direction is open.** A Dioxus discussion asks whether Blitz should continue now that Servo is maintained again ([DioxusLabs discussion 1519](https://github.com/DioxusLabs/dioxus/discussions/1519)).
- **Integration work.** Blitz targets Vello/wgpu; GPUI draws through its own Metal renderer on macOS. Riffle must either rasterise Blitz output to a texture GPUI can draw, or translate Blitz's paint commands into GPUI primitives. Either is real work.

Point in its favour for email specifically: email HTML uses old CSS (tables, inline styles, `bgcolor`, fixed widths), not grid, animations or modern JavaScript frameworks. The CSS gap that matters for the web matters less for mail. The spike measures this directly instead of assuming it.

### Option C — Riffle's own renderer from sanitised HTML

Convert sanitised HTML to a GPUI element tree: paragraphs, headings, links, lists, images, simple tables. This is what a terminal mail client does, with more polish.

It is safe, fast and keyboard-native, and it renders a plain or lightly formatted message well. It renders a marketing email or an invoice built from nested tables badly. It is kept as the **fallback** (below), not as the primary renderer.

### Always: sanitise first, whichever engine draws

All HTML passes through [ammonia](https://github.com/notriddle/ammonia), a whitelist sanitiser built on html5ever that guards against script injection, layout breaking and clickjacking ([ammonia README](https://docs.rs/crate/ammonia/4.1.2/source/README.md)), before any renderer sees it. The policy removes `script`, `iframe`, `object`, `embed`, `form`, `input`, `button`, `base`, `meta http-equiv=refresh`, event-handler attributes, and `javascript:` and `data:` URLs except `data:image/*`. Remote `src` and CSS `url()` references are rewritten to an internal `riffle-blocked:` scheme that only the remote-image policy can resolve. `cid:` references are rewritten to the local MIME part. MIME parsing uses [mail-parser](https://docs.rs/crate/mail-parser/latest), which flattens the MIME tree into text bodies, HTML bodies and attachments per RFC 8621.

In the WebView path, defence is layered: JavaScript is disabled for page content, a [WKContentRuleList](https://developer.apple.com/documentation/webkit/wkcontentrulelist.md) blocks every network load not on Riffle's allow list, and the navigation delegate cancels every navigation and hands the URL to the link handler.

### Week-one spike plan

Goal: pick the primary renderer with evidence, in five working days.

**Corpus (day 1).** Export 20 real messages from Patrick's accounts as `.eml`, chosen to cover: a Stripe or Xero invoice; a GitHub review request; a GitHub Actions failure; a Google Workspace security alert; a DocuSign or contract notice; two marketing emails from different ESPs (Mailchimp, Customer.io); an Outlook-authored reply with `divRplyFwdMsg`; a newsletter with a dark-mode `prefers-color-scheme` block; a plain-text-only message; a `format=flowed` message; a message with `cid:` inline images; a right-to-left language message; a message over 1 MB of HTML; an AWS or Linear notification; a Superhuman-sent message; a calendar invite; a phishing sample from a public corpus; a message with a hidden prompt-injection span; a 30-message thread.

**Harnesses (days 1–2).**
- `spike-webview`: GPUI window, gpui-component WebView, the snapshot swap, the key-forwarding user script, the content rule list.
- `spike-blitz`: GPUI window, Blitz document rasterised to a texture drawn as a GPUI image, links hit-tested by Riffle.
- Both read the same sanitised HTML from the same pipeline.

**Measurements (days 3–4).** For each message and each harness: a screenshot beside Apple Mail's rendering of the same `.eml`.

| Criterion | Measure | Pass bar |
|---|---|---|
| Fidelity | Blind score 0–2 per message against Apple Mail (0 broken, 1 readable with defects, 2 equivalent) | ≥ 34 of 40, and no 0 on the invoice, security alert, contract or GitHub messages |
| Overlay | Command palette over the reading pane | Palette fully visible, no flash on open or close at 120 Hz |
| Keys | `J`, `K`, `E`, `H`, `⌘K` after clicking inside the message body | All five reach GPUI on the first press |
| Text selection | Select and copy a paragraph | Works, and `⌘C` copies the selection |
| Open time | Thread with 1 MB HTML from cache to first paint | ≤ 150 ms on an M1 |
| Memory | 30 threads opened in sequence | Resident growth ≤ 150 MB, returns on close |
| Accessibility | VoiceOver reads the body | Text reachable and in reading order |
| Windows | Builds and renders on Windows 11 | Builds; fidelity checked on 5 of the 20 |

**Decision rule (day 5).**
1. If Blitz meets the fidelity bar, choose Blitz. It removes the overlay and focus problems by construction and gives identical rendering on macOS and Windows.
2. Otherwise, if WebView meets the overlay and key bars with the mitigations, choose WebView, and keep the Blitz harness in the repo to re-run against each Blitz release.
3. Otherwise, ship Option C (Riffle's own renderer) as the only renderer for MVP with an "Open in browser" action for the full original, and escalate.

The result, the scores and the screenshots go in `docs/spikes/html-rendering.md`.

## Remote content

Remote images and stylesheets are blocked by default. A banner above the body says how many remote resources were blocked and offers: load once, always load from this sender, always load from this domain. A per-account setting can allow remote content from contacts Patrick has written to.

When remote content is allowed, it is fetched by Riffle's Rust HTTP client (not by the renderer), with no cookies, no `Referer`, and a generic user agent, then handed to the renderer as local bytes. Images of 1×1 or 2×2 pixels, and images from known tracking hosts, are never fetched even when the sender is allowed; the banner counts them separately as "trackers blocked".

## Dark mode for HTML mail

Most HTML mail is designed for a white background. Inverting it blindly breaks logos and brand colours; showing it white in a dark app is glaring. Riffle uses three cases:

1. **The message declares dark support** (`<meta name="color-scheme" content="light dark">`, a `color-scheme` CSS property, or an `@media (prefers-color-scheme: dark)` block): render with the dark scheme active, as Apple Mail does ([Litmus guide](https://www.litmus.com/blog/the-ultimate-guide-to-dark-mode-for-email-marketers), [freeCodeCamp guide](https://www.freecodecamp.org/news/dark-mode-in-html-email-everything-you-need-to-know/)).
2. **The message sets no background or text colours** (most plain and lightly formatted HTML): render with Riffle's theme text and background colours.
3. **Everything else** (designed mail with explicit colours): render it unchanged on a light "paper" card with rounded corners, inset from the dark reader background, so it reads as a document placed on the dark surface.

A per-message toggle (and a setting for the default) switches between "Original" and "Adapted". Riffle does not ship an algorithmic colour inverter in v1.

## Plain text and the fallback renderer

Plain-text parts are drawn natively in GPUI, with `format=flowed` (RFC 3676) reflowed, URLs linkified, and quoted lines (`>`) drawn as indented quote blocks. A per-message toggle shows the plain-text alternative of a multipart message instead of its HTML. If the HTML renderer fails or times out, the message falls back to Option C automatically and shows a small "simplified view" chip.

## Links

Every link click goes through Riffle's link handler. If the visible link text looks like a URL or domain and differs from the real target's domain, Riffle shows the real target and asks before opening. Hovering a link shows the full target in the footer. `mailto:` links open a Riffle compose window.

## Metadata panel (`H`)

`H` opens a panel beside (or below, at narrow widths) the focused message. It is the developer's view:

- **Authentication.** The `Authentication-Results` header (RFC 8601, [RFC Editor](https://www.rfc-editor.org/rfc/rfc8601)) written by the receiving provider, parsed into SPF, DKIM (one row per signature, with `d=` and `s=`), DMARC (with policy and alignment), and ARC. Each result shows pass, fail, softfail, neutral or none, with colour plus text. Gmail's own result is shown first, as VISION.md says; Riffle's local re-verification with `mail-auth` is shown beside it, and a disagreement is highlighted. Results from `Authentication-Results` headers whose `authserv-id` is not the account's own provider are shown as "claimed by sender", because RFC 8601 warns that these can be forged.
- **Received chain.** One row per `Received` header, bottom-up (origin first), with host, IP, TLS version where stated, timestamp, and the delay from the previous hop. Hops of over 60 seconds are highlighted.
- **Identity.** `Message-ID`, `In-Reply-To`, `References`, `Return-Path`, `Reply-To` (highlighted when its domain differs from `From`), `Sender`.
- **Lists.** `List-Id`, `List-Unsubscribe` and `List-Unsubscribe-Post` (one-click unsubscribe), `Precedence`, `Auto-Submitted`, `Feedback-ID`.
- **Provider.** Gmail labels and categories, Gmail message and thread IDs, size, internal date.
- **Riffle.** Which rule or agent classified the message and why (from the audit log in `08-agents-mcp.md`).

Every value has a copy button.

## Raw source

`⌥⌘U` (Apple Mail's shortcut for raw source) opens the raw RFC 5322 source, fetched with Gmail's `format=raw` on demand and cached. It is shown in a monospaced, read-only, searchable view with a toggle for "decoded" (quoted-printable and base64 text parts decoded) and "exact". "Save as .eml" writes the raw bytes.

## Agent summaries

An agent registered through MCP can attach a summary to a message or thread (`08-agents-mcp.md`). Riffle shows it in a block above the body that cannot be mistaken for mail content: a distinct tinted background, an icon, and a header naming the agent and time ("Summary · Bob via MCP · 09:42"). The summary is plain text. Links in it are not clickable; URLs are shown in full. The block can be collapsed, hidden per agent, or turned off in settings. A summary is never drawn inside the email's own rendering surface, so a message cannot style or overlap it.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Primary HTML renderer | Decided by the week-one spike with the rule above; Blitz preferred if it meets the fidelity bar | Deciding now for WebView: overlay and focus problems are documented and would shape the whole UI. Deciding now for Blitz: pre-alpha, fidelity unknown on real mail. |
| Sanitiser | ammonia, before any renderer | Relying on the WebView's JavaScript switch alone: no defence if the renderer changes, and no protection for the fallback renderer. |
| Remote content | Blocked by default; fetched by Riffle, never by the renderer | Load by default (Gmail web behaviour): leaks reading time and IP to trackers. A remote image proxy service: needs infrastructure Riffle does not run, and breaks the no-cloud principle. |
| Dark mode | Three cases, no inverter | Always invert: breaks logos and branded colours. Always white: glaring in dark mode. |
| Agent summaries | Plain text in a separate, labelled block | Inline rich text in the message: an agent summary could be mistaken for the sender's words, or carry a phishing link. |
| Raw source | Fetched on demand | Storing raw source for every message: doubles the cache for a rarely used view. |

## Limitations and how they are overcome

- **No renderer is perfect for Outlook-authored HTML.** Messages built for Word's engine use conditional comments and VML. Mitigation: the sanitiser keeps the non-MSO branch of conditional comments, and "Open in browser" writes the sanitised HTML to a temporary file and opens it in the default browser.
- **WebView overlays (if WebView wins).** Mitigated by the snapshot swap; anything the swap cannot cover is placed outside the pane.
- **Blitz maturity (if Blitz wins).** Mitigated by keeping the fallback renderer and the WebView harness, and by re-running the spike corpus against each Blitz release in CI.
- **Remote images reveal the IP address once allowed.** Riffle has no proxy. Mitigation: the per-sender allow list keeps that exposure to chosen senders, and tracking pixels stay blocked.
- **Authentication-Results can be forged by the sender.** Mitigation: only headers from the account's own provider's `authserv-id` are trusted; the local `mail-auth` check is shown beside it.
- **Windows rendering differs.** If WebView wins, Windows uses WebView2 (Chromium). Mitigation: the spike checks five messages on Windows; Blitz would remove the difference entirely.

## References

- Blitz (DioxusLabs): https://github.com/DioxusLabs/blitz — README: https://cdn.jsdelivr.net/gh/dioxuslabs/blitz@main/README.md — releases: https://lib.rs/crates/blitz-html
- Future of Blitz discussion: https://github.com/DioxusLabs/dioxus/discussions/1519
- Dioxus releases (native renderer, CSS support notes): https://github.com/DioxusLabs/dioxus/releases
- gpui-component WebView: https://longbridge.github.io/gpui-component/docs/components/webview — source: https://docs.rs/crate/gpui-component/0.5.1/source/src/webview.rs
- gpui-wry (overlay limitation in README): https://docs.rs/crate/gpui-wry/0.5.0/source/README.md — API: https://docs.rs/gpui-wry/0.5.0/gpui_wry/struct.WebView.html
- wry WKWebView backend: https://docs.rs/crate/wry/latest/source/src/wkwebview/mod.rs
- WKContentRuleList: https://developer.apple.com/documentation/webkit/wkcontentrulelist.md
- ammonia sanitiser: https://github.com/notriddle/ammonia
- mail-parser: https://docs.rs/crate/mail-parser/latest
- RFC 8601, Authentication-Results: https://www.rfc-editor.org/rfc/rfc8601
- Dark mode in HTML email: https://www.litmus.com/blog/the-ultimate-guide-to-dark-mode-for-email-marketers and https://www.freecodecamp.org/news/dark-mode-in-html-email-everything-you-need-to-know/
- Native views above GL layers in other frameworks: https://forums.fusetools.com/t/render-fuse-element-on-top-of-webview/6301

## Requirements

- **REQ-RDR-01** A thread opens as a stack of message cards with the newest expanded and focused, and earlier read messages collapsed to one line each.
  Acceptance: Opening a 10-message thread with all read shows 9 one-line cards and 1 expanded card, with keyboard focus on the expanded card.
- **REQ-RDR-02** Quoted history inside a message body (Gmail `gmail_quote`, Outlook `divRplyFwdMsg`, and `>`-prefixed plain text) is collapsed behind an expand control by default.
  Acceptance: For each of the three quote styles in the spike corpus, the quoted block is hidden on open and appears in full after activating the control.
- **REQ-RDR-03** Every HTML body is sanitised with an allow-list policy before any renderer receives it, removing scripts, frames, forms, embeds, event-handler attributes and `javascript:` URLs.
  Acceptance: A test message containing each of those constructs renders with none of them present in the HTML passed to the renderer, verified by a unit test on the sanitiser output.
- **REQ-RDR-04** No script contained in an email executes in any renderer.
  Acceptance: A message whose script would change the page title or post a network request produces no title change and no request in a network capture.
- **REQ-RDR-05** The primary HTML renderer is chosen by the week-one spike using the corpus, criteria and decision rule in this file, and the result is recorded in `docs/spikes/html-rendering.md`.
  Acceptance: The spike document exists with per-message fidelity scores for both harnesses, the overlay, key, timing and memory results, and the chosen renderer.
- **REQ-RDR-06** While a message is displayed, `J`, `K`, `E`, `H` and `⌘K` reach Riffle's keymap on the first press, including immediately after the user clicks inside the message body.
  Acceptance: An automated UI test clicks inside the body then sends each key; each produces its Riffle action with no extra key press.
- **REQ-RDR-07** The command palette, shortcut overlay and context menus are fully visible when they overlap the reading pane, with no flash on open or close.
  Acceptance: A screen recording at 120 Hz of opening and closing the palette over an HTML message shows the palette whole in every frame and no frame where the reading pane is blank.
- **REQ-RDR-08** A rendering failure or a render that exceeds 2 seconds falls back to the built-in simplified renderer and marks the message "simplified view".
  Acceptance: Injecting a renderer error for one message shows its text in the simplified renderer with the chip visible, and other messages are unaffected.
- **REQ-RDR-09** A thread whose HTML body is 1 MB or smaller reaches first paint within 150 ms from the local cache on an Apple M1.
  Acceptance: A benchmark over the spike corpus reports a p95 time to first paint of 150 ms or less on an M1 machine.
- **REQ-RDR-10** Remote images and remote stylesheets are not requested when a message is opened, unless the sender or the sender's domain is on the allow list.
  Acceptance: Opening a message with 10 remote images from a sender not on the allow list produces zero outbound requests in a network capture, and the banner reports 10 blocked.
- **REQ-RDR-11** The remote-content banner offers "load once", "always from this sender" and "always from this domain", and each choice takes effect without reopening the message.
  Acceptance: Choosing each option on a test message loads its images in place; reopening a second message from the same sender or domain loads images only for the persistent choices.
- **REQ-RDR-12** Allowed remote resources are fetched by Riffle's own HTTP client with no cookies and no `Referer` header, and images of 2×2 pixels or smaller are never fetched.
  Acceptance: A capture of an allowed message's image requests shows no `Cookie` or `Referer` header, and a 1×1 tracking image in the same message is not requested.
- **REQ-RDR-13** In dark mode, a message that declares dark-mode support renders with its dark styles; a message with no colours renders in theme colours; any other message renders unchanged on a light card.
  Acceptance: The three corresponding corpus messages, opened in dark mode, render in their respective styles, checked against reference screenshots.
- **REQ-RDR-14** Each message has an Original/Adapted toggle for dark-mode rendering, and a setting chooses the default.
  Acceptance: Toggling a light-card message to Adapted re-renders it in theme colours; changing the setting changes the state new messages open in.
- **REQ-RDR-15** Plain-text bodies render natively with `format=flowed` reflow, linkified URLs and indented quote blocks, and a multipart message can be switched to its plain-text part.
  Acceptance: The corpus `format=flowed` message reflows on window resize, its URLs are clickable, and the toggle on a multipart message shows its text/plain part.
- **REQ-RDR-16** `cid:` references in HTML resolve to the message's own inline MIME parts without any network request.
  Acceptance: The corpus message with inline images shows all of them with remote loading blocked and no outbound request.
- **REQ-RDR-17** A link whose visible text names a different domain from its real target shows the real target and asks for confirmation before opening.
  Acceptance: Clicking a link with text `paypal.com` and target `example.net` shows a confirmation naming `example.net`; a link whose text matches its target opens without a prompt.
- **REQ-RDR-18** Every link opens through Riffle's link handler; the renderer itself never navigates.
  Acceptance: Clicking any link in the corpus leaves the message displayed, and the default browser (or Riffle compose for `mailto:`) receives the URL.
- **REQ-RDR-19** `H` toggles a metadata panel for the focused message showing parsed SPF, DKIM (one row per signature), DMARC and ARC results from the provider's `Authentication-Results` header.
  Acceptance: For a Gmail message with two DKIM signatures, the panel shows one SPF row, two DKIM rows with their `d=` and `s=` values, one DMARC row and the ARC result, matching the raw header.
- **REQ-RDR-20** The metadata panel shows Riffle's local DKIM/SPF/DMARC re-verification beside the provider's result and highlights any disagreement.
  Acceptance: A message whose body was altered after signing shows provider `dkim=pass` with a local "fail" result, highlighted.
- **REQ-RDR-21** `Authentication-Results` headers whose `authserv-id` does not belong to the account's provider are shown under "claimed by sender" and never as the message's result.
  Acceptance: A test message carrying a forged `Authentication-Results: evil.example; dkim=pass` shows it only under "claimed by sender".
- **REQ-RDR-22** The metadata panel lists the Received chain origin-first, with host, IP, timestamp and the delay from the previous hop, and highlights hops slower than 60 seconds.
  Acceptance: For a message with 5 Received headers, the panel shows 5 rows in origin-first order with delays that sum to the total transit time, and a 90-second hop is highlighted.
- **REQ-RDR-23** The metadata panel shows `Message-ID`, `In-Reply-To`, `References`, `Return-Path`, `Reply-To`, `List-Id`, `List-Unsubscribe`, the provider labels, size and internal date, each with a copy button.
  Acceptance: Each field's copy button puts exactly the header value on the clipboard; a missing header shows "none".
- **REQ-RDR-24** A `Reply-To` whose domain differs from the `From` domain is highlighted in the card header and the metadata panel.
  Acceptance: A message from `billing@vendor.com` with `Reply-To: pay@other.net` shows the highlight in both places.
- **REQ-RDR-25** `⌥⌘U` opens the raw source of the focused message in a read-only, searchable, monospaced view, fetched on demand, with a decoded/exact toggle and "Save as .eml".
  Acceptance: The view's exact mode is byte-identical to Gmail's `format=raw` response for the message, and the saved `.eml` has the same SHA-256.
- **REQ-RDR-26** An agent summary appears in a separate block above the message body, labelled with the agent's name and time, styled distinctly from mail content, as plain text with non-clickable URLs.
  Acceptance: A summary posted by a test MCP client shows the label "Summary · <client name> via MCP · <time>", a URL in it is not a link, and the block sits outside the email's rendering surface.
- **REQ-RDR-27** Agent summaries can be collapsed per message, hidden per agent, and turned off globally.
  Acceptance: Each of the three controls removes the summary block from view, and the per-agent and global choices persist across restarts.
- **REQ-RDR-28** VoiceOver can read the body text of a displayed message in reading order.
  Acceptance: With VoiceOver on, reading the focused message of the invoice and newsletter corpus messages speaks their text in document order.
