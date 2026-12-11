Reviewer-session: 976ecaf6-d7a9-46a2-ae5a-f77e4c483c97
Reviewed: 3531fb1576bb41f55c4e0eb180d3801ed3de3438
Previous reviewer-session: e330ac53-fdb7-45d0-95d2-412c0d3e1f16 (reviewed 69dfa7e9); before that 8cac3b4c-e07f-4d45-a2ce-56f41aa2c253 (reviewed 0c1eef03); before that 94302dcb-9b5f-4cdc-b27f-6f792b15a4c2 (reviewed 2aff9548); before that 01d9cdd4-26f9-45bd-b8b3-53797ff440f2 (reviewed 6deb7123); before that 08ef1e97-ce98-41cf-83c8-d1ec3fd2f597 (reviewed 5dca3e18)

Re-review of the revised 08 against GOAL-BRIEF, VISION and decisions D29–D39 and D80–D86.

MCP claims checked against `modelcontextprotocol/modelcontextprotocol`, `docs/specification/2026-07-28/` on `main`; `docs/docs.json` labels this revision "Version 2026-07-28 (latest)". All of them hold:
- the `initialize` handshake is removed, with version and capabilities carried in `_meta` (changelog major change 2);
- `server/discover` is a MUST (3);
- `subscriptions/listen` replaces `resources/subscribe` and the HTTP GET stream, with a `resourceSubscriptions` opt-in and `io.modelcontextprotocol/subscriptionId` tags (4; `basic/patterns/subscriptions.mdx`);
- SSE resumability and `Last-Event-ID` are removed (9);
- Origin validation is a MUST and the localhost bind a SHOULD (`basic/transports/streamable-http.mdx`, lines 58–64).

08's codes `-32003` and `-32010` to `-32012` sit inside the `-32000` to `-32019` band that the 2026-07-28 error-code policy leaves implementation-defined (minor change 12).

## Findings
- Status: closed — Two classifiers that disagree. Fixed by REQ-AGT-23, REQ-AGT-24 and REQ-AGT-26:
  - REQ-AGT-23 makes `riffle-rules` the engine for 03's stages 1–5, 7 and 8.
  - REQ-AGT-24 ships no class rules of its own and classes a DMARC-failing lookalike as Important with a warning.
  - REQ-AGT-26 adopts REQ-TRI-12's no-lowering rule. Its Acceptance cases (a) to (d) cover the rejected Notifications→Marketing lower and the stage-8 fall-through, which matches 03 line 108.
- Status: closed — Class vocabulary. Fixed by REQ-AGT-36 and the "Class vocabulary" and "View names" tables:
  - The `set_class` enum is exactly 03's four values.
  - `routine` and `noise` return `-32602`.
  - "Unimportant" is gone.
  - The `ai/class/*` input-label model is chosen (D82).
- Status: closed — Transport and remote agents. Transport is deferred to 15 per D30, and 15 REQ-SEC-18 now permits the opt-in loopback listener. REQ-AGT-04 states that cloud-hosted ChatGPT agents are unsupported in v1, and its Acceptance covers the tunnel Host refusal and the Settings text.
- Status: closed — Client-account consent. REQ-AGT-07 and REQ-AGT-30 key off the `client` data-owner class and the REQ-SEC-25/26 consent record. Their Acceptance lines cover refusal without a record, success once a record names `bob`, refusal of `bob` under a record naming only `cc`, and the endpoint-listing gate.
- Status: closed — Never-send crate graph and type name. REQ-AGT-10:
  - uses 15's `HumanCaller` (D32);
  - gives the `Provider` trait no send method;
  - confines `SendProvider` implementations to `riffle-send`;
  - forbids `riffle-core` and every crate reachable from `riffle-mcp` or `riffle-agent` from depending on it;
  - checks all of this with `cargo tree` in its Acceptance (REQ-PLT-24 in 14).

  One defect remains in its compile-fail test. It is raised as a new finding below.
- Status: closed — Drafts queue mismatch:
  - REQ-AGT-18 writes to the provider only on Approve (D34).
  - REQ-AGT-19 fixes the outcomes as `approved | edited | discarded | rejected` (D81), with a testable Acceptance.
  - The queue is named "Agent Drafts" per D34.

  The Reject button in 05 is being fixed elsewhere and is not raised here.
