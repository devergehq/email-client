Reviewer-session: 08ef1e97-ce98-41cf-83c8-d1ec3fd2f597
Reviewed: 5dca3e18d013d1bfe36348f1f9f3617075f816d2
## Findings
- Status: open — Two classifiers that disagree (REQ-AGT-23, REQ-AGT-24, REQ-AGT-26, decision "Classification order"; against 03 "How classification works", REQ-TRI-07, REQ-TRI-12). 08 describes a rules engine with "default rules" followed by a model, while 03 defines an eight-stage pipeline (user override, user rules, sender memory, critical detectors, notification packs, agent, header heuristics, default). They contradict each other in three places:
  - REQ-AGT-24 sends "any message failing DMARC that claims a bank, payment or e-signature sender" to **Critical**. 03 requires a detector match that fails DKIM alignment to be classed **Important** with a warning. Putting spoofed bank or DocuSign mail into Critical, the most trusted band, rewards phishing and also contradicts REQ-SEC-15.
  - REQ-AGT-26 sends anything unresolved to Important. 03 sends unresolved mail through stage 7 (header heuristics) and stage 8 (default), where anything without list or bulk headers from a screened-in sender goes to Notifications.
  - REQ-AGT-26 only stops a *model* from moving mail *out of Critical*. REQ-TRI-12 stops *any agent* (built-in or MCP) from *lowering* a class set at stages 1–5.

  Fix in **08**:
  - State that `riffle-rules` is the engine for 03's stages 1–5 and 7–8, and that 08's "default rules" are 03's detector and notification packs, not a second set.
  - Make the built-in inbox agent and MCP `set_class` both feed stage 6.
  - Restate REQ-AGT-26 as REQ-TRI-12: raise allowed; lowering below a stage 1–5 result rejected with an error and an audit entry. Below-threshold model output falls through to stages 7–8.
  - Change the DMARC-fail rule in REQ-AGT-24 to "Important + failed-authentication warning".
  - Rewrite the REQ-AGT-26 Acceptance to match, adding a case where a detector-classified Notifications→Marketing lower by `bob` is rejected.
