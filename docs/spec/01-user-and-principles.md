# 01 — User and principles (USR)

Status: draft for review, 2026-12-10. Sources: `docs/GOAL-BRIEF.md`, `docs/VISION.md`.

This file defines who Riffle is for, what his mail actually is, and the principles every other spec file must obey. When another file conflicts with a principle here, this file wins, and the conflict is recorded in `docs/spec/decisions.md`.

## Context

### The person

Patrick is a developer. He builds Rust and GPUI desktop apps (Allele, The Long Burn), works in AI engineering, and runs Deverge Consulting with several client engagements. He used Superhuman for years and judges every mail client against it.

He holds several mail identities at once:

| Identity | Provider | Notes |
|---|---|---|
| Personal | Gmail | Long history, many newsletters and receipts |
| Deverge | Google Workspace he administers | Money, contracts, tax, client billing |
| Client accounts | Client Google Workspaces (and some Microsoft 365) | Owned by the client; he does not administer them; written consent needed |

### What his mail actually is

Most of his mail is machine mail, not conversation. Conversations happen in chat apps. Mail sorts into four classes, and these four classes are the backbone of the whole product:

| # | Class | Examples | What the client must do |
|---|---|---|---|
| 1 | **Critical** | Contract to sign, legal notice, money owed or due (overdue invoice, ATO/BAS, payment failed), account security (new sign-in, password reset, 2FA change) | Make it impossible to miss |
| 2 | **Important notification** | GitHub review requested of him, failed production deploy, an invoice received, a direct message from a person he works with | Surface it in the main view, ahead of noise |
| 3 | **Unimportant notification** | CI passed, bot comments, social notifications, product updates, "your weekly summary" | Effortless to ignore, still viewable |
| 4 | **Marketing and announcements** | Newsletters, promotions, launch announcements, event invitations from vendors | Effortless to ignore and clear in bulk, still viewable |

Person-to-person mail from someone he has screened in falls into class 2 unless a rule says otherwise. Classes 1 and 2 together are the "Important" view the Superhuman split made familiar; classes 3 and 4 are "Other".

### What existing clients got right and wrong

- **Superhuman, right:** speed, keyboard for everything, Split Inbox and the Important split, `E` to mark done, star as the importance signal, a calm professional UI, good settings.
- **Superhuman, wrong:** no unified inbox across accounts; about A$60 a month.
- **Gmail web:** web-only and poor at several accounts at once.
- **Apple Mail:** does not use Gmail signatures; pre-AI; mouse-first.
- **Outlook:** pre-AI; heavy.
- **Every client:** hides message metadata (headers, SPF/DKIM/DMARC results, the Received chain).

### Jobs to be done

1. "Show me, across every account, the few things that need me today, and let me clear them by keyboard in minutes."
2. "Never let a contract, an overdue invoice or a security alert get buried under CI mail."
3. "Let my agent read and sort mail all day, and draft replies, while I keep the only hand on Send."
4. "When a message looks odd, show me exactly where it came from."
5. "Let me add a new account (Google first, then Microsoft, then anything IMAP) without fighting it."

### Non-goals

Riffle is not a chat app, a calendar, a CRM, a shared team inbox, a mobile app (the Gmail mobile app is the mobile client) or a mail server. It does not train or host a model.

## Design principles

Each principle below is restated as a testable requirement in the Requirements section.

1. **One inbox for every account.** Accounts are a filter, not a place you navigate to.
2. **Critical is unmissable; noise is ignorable; nothing is hidden for good.** Classification changes where mail appears, never whether it can be found.
3. **The server is the source of truth.** Every triage state is a provider-side change (a Gmail label change for Google), so the phone and the web agree with Riffle. Riffle keeps no triage state that exists only on one machine, except where a provider cannot hold it, and then the spec says so.
4. **Keyboard first, mouse possible.** Every action has a key; the footer always shows the keys for the current context.
5. **Fast is a feature.** Triage actions feel instant; the UI never waits on the network to reflect what the user just did.
6. **Calm, not empty.** One accent colour, dense where data is dense, no decoration, no gamification.
7. **AI-forward, not AI-dependent.** A deterministic rules layer does the whole job without any model. Agents attach through MCP; no cloud AI service is required or bundled.
8. **Agents draft, humans send.** There is no code path through which an agent sends, forwards or deletes mail.
9. **Show the truth.** Headers, authentication results and raw source are one keystroke away. Classification always explains itself.
10. **Fail visibly.** Sync state and auth state are always visible per account; a dead token is a one-key re-auth prompt, never a silent stall.
11. **Native on macOS, portable to Windows.** Native menus, shortcuts and conventions; platform services sit behind traits so a Windows build stays possible.