- Status: closed — Global pause missing from the MCP contract. Fixed by REQ-AGT-35 (D80):
  - writes return `-32010` `agents_paused`, and reads and events continue;
  - the `agents_paused` and `agents_resumed` events exist;
  - the pause survives a restart;
  - the global pause takes precedence over the per-client `rate_limited`.

  Its Acceptance includes the `mark_done` before-and-after case. The 15 REQ-SEC-24 and 12 REQ-SET-11 alignment is being fixed elsewhere.
- Status: closed — REQ-AGT-10 Acceptance now requires `trybuild` compile-fail on (a) constructing `HumanCaller` via its private constructor or a struct literal and (b) calling the `HumanCaller`-gated `core::send` from `riffle-mcp`. It says explicitly that naming the type compiles and does not count, which matches 15 REQ-SEC-20.
  - Original finding: REQ-AGT-10's compile-fail Acceptance tests the wrong thing ("A `trybuild` compile-fail test that names `HumanCaller` from `riffle-mcp` fails to compile").
  - `HumanCaller` is the capability that `riffle-core`'s public action API takes (15 line 75: "the `core` action API takes a `Caller` capability … `HumanCaller` token"; 14 crate layout: `riffle-core` holds "the `Caller` capability").
  - `riffle-mcp` depends on `riffle-core`, so naming the type compiles in any correct implementation, and this Acceptance fails against correct code.
  - 15 REQ-SEC-20 states the actual guarantee: `riffle-mcp` "cannot **construct**" a `HumanCaller`, and calling `core::send` from it does not compile.

  Fix in **08**: change the test to "constructs a `HumanCaller` (or calls a `HumanCaller`-gated action such as `core::send`) from `riffle-mcp`". 08's own cross-file note on 15 D5 already identifies the constructor mechanism as the real gate.
- Status: closed — The Errors table adds `-32012` `read_rate_limited` with 15 REQ-SEC-33's defaults (120 calls a minute, 2,000 bodies an hour) and `data.limit`. It sits in the precedence list, REQ-AGT-15's outcomes and the qualified "reads continue" in REQ-AGT-17 and REQ-AGT-35. REQ-AGT-17's Acceptance has the 121st `get_thread` audited as `read_rate_limited` while a `mark_done` still succeeds, matching 15 REQ-SEC-33's Acceptance.
  - Original finding: Read rate limits from 15 have no place in 08's error contract (Errors table, REQ-AGT-15, REQ-AGT-17, REQ-AGT-35; against 15 REQ-SEC-33, which requires a read rate-limit error that is audit-logged as `read_rate_limited`). 08 owns the error codes, but:
  - its only `rate_limited` row (`-32011`) is defined as "a **write** while this client is paused by its write budget";
  - REQ-AGT-15's outcome enum (`ok`, `denied`, `paused`, `rate_limited`, `class_lower_rejected`, `error`) has no `read_rate_limited`;
  - REQ-AGT-17 and REQ-AGT-35 state without qualification that reads continue;
  - the precedence list has no entry for a read limit.

  So the 121st `get_thread` in a minute has no defined code in 08, and an implementation built from 08 alone fails REQ-SEC-33's Acceptance. Fix in **08**:
  - add the read limit (120 calls a minute and 2,000 bodies an hour, from 15) to the Errors table, either as `-32011` with `data.reason = "read_rate_limited"` or as its own code;
  - add `read_rate_limited` to REQ-AGT-15's outcomes and place it in the precedence order;
  - qualify "reads continue" in REQ-AGT-17 and REQ-AGT-35 as "subject to REQ-SEC-33";
  - add an Acceptance line in which `bob`'s 121st read in a minute returns that code with an audit entry, while its writes are unaffected.
- Status: closed — The cross-file table now has a `12-settings.md` row citing D56 and D80. It says the Agents & MCP pane mirrors 08 exactly: the REQ-AGT-14 batch cap (1–100, default 50), the REQ-AGT-17 limits (120 calls/min, 2,000 bodies/hr, 600 changes/hr) and 08's `read:*` / `write:*` scope names (REQ-AGT-06). These are D56's values. 12 itself still has a 1–200 stepper and the old scope names, but D56 makes 12 the one that has to follow. See the new REQ-AGT-14 finding below for the default of 50.
  - Original finding: 08's MCP limits contradict 12 §4 "Agents & MCP", and 08's cross-file table does not list the change for 12. Its only 12 row is REQ-SET-11.
  - **Batch size.** REQ-AGT-14 and 15 REQ-SEC-22 cap a write at 100 IDs, and 101 IDs returns `-32602`. 12's "Max messages per tool call" is a 1–200 stepper with default 50 (`mcp.max_batch`). A user who sets 150 gets a setting that 08 rejects.
  - **Read limit.** REQ-AGT-17 says the read limit (120 calls a minute, 2,000 bodies an hour) is "adjustable in Settings → Agents & MCP", and 15 REQ-SEC-33 says "adjustable". 12 has no control for either. The 600 message changes an hour in the write budget has no control either.
  - **Scope names.** 12's "Per-client scopes" lists `read`, `set_labels`, `mark_done`, `star` and `create_draft`. 08's scopes are `read:meta`, `read:body`, `read:headers`, `write:labels`, `write:triage`, `write:drafts` and `write:summaries` (08 already asks 15 to use them in REQ-SEC-19).

  Fix in **08**: add a `12-settings.md` row to the cross-file table covering these three items: the batch stepper capped at 100, read-limit controls (calls a minute and bodies an hour) plus the hourly change budget, and 08's scope names. Alternatively, drop "adjustable in Settings" from REQ-AGT-17.