- Status: open — Class vocabulary is undefined and does not match 03 (Tools table `list_threads.view`, `set_class`, REQ-AGT-24, REQ-AGT-25, decision "Agent label namespace"). 03 fixes the labels as `riffle/class/{critical,important,notification,marketing}`. 08 never lists the label values. It calls class 3 "Unimportant" in REQ-AGT-24 and REQ-AGT-25, offers a `noise` view that no file defines, and leaves the `set_class` enum open. This needs no `routine` label (or any other fifth name). Fix in **08**:
  - Define the `set_class` enum as exactly `critical | important | notification | marketing`, mapping 1:1 to 03's labels.
  - Drop `noise`, or define it as 03's Other view.
  - Use "Notifications" (03's view name) wherever 08 says "Unimportant".
  - Also resolve 03's stage-6 `ai/class/*` label against 08's direct `riffle/class/*` write. Say whether `set_class` writes an `ai/class/*` input label that the pipeline then resolves (03's model) or writes `riffle/class/*` directly. If the latter, **03** must drop `ai/class/*`.

  Add an Acceptance line: `set_class(ids, "routine")` returns invalid-params.
- Status: open — Transport contradicts 15 and VISION (Transports table, REQ-AGT-04, decision "HTTP transport default"; against REQ-SEC-18, 15 D6, VISION architecture "stdio + 0600 unix socket"). 08 specifies a loopback Streamable HTTP listener (off by default). 15 forbids any TCP listener, loopback included, and its REQ-SEC-18 Acceptance (`lsof` shows no listening socket with MCP enabled) fails as soon as a user enables 08's HTTP. The brief also says ChatGPT and "Bob on ChatGPT" must be able to work the app. A cloud-hosted ChatGPT agent cannot reach stdio, a unix socket or `127.0.0.1`, and 08 says only "tunnel it yourself". That is also broken by 08's own Host check: REQ-AGT-04 rejects any `Host` other than `127.0.0.1:<port>`/`localhost:<port>` with 403, so tunnelled requests carrying the tunnel's hostname are refused. Fix:
  - **15** changes REQ-SEC-18 and D6 to allow 08's opt-in loopback HTTP (off by default, bearer token, Origin and Host checks), so `riffle-mcp`'s HTTP in 14's crate layout is legal.
  - **08** adds a decision for remote and cloud agents (ChatGPT/Bob). Either (a) a supported "remote access" mode, with an allow-listed public Host and a per-client token marked `remote`, or (b) an explicit statement that cloud-hosted ChatGPT agents are unsupported in v1 and Bob must run locally (stdio or socket).
  - Record the choice in `decisions.md` and post it to Patrick with `allele_decisions_post`, because it narrows "any agent can register".
  - Add an Acceptance line for whichever is chosen.
- Status: open — Client-account consent is weaker than 15 requires (REQ-AGT-07, REQ-AGT-30; against REQ-SEC-25, REQ-SEC-26, 15 D7, decisions D4/D27).
  - REQ-AGT-07 lets a human just toggle a "client Workspace" account on for an agent in the account picker. REQ-SEC-25 keeps a `client` account invisible to MCP until a consent record exists (grantor, date, document reference, allowed agent clients, allowed model endpoints).
  - REQ-AGT-30 lets a cloud endpoint process a client account after "a confirmation that names the provider". REQ-SEC-26 requires the endpoint to be listed in the consent record.
  - 08 also says "client Workspace" where 15 uses the data-owner class `client` (which also covers IMAP and Graph client accounts).

  Fix in **08**:
  - Key REQ-AGT-07 and REQ-AGT-30 off the `client` data-owner class and gate them on the REQ-SEC-25 consent record (allowed agent clients and allowed endpoints), not on a toggle or confirmation.
  - Extend the Acceptance lines: enabling a `client` account for `bob` in the picker without a consent record is refused, and is permitted once a record naming `bob` is saved.
- Status: open — The never-send guarantee has a gap in its crate graph, and it names a different type from 15 (REQ-AGT-10; against REQ-SEC-20/15 D5 and 14 crate layout).
  - 14 lists `riffle-gmail` as carrying "drafts, send", and the in-process MCP server must reach `riffle-gmail` (directly or via `riffle-sync`) to apply labels. The provider's send call is therefore in `riffle-mcp`'s dependency tree even if no crate named `riffle-send` is. REQ-AGT-10's `cargo tree … finds no riffle-send` check passes while a send function stays reachable.
  - 08 calls the token `HumanSendIntent`; 15 calls it `HumanCaller`.

  Fix in **08**, with **14** following:
  - Require that the provider send methods live only in `riffle-send` (the `Provider` trait used by sync has no send method, and `riffle-gmail` exposes send only through a separate `SendProvider` trait implemented in `riffle-send`).
  - Require that `riffle-core` itself does not depend on `riffle-send`.
  - Add an Acceptance check that `cargo tree -p riffle-mcp -e normal` contains neither `riffle-send` nor any crate exporting a `SendProvider` impl.
  - **15** renames `HumanCaller` to `HumanSendIntent`, or the reverse, so there is one name.
- Status: open — Drafts queue mismatch with 05 (Tools `create_draft`, REQ-AGT-18, REQ-AGT-19; against 05 D8, REQ-CMP-34, REQ-CMP-35; design manifest).
  - **Name:** 08 and the design manifest say "Agents — Drafts Review Queue". 05 says "Agent Drafts" (`G A`).
  - **Gmail write:** 08 writes to Gmail Drafts when a human "opens the draft in the composer and saves or sends it". 05 writes on **Approve**.
  - **Outcomes:** 08 has *open, edit, discard, reject with reason* and returns them to the agent as `draft_reviewed`. 05 has *Approve, Edit, Discard*, with no Reject or reason, so the `draft_reviewed outcome=rejected` that REQ-AGT-19 tests cannot be produced from 05's UI.

  Fix:
  - **05** adopts the manifest name "Drafts Review Queue" (keeping `G A`) and adds Reject with optional reason.
  - **08** replaces "opens … and saves or sends" with "Approves (05 REQ-CMP-35)", and lists the `draft_reviewed` outcomes as `approved | edited | discarded | rejected`.
- Status: open — The "Pause agents" kill switch is not in the MCP contract (no REQ; referenced by 14 REQ-PLT-09 `agents_paused` and 15's "kill switch"). 08 defines per-client pause after a budget (REQ-AGT-17) but no global pause, and no error code for either. Fix in **08**: add a REQ for a global pause covering MCP clients and `inbox-agent`. While paused, every write returns error `agents_paused` (and a budget pause returns `rate_limited`), reads continue, and events keep accruing. Acceptance: with pause on, `mark_done` from `bob` returns `agents_paused` and no label changes in Gmail; after resume the same call succeeds.
## Verdict
Verdict: CHANGES
