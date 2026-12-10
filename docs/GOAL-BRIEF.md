# GOAL-BRIEF: Riffle requirements and design package

Read this first, together with `docs/VISION.md`. The `/goal` condition is proven only by `scripts/spec-check.sh` and a pen-check. This file says what to produce and how.

## The person (requirements come from here)

Patrick is a developer who builds Rust and GPUI apps (Allele, The Long Burn), works in AI engineering, and used Superhuman for years.

- **Superhuman got right:** speed; keyboard everything; Split Inbox / Important; `E` to clear; star = important; a calm, professional UI; good settings.
- **Superhuman got wrong:** no unified inbox across accounts (personal, Deverge, clients). Cost around A$60 a month.
- **Others got wrong:**
  - Gmail is web-only and poor at multiple accounts.
  - Apple Mail does not use Gmail signatures.
  - Outlook and Apple Mail are pre-AI.
  - No client shows message metadata (headers, auth results).
- **What his mail actually is:** mostly machine mail, not conversations. He holds conversations in chat apps. It falls into four groups:
  1. **Critical, must see:** contracts, legal, money owed or due, account security.
  2. **Important notifications:** a GitHub review requested of him, a failed deploy, an invoice.
  3. **Unimportant notifications:** CI noise, social, product updates.
  4. **Marketing and announcements.**

  The client must make group 1 impossible to miss and group 3/4 effortless to ignore, while keeping everything viewable.
- **AI-forward but not AI-dependent:**
  - An agent can process mail all day as it arrives, classifying, labelling, summarising and drafting.
  - **No cloud AI is required.** The app exposes MCP, and any agent (local model, Claude Code, ChatGPT, his own "Bob") can register and work the app.
  - A deterministic rules layer works with no model at all.
  - Agents never send mail (see VISION.md).
- **Providers:** connect accounts without friction, so not Google-only. Gmail and Google Workspace first. Microsoft 365/Outlook.com via Microsoft Graph. Generic IMAP/SMTP with OAuth (XOAUTH2) or app password. JMAP (Fastmail) where cheap. If a fully generic approach is unrealistic, the spec must say so, tier the providers, and still ship Google-first.
- **Platform:** macOS first, with a native feel. The architecture must keep a Windows build possible: GPUI's Windows status, platform-abstracted credential store, notifications, menus and the mailto handler.
- **Must-haves:** keyboard shortcuts, light and dark mode, attachments handled very well, and every normal mail function (view, compose, reply, reply-all, forward, drafts, signatures, send/undo).

You may copy patterns that others in this segment do well, and cite them:
- Superhuman: split inbox, command palette, `E`/`H`/reminders
- HEY: Imbox / Feed / Paper Trail, and the Screener for new senders
- Mimestream: a native macOS Gmail client, as the reference for menus and settings
- Apple Mail: menu bar conventions
- Spark: smart inbox
- Linear: keyboard and command-palette feel

## Deliverables

**Spec files** live in `docs/spec/`, one per area. Each file has prose, decisions with the rejected options, limitations and how they are overcome, and requirements. Every requirement is a line `- **REQ-<PREFIX>-<NN>** <statement>`, followed by an indented line `  Acceptance: <observable test>`.

| File | Prefix | Covers |
|---|---|---|
| `01-user-and-principles.md` | USR | persona, the four mail classes, design principles, references |
| `02-accounts-providers.md` | PRV | Gmail API, Graph, IMAP/SMTP, JMAP; OAuth per provider; tiers; limits (restricted scopes, CASA, admin consent) and mitigations; unified model (labels vs folders) |
| `03-inbox-triage.md` | TRI | unified inbox, the four classes as views, Screener for new senders, done/star/snooze/mute, undo, inbox zero |
| `04-reading-rendering.md` | RDR | threads, HTML rendering approach (Blitz vs WKWebView spike), remote images, metadata panel, raw source |
| `05-compose.md` | CMP | compose, reply, reply-all, forward, drafts, signatures per alias, send/undo-send, send-as, quoting, Markdown |
| `06-attachments.md` | ATT | preview (Quick Look), inline images, drag in/out, save all, large files, attachment library and search, safety |
| `07-search.md` | SRC | provider-native operators, local index, saved searches |
| `08-agents-mcp.md` | AGT | MCP server (transport, auth, scopes, tools, resources), background processing as mail arrives, local/no-cloud models, rules engine, audit log, prompt-injection defences, agent drafts queue |
| `09-keyboard-commands.md` | KEY | full shortcut map (with conflicts checked against macOS), command palette, customisable keymap |
| `10-window-layout.md` | WIN | the window itself: chrome, traffic lights, toolbar, sidebar, list, reader, compose windows, min sizes, multi-window, full screen, states (empty/loading/error/offline) |
| `11-menus.md` | MNU | the complete macOS menu bar (App, File, Edit, View, Go, Message, Mailbox, Window, Help): every item, shortcut and enabled-when; Dock menu; context menus; Windows mapping |
| `12-settings.md` | SET | every settings pane and every control, with default values |
| `13-appearance.md` | APP | light and dark themes as tokens (with contrast), density, fonts, account colours, accent |
| `14-platform-architecture.md` | PLT | Rust crate layout, GPUI on macOS, Windows path, Keychain / Credential Manager, notifications, dock badge, mailto default handler, login item, sandboxing, signing/notarisation, auto-update, offline store |
| `15-security-privacy.md` | SEC | token storage, local cache encryption, tracking-pixel blocking, phishing/auth warnings, MCP threat model |
| `16-roadmap.md` | MAP | MVP vs later, week-one spikes, milestones, which REQs each milestone covers |

**Design**: in `~/Documents/email-client.pen`, every frame listed in `docs/spec/design-manifest.md`, in both light and dark mode where the manifest says so. A frame's name must match its manifest entry exactly.

**Reviews**: `docs/reviews/<same filename>` for every spec file. Each review is written by an Allele session that did **not** author that file. It contains `Reviewer-session: <session id>` and a final `Verdict: PASS` line. Findings are listed as `- Status: open|closed — <finding>`. A PASS needs zero open findings.

## How to run the loop

1. **Orchestrate; don't write everything inline.** Dispatch author sessions per spec area with `allele_sessions_create` into project `email-client`, group `spec`. Create **one at a time**, and run at most 6 at once.
2. **Getting work back.** Each worker commits on its own branch in `~/.allele/workspaces/email-client/<session-id>/`. Fetch it with `git fetch <that path> <branch>` and merge into this branch.
3. **Reviews.** Reviewers are separate sessions in group `review`. They review against this brief plus VISION.md, and write the review file.
4. **Design.** Do the pen work in this session or in one dedicated design session; never two writers on the .pen at once. The pen file is encrypted, so use only the pencil MCP.
5. **Decisions only Patrick can make.** Post them with `allele_decisions_post`, carry on with the assumed option, and record the choice in `docs/spec/decisions.md`. Never block on him.
6. **Reclaim.** Discard every dispatched session once its work is merged.
7. **Do not edit `scripts/spec-check.sh`.** Its checksum is the guard.