- Status: closed — REQ-AGT-19 now decides the send outcome with a single test: `edited` if the body sent differs from the agent's last write, whatever made the change (a queue edit with `I` before Approve, or a compose edit after it), and `approved` otherwise. It cites 05 REQ-CMP-53. Acceptance (g) covers the case that was missing: queue edit with `I`, Approve, send unchanged → one event, `outcome=edited`. The 05 row in 08's cross-file table uses the same rule, and so do 05 REQ-CMP-53 ("`approved` if the body is unchanged since the agent wrote it, otherwise `edited`") and 05's D8 terminal-event table. D57 still holds: the event comes once, at the terminal event, and never at Approve.
  - Earlier re-review at 69dfa7e: partly fixed. REQ-AGT-19 now emits `draft_reviewed` once, at send, Discard or Reject, never at Approve, and Acceptance (c) checks that no event appears between Approve and send. That half of the finding is resolved. What is still missing is the outcome rule, which does not cover every case:
  - REQ-AGT-19 says `approved` if "the body sent is unchanged since the agent's last write", and `edited` if "it was changed in compose after Approve". These two conditions do not cover every draft. 05 line 131 lets the human edit the draft in the queue with `I` **before** Approve. A draft edited that way and then approved and sent unchanged fails the `approved` test, because the body differs from the agent's last write. It also fails the `edited` test, because nothing changed after Approve. 08 gives it no outcome, although "exactly one outcome" is required. 05 line 133 and REQ-CMP-53 both say a queue edit reports `edited`.
  - The 05 row in 08's cross-file table repeats the same two clauses ("changed in compose after Approve"), so it has the same gap.
  - Fix in **08**: decide the send outcome by one test. `approved` if the body sent equals the agent's last write. `edited` otherwise, whether the change was made in the queue or in compose. Add an Acceptance case: edit in the queue with `I`, Approve, send unchanged → one event, `outcome=edited`. Make the same change to the 05 row.
  - Original finding: REQ-AGT-19 contradicts D57 on when `draft_reviewed` is emitted and what `approved` and `edited` mean.
  - D57 says the event is emitted once, at the terminal event. On send it is `approved` if the body is unchanged since the agent wrote it, or `edited` if it changed in compose after Approve. Approve only writes the provider draft and emits nothing.
  - REQ-AGT-19 defines `approved` as "Approved unchanged" and `edited` as "Approved after a human edit", and never says the event waits for send. Its Acceptance ("Approving a second draft after changing one word produces `outcome=edited`") requires an event at Approve, which D57 forbids.
  - An implementation built from 08 emits at Approve. It then reports `approved` for a draft that the human rewrote in compose before sending, and it never reports the send.
  - Fix in **08**: say the event is emitted at the terminal event (send, Discard or Reject) and never at Approve. Define `approved` and `edited` by whether the body at send differs from the agent's last write. Change the Acceptance to: approve, change one word in compose, send → `edited`; approve and send unchanged → `approved`; no `draft_reviewed` event between Approve and send.
  - Fix the 05 cross-file row ("Approve-after-edit reports `edited`") the same way. 05 REQ-CMP-53 has the same Approve-time wording and is reviewed separately.