## Design decisions

| Decision | Chosen | Rejected options and why |
|---|---|---|
| Organising axis | Four mail classes (critical, important notification, unimportant notification, marketing) | Superhuman-style unlimited custom splits only: too much setup and no guarantee for critical mail. Gmail tabs (Primary, Social, Promotions, Updates, Forums): Google's buckets separate by sender type, not by urgency, so a security alert and CI noise share Updates. HEY Imbox/Feed/Paper Trail: close, but has no "critical" tier and needs a decision on every sender before anything works |
| Account model | Unified first, per-account as a filter | Account switcher (Superhuman, Gmail): the exact gap this product exists to close |
| Where triage state lives | Provider labels/folders | Local database only: the phone and the web would disagree, and the state would die with the machine |
| AI dependency | Optional, via MCP, rules layer complete without it | Built-in cloud model: costs money, sends mail to a third party, and ties the product to one vendor. Built-in local model: large download, hardware dependent, and still only one agent |
| Send authority | Human only | Agent send with confirmation: one prompt-injected email plus one careless keypress is too large a risk for the convenience |
| Pricing posture | Personal tool first; BYO OAuth client | Shipped shared OAuth client: triggers Google restricted-scope verification and a CASA assessment before anyone can use it |

## Limitations and how they are overcome

| Limitation | Effect | How Riffle overcomes it |
|---|---|---|
| Classification without a model will misfile some mail | A critical message could land in a noise class | Critical detectors run first and are tuned for recall; a reclassify key teaches the sender; a daily "possibly critical in Other" check surfaces borderline items; the reason for every class is visible |
| Server-side state cannot express every feature (Gmail has no public snooze or mute in its API) | Some features need Riffle's own labels plus local timers | Riffle-owned labels under `riffle/` carry the state to the server; anything local is listed explicitly in the owning spec file |
| One person's taste is the spec | The product may suit few others | Every opinionated default is a setting with the default named in `12-settings.md` |
| Agents can be manipulated by the mail they read | An agent could be told to bury a critical message | Agents cannot override a user rule or a critical detector, cannot send, and every agent write is audited and reversible (see `03-inbox-triage.md`, `08-agents-mcp.md`) |
| macOS first | Windows users wait | Platform services behind traits from day one (`14-platform-architecture.md`) |

## Requirements

- **REQ-USR-01** Riffle treats the four mail classes (critical, important notification, unimportant notification, marketing) as the primary way the inbox is organised, and every message in the inbox has exactly one class at any time.
  Acceptance: For a test mailbox of 200 mixed messages, every inbox message shows exactly one class marker, and the four class counts add up to the inbox total.
- **REQ-USR-02** Riffle presents mail from every connected account in one unified inbox by default, with each row marked by its account.
  Acceptance: With three accounts connected, a fresh launch opens to a single list containing messages from all three, each row showing its account colour and short name.
- **REQ-USR-03** Critical mail cannot be missed: it is shown ahead of all other mail in the unified inbox and stays there until the user acts on it.
  Acceptance: A critical message received while 300 other messages are in the inbox appears in the top band of the unified inbox without scrolling, and remains there after app restart until marked done, snoozed or reclassified.
- **REQ-USR-04** Classification never makes a message unreachable: every message in every class is viewable in its view, in All Mail and through search.
  Acceptance: A message classified as marketing is listed in the Marketing view and returned by a search for its subject; no class causes deletion, trashing or spam-marking.
- **REQ-USR-05** Every triage state Riffle shows is stored on the provider (Gmail labels for Google accounts), except states explicitly listed as local in the owning spec file.
  Acceptance: After marking done, starring and reclassifying messages in Riffle, the Gmail web UI shows the same INBOX, STARRED and `riffle/` labels within one sync interval (60 seconds).
- **REQ-USR-06** Every user action in Riffle can be performed from the keyboard without a pointing device.
  Acceptance: A scripted run of the full triage, read, reply, compose, search and settings flows completes using only key events, with no mouse events recorded.
- **REQ-USR-07** The window footer always shows the keys available in the current context.
  Acceptance: Moving focus between list, reader, composer and Screener changes the footer hints to that context's keys in every case, and the footer is never empty while the main window is shown.
