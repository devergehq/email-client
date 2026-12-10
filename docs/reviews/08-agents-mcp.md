Reviewer-session: 01d9cdd4-26f9-45bd-b8b3-53797ff440f2
Reviewed: 6deb71239a80c53886acefed933fb81fb79173fc
Previous reviewer-session: 08ef1e97-ce98-41cf-83c8-d1ec3fd2f597 (reviewed 5dca3e18)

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
- Status: open — REQ-AGT-10's compile-fail Acceptance tests the wrong thing ("A `trybuild` compile-fail test that names `HumanCaller` from `riffle-mcp` fails to compile").
  - `HumanCaller` is the capability that `riffle-core`'s public action API takes (15 line 75: "the `core` action API takes a `Caller` capability … `HumanCaller` token"; 14 crate layout: `riffle-core` holds "the `Caller` capability").
  - `riffle-mcp` depends on `riffle-core`, so naming the type compiles in any correct implementation, and this Acceptance fails against correct code.
  - 15 REQ-SEC-20 states the actual guarantee: `riffle-mcp` "cannot **construct**" a `HumanCaller`, and calling `core::send` from it does not compile.

  Fix in **08**: change the test to "constructs a `HumanCaller` (or calls a `HumanCaller`-gated action such as `core::send`) from `riffle-mcp`". 08's own cross-file note on 15 D5 already identifies the constructor mechanism as the real gate.
- Status: open — Read rate limits from 15 have no place in 08's error contract (Errors table, REQ-AGT-15, REQ-AGT-17, REQ-AGT-35; against 15 REQ-SEC-33, which requires a read rate-limit error that is audit-logged as `read_rate_limited`). 08 owns the error codes, but:
  - its only `rate_limited` row (`-32011`) is defined as "a **write** while this client is paused by its write budget";
  - REQ-AGT-15's outcome enum (`ok`, `denied`, `paused`, `rate_limited`, `class_lower_rejected`, `error`) has no `read_rate_limited`;
  - REQ-AGT-17 and REQ-AGT-35 state without qualification that reads continue;
  - the precedence list has no entry for a read limit.

  So the 121st `get_thread` in a minute has no defined code in 08, and an implementation built from 08 alone fails REQ-SEC-33's Acceptance. Fix in **08**:
  - add the read limit (120 calls a minute and 2,000 bodies an hour, from 15) to the Errors table, either as `-32011` with `data.reason = "read_rate_limited"` or as its own code;
  - add `read_rate_limited` to REQ-AGT-15's outcomes and place it in the precedence order;
  - qualify "reads continue" in REQ-AGT-17 and REQ-AGT-35 as "subject to REQ-SEC-33";
  - add an Acceptance line in which `bob`'s 121st read in a minute returns that code with an audit entry, while its writes are unaffected.
## Verdict
Verdict: CHANGES