- Status: closed — REQ-AGT-14 now caps each write call at `mcp.max_batch` (1–100, default 50, D56) under a fixed ceiling of 100. Over the setting but at most 100 IDs returns `-32602` `batch_too_large` and changes nothing. Over 100 IDs returns `-32602` `invalid_params`. The Errors table has a `batch_too_large` row with `data.max_batch`. The Acceptance covers 60 IDs refused under the default setting and accepted once the setting is 100. All of this matches 12 REQ-SET-25 and the 12 stepper (1–100, default 50, `mcp.max_batch`). 15 REQ-SEC-22's "at most 100" still holds as the ceiling, and sharing `-32602` keeps SEC-22's "invalid-params or queued" rule.
  - Original finding: REQ-AGT-14 has only the fixed ceiling of 100 IDs. D56 makes 08 the owner of a configurable batch cap of 1–100 with a default of 50, and 08's own `12-settings.md` row cites "the batch cap of REQ-AGT-14 (1–100, default 50)". REQ-AGT-14 contains neither the setting nor the default.
  - So 08 does not define what a 60-ID `set_labels` returns under the default settings. Read as written, REQ-AGT-14 accepts it, while the 12 pane that mirrors 08 says the cap is 50.
  - Fix in **08**: REQ-AGT-14 caps a call at the client's batch setting (`mcp.max_batch`, 1–100, default 50) and rejects more with `-32602`. Add an Acceptance case: with the default setting, 51 IDs return `-32602` and 50 succeed. Keep 101 IDs as the hard ceiling. 15 REQ-SEC-22's "at most 100 messages a call" still holds as the ceiling.
- Status: closed — The Errors precedence list is now `agents_paused`, `rate_limited`, `read_rate_limited`, `scope_not_granted`, `invalid_params`, `batch_too_large`, `class_lower_rejected`, `draft_not_editable`, so every `data.reason` in the table has a rank. It says that a call over the 100-ID ceiling reports `invalid_params`, which matches REQ-AGT-14. A new Acceptance line covers the original ambiguity: a 60-ID `set_labels` without `write:labels` under default settings returns `-32003` `scope_not_granted`. Putting `agents_paused` first matches REQ-AGT-35 and 15 REQ-SEC-24, which both say the global pause takes precedence over `rate_limited`, and REQ-SEC-24's Acceptance (pause on → `-32010` for an over-budget client). It also matches 12 REQ-SET-11.
  - Original finding: The Errors table's precedence list omitted `batch_too_large` and `draft_not_editable`. The list is "`agents_paused`, `rate_limited`, `read_rate_limited`, `scope_not_granted`, `invalid_params`, `class_lower_rejected`", and REQ-AGT-14 added `batch_too_large` without placing it. So 08 does not say which code a 60-ID `set_labels` returns, under default settings, from a client that lacks `write:labels`: `-32003` `scope_not_granted` or `-32602` `batch_too_large`. Both are valid readings, and a client branching on `data.reason` (as the table invites) behaves differently. The same gap applies to `draft_not_editable` (`-32013`).
  - Fix in **08**: place `batch_too_large` in the list, after `scope_not_granted` and with `invalid_params`, and also place `draft_not_editable`. Then every reason in the table has a rank.

Other checks found no contradiction:
- REQ-AGT-17's read limits (120 calls/min, 2,000 bodies/hr, `-32012` audited as `read_rate_limited`) match 15 REQ-SEC-33 and D56.
- The 600 changes/hr limit and 60 write calls/min match D56 and 15 REQ-SEC-22.
- REQ-AGT-35 matches D80 and 15 REQ-SEC-24.
- The never-send rules match D32.
- Re-review at 69dfa7e:
  - Error codes are consistent across 08, 12 and 15. `-32003` `scope_not_granted` appears in 08 REQ-AGT-06 and 15 REQ-SEC-19. `-32010` `agents_paused` appears in 08 REQ-AGT-35, 12 REQ-SET-11, 14 and 15 REQ-SEC-24. `-32011` `rate_limited` and `-32012` `read_rate_limited` appear in 08 REQ-AGT-17, 12 REQ-SET-25 and 15 REQ-SEC-24/33. `-32602` `batch_too_large` appears only in 08, and 12's stepper uses the same key and range.
  - 12 REQ-SET-25's scope checkboxes and defaults match REQ-AGT-06.
- Re-review at 3531fb1: final scan of 08 against decisions D29–D57 and D80–D82, 05, 12 and 14 found no new defect.
  - The batch cap (REQ-AGT-14, Errors table) matches D56, 12's `mcp.max_batch` stepper (1–100, default 50) and REQ-SET-25.
  - The pause semantics match D80, 12 REQ-SET-11 and 14 REQ-PLT-09.
  - The scope names match 12 REQ-SET-25 and 15 REQ-SEC-19.
  - The `draft_reviewed` rule matches D57 and 05 REQ-CMP-53.
## Verdict
Verdict: PASS