- **REQ-USR-08** Triage actions reflect in the UI before the network round trip completes.
  Acceptance: With 500 ms of artificial network latency, pressing `E` removes the row and selects the next one within one frame (16.7 ms at 60 Hz), measured by the frame profiler.
- **REQ-USR-09** Riffle performs complete triage and classification with no AI model or agent connected.
  Acceptance: With MCP disabled and no network access other than the mail provider, a new message is classified into one of the four classes and can be triaged with all triage keys.
- **REQ-USR-10** Riffle requires no cloud AI service, ships no model, and sends no mail content to any service other than the user's own mail providers unless the user connects an agent.
  Acceptance: A network capture over one hour of normal use with no agent registered shows connections only to the mail provider, OAuth, and update-check hosts.
- **REQ-USR-11** No agent, MCP client or automation can send, forward or delete mail; only an explicit human action in the UI sends.
  Acceptance: The MCP tool list contains no send, forward or delete tool, and a code audit finds the send path reachable only from the composer's Send command.
- **REQ-USR-12** Every classification shows the reason it was made (the rule, sender memory, header heuristic or agent that decided it).
  Acceptance: Opening the metadata panel on any classified message shows a "Classified as" line naming the deciding source, for example "Rule: GitHub review requested" or "Agent: Bob".
- **REQ-USR-13** Message metadata (headers, SPF/DKIM/DMARC results, the Received chain, Message-ID and provider labels) is one keystroke from any message.
  Acceptance: Pressing `H` on a selected message opens the metadata panel showing at least these five items without further clicks.
- **REQ-USR-14** Each account always shows its sync state and auth state, and an expired or revoked token shows as a re-auth prompt that one key completes.
  Acceptance: Revoking an account's token from Google security settings causes that account to show an "auth needed" state within one sync interval, and pressing the shown key opens the OAuth flow.
- **REQ-USR-15** The interface uses one accent colour, shows no decorative illustration in working views, and shows no streaks, scores or other gamification.
  Acceptance: A design review of every frame in the design manifest finds one accent hue in use and no badges, streaks or celebration animations.
- **REQ-USR-16** Riffle follows macOS conventions for menus, standard shortcuts, window behaviour and system integration on macOS.
  Acceptance: Every standard Edit and Window menu item and shortcut from the Apple Human Interface Guidelines is present and works, as checked against `11-menus.md`.
- **REQ-USR-17** Platform services (credential storage, notifications, menus, default mail handler, dock or taskbar badge) are reached only through platform-abstraction traits, so a Windows build remains possible.
  Acceptance: A build of the core and store crates for `x86_64-pc-windows-msvc` compiles, and `cargo tree` shows no macOS-only crate outside the platform module.
- **REQ-USR-18** Every opinionated default (classes, Screener, split views, auto-done rules, image blocking) can be changed in Settings.
  Acceptance: Each default named in this file has a corresponding control listed in `12-settings.md` with its default value.
- **REQ-USR-19** Riffle is usable as a daily client for Patrick's three account types (personal Gmail, an administered Workspace and a client Workspace) at MVP.
  Acceptance: Patrick uses Riffle as his only desktop mail client for five consecutive working days with all three account types connected and records no blocking defect.
- **REQ-USR-20** Riffle states its non-goals in the product: it offers no chat, calendar, CRM or shared-inbox features, and the Help menu links to the Gmail mobile app as the mobile companion.
  Acceptance: The command palette has no chat, calendar or assignment commands, and the Help menu contains a "Use Riffle with your phone" item explaining the Gmail app pairing.

## References

- **Superhuman:** Split Inbox and Important/Other, `E` for done, keyboard-first triage, command palette, calm professional UI.
- **HEY (Basecamp):** Imbox, The Feed and Paper Trail as separate destinations by kind of mail; the Screener for first-time senders. See help.hey.com, "The Screener" and "Imbox".
- **Mimestream:** native macOS Gmail client; reference for menus, settings and label-faithful Gmail behaviour.
- **Spark (Readdle):** Smart Inbox grouping of people, notifications and newsletters.
- **Apple Mail:** menu bar conventions and macOS integration.
- **Linear:** keyboard and command-palette feel; footer key hints.
- **Gmail:** labels as the state model; system categories (`CATEGORY_UPDATES`, `CATEGORY_PROMOTIONS`, `CATEGORY_SOCIAL`) as classification inputs. See developers.google.com/gmail/api/guides/labels.
