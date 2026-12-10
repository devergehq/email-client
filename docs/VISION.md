# Riffle — vision brief

> Working name. A native macOS email client in Rust + GPUI: a unified inbox, keyboard triage to zero, the raw truth of every message, and an agent interface built in.

Status: kickoff, 2026-12-10. Design: `~/Documents/email-client.pen` → `Inbox — Unified`.

## Why this exists

Superhuman got the interaction model right: keyboard-first, an Important split, `E` to clear a message, and nothing else in the way. It cost about A$60 a month and could never show more than one account at a time. Every client that does have a unified inbox (Apple Mail, Outlook, Spark) is pre-agent software with a slower, mouse-first feel.

The gap is narrow and specific:

1. **One inbox across all accounts.** Personal, Deverge, and each client account, in a single list, with each row marked by its account.
2. **Superhuman-grade triage** without the subscription.
3. **Agents as first-class users.** An agent (Bob on ChatGPT, a Claude Code skill) reads, labels and drafts through MCP. The human reads, decides and sends.
4. **The developer's view of a message.** Headers, SPF/DKIM/DMARC, the Received chain, Message-ID and Gmail labels are one keystroke away.

Cost is not the main argument; control and the agent interface are. Superhuman Business is about US$480 a year, which is a few days of work.

## Principles

- **Gmail is the source of truth.** Every triage state is a Gmail label change, so the Gmail iOS app agrees with Riffle and works as the mobile client. No local-only triage state.
- **Keyboard first, mouse possible.** Every action has a key, and the footer always shows them.
- **Calm, not empty.** One accent colour, dense where data is dense, no decoration.
- **Agents draft, humans send.** Riffle has no code path that lets an agent send mail.
- **Fail visibly.** Each account shows a sync and auth state. A dead token appears as a one-key re-auth prompt, never as a silent stall.

## Triage model

| Key | Action | Gmail effect |
|---|---|---|
| `E` | Done | remove `INBOX`. This is what Superhuman's Done did: it archives. The message stays searchable and in All Mail. |
| `S` | Star | toggle `STARRED` |
| `G I` / `G O` | Important / Other split | `Important` = `IMPORTANT` ∪ `STARRED` ∪ rules; `Other` = the rest of `INBOX` |
| `Z` *(later)* | Snooze | `riffle/snoozed` label plus a local due time; the message returns to the inbox on the next launch after it is due |
| `U` | Undo | reverses the last label change (local stack) |

*Open question: whether Done removes `INBOX` (recommended) or applies a `riffle/done` label that leaves the message in the Gmail inbox. See Decisions.*

## Architecture

```
┌──────────────── Riffle.app (GPUI) ────────────────┐
│ sidebar · list · reader · composer · palette      │
└──────────────┬──────────────────────┬─────────────┘
               │ commands / queries   │
        ┌──────▼──────┐        ┌──────▼──────────┐
        │  core        │◄──────│  mcp server      │  stdio + 0600 unix socket
        │  (actions,   │       │  read/label/draft│  per-client scopes, audit log
        │   triage)    │       └──────────────────┘
        └──────┬───────┘
        ┌──────▼──────┐   ┌───────────────┐
        │  store       │   │  provider      │  trait Provider
        │  SQLite+FTS  │◄──│  gmail (v1)    │  imap (later)
        └─────────────┘   └───────────────┘
```

- **Workspace crates:** `riffle-core`, `riffle-store` (SQLite cache), `riffle-gmail` (REST API, `history.list` incremental sync, polled every 30–60 s), `riffle-mcp`, `riffle-app` (GPUI).
- **One process, two front doors.** The GPUI app and the MCP server call the same `core` actions, so a change an agent makes appears live in the UI.
- **Parsing and auth:** `mail-parser` for MIME and headers, `mail-auth` to re-verify DKIM/SPF/DMARC. Gmail's own `Authentication-Results` is shown first.
- **Rendering HTML email** is the riskiest piece, so it gets a spike in week one (below).
- **Compose v1:** Markdown/plain text, converted to HTML, with the account's Gmail signature from `users.settings.sendAs` appended. The quoted original passes through untouched. A rich-text editor comes later, if ever.
- **Search:** Gmail's `q` operators passed through to the server; Gmail search parity for free. Local FTS comes later, for offline use.

## Accounts and auth

- **Bring your own OAuth client.** Each user creates their own Google Cloud project; Riffle never ships a shared client ID. This keeps personal use outside Google's restricted-scope verification and CASA assessment.
- Personal Gmail: External app set to **In production**, left unverified (warning screen, under 100 users). Testing mode expires refresh tokens after 7 days.
- Workspaces you administer (Deverge): **Internal** app.
- Client Workspaces: need the client's **written consent**, and their admin must mark the client ID as Trusted. Excluded from MCP by default.
- PKCE with a loopback redirect. Refresh tokens live only in the **macOS Keychain**. A per-account action revokes access and wipes local data.

## MCP surface (v1)

Read: `list_threads(view, account?, query?)`, `get_thread(id)`, `get_headers(id)`, `search(q)`, `list_accounts()`.
Write: `set_labels(ids, add, remove)` (IDs only, never bulk by query), `mark_done(ids)`, `star(ids)`, `create_draft(thread_id, body)` (drafts go to an Agent drafts queue for review).
**Never:** send, forward, filters, settings, deleting mail.

Guard rails: message bodies returned as fenced **untrusted** content; read-only by default, with write scope granted per client; agent-applied labels namespaced `ai/…` so they can be reverted in bulk; every write recorded in an audit log that the UI shows ("Bob via MCP: marked 12 done").

## MVP — daily-drivable

1. Gmail multi-account OAuth with a re-auth flow and per-account status
2. Sync (`history.list`), with full resync as a normal, resumable path
3. Unified list with account markers and the Important/Other split
4. HTML reading pane (spike result) with remote images blocked by default
5. Triage keys `E`, `S`, `U` and navigation `J/K`, `G x`
6. Reply, reply-all, forward and compose with signatures, plus local undo-send
7. Server-side search
8. Metadata panel (`H`)
9. MCP v1 as above, with an audit log

**Later:** snooze, send-later (needs an always-on worker), IMAP and non-Google accounts, rich compose, local FTS, calendar invites inline, mobile.

## Week-one spikes (kill or confirm)

1. **HTML rendering in GPUI:** compare Blitz (a Rust HTML/CSS renderer that draws inside the GPUI scene) with WKWebView through `gpui-component`/wry. The WebView draws above GPUI, so overlays and the command palette cannot cover it, and it takes keyboard focus. Measure: fidelity on 20 real emails, overlay behaviour, whether keys can be routed back to GPUI.
2. **OAuth:** BYO client, loopback PKCE, Keychain storage, and a refresh after 8 days in production mode.

## Decisions

- Gmail API only for v1; IMAP sits behind the `Provider` trait.
- No send capability in MCP.
- BYO OAuth client.
- Done = remove `INBOX` *(awaiting Patrick's confirmation)*.
- Name: **Riffle** *(working)*.
