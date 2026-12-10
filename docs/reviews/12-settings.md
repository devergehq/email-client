Reviewer-session: c49959ac-6ba5-4fe1-ba09-70e5f1697374
Reviewed: 74a27a1bbbbc33e35ad04638757805b034f574bd
## Findings
- Status: open — The Screener default is still unreconciled (Inbox & Triage › "Screener applies to", D2 vs D53). `decisions.md` D2 says the Screener is on by default for every account, seeded from Sent. D53 and 12 say "Personal accounts" only, and D53 itself says it conflicts with D2. 03 has no scope setting at all. "Personal accounts" is also undefined, because the Ownership control's values are Mine / I administer this Workspace / Client's Workspace. Under one reading the Screener is off for Deverge, where most of the machine mail lands. Required:
  - record one resolution in `decisions.md` that replaces D2 and D53;
  - define the scope in terms of the ownership values (for example "Mine" only, or "Mine + I administer");
  - add the scope to 03 as a REQ;
  - add a SET REQ whose Acceptance reads: a never-seen sender on a "Client's Workspace" account lands in Important or Other, not in Screener, under the default.

  Also apply 03's open review finding: machine mail decided by packs, rules or detectors bypasses the Screener.
- Status: open — Pane vocabulary does not match 03's views:
  - **Inbox & Triage › Views in the sidebar** lists Critical, Notifications and Feed as views. 03 has Inbox (with the Critical band), Other › Notifications / Marketing, Muted and Screened Out, and no Feed.
  - **View at launch** defaults to Important, while REQ-TRI-01 makes the unified Inbox the default view.
  - **The Notifications pane** has overlapping rows: "Other mail" (which is classes 3 + 4 in 03), "Notifications (class 3)" and "Feed and marketing". An Other-class message therefore matches two rows.

  Rename every row to 03's class and view names, give each class exactly one notification row, and set the launch view default to Inbox.
- Status: open — The Agents & MCP pane contradicts 08:
  - **Clients.** REQ-AGT-05 says a client exists only after a human creates it here, with its token shown once and a Regenerate action. 12 instead has "Approve new clients: Ask every time / Never", a connect-time approval model.
  - **Scopes.** REQ-AGT-06 defines nine scopes, and new clients get `read:meta`, `read:body` and `read:headers` by default. 12 uses `read`, `set_labels`, `mark_done`, `star` and `create_draft`, plus "Read only / Read + label / Read + label + drafts". 15's REQ-SEC-19 uses a third set (`label`, `triage`, `draft`), which must also change to 08's.
  - **Limits.** "Rate limit per client 60 calls/min" is not 08's write budget (600 changes per hour and 100 per minute, REQ-AGT-17). "Max messages per tool call 50" conflicts with 08's `limit≤100` and `limit≤500`.
  - **HTTP transport.** The Transports row omits the Streamable HTTP transport, which REQ-AGT-04 makes a setting (off, loopback only, with a port).

  Rewrite the pane from 08's model and scope names, and add an Acceptance line for client creation: the token is shown once, and reopening the client offers only Regenerate.
- Status: open — The built-in inbox agent has no controls. 08 (REQ-AGT-27 to REQ-AGT-31) and D27 specify several configurable things that no pane holds:
  - enable (default off);
  - endpoint preset (Ollama, LM Studio, llama.cpp, custom URL) and model;
  - Test connection;
  - a cloud key stored in the Keychain;
  - per-account ticks for a cloud endpoint, with client Workspaces unticked and a confirmation that names the provider;
  - the default scopes of the internal `inbox-agent` client;
  - the Low Power and battery-below-20 % pause.

  Add an "Inbox agent" section to Agents & MCP with these controls and their defaults, and a REQ whose Acceptance reads: with a cloud key and only the personal account ticked, a Deverge message produces no request to the cloud host.
- Status: open — The Keyboard pane contradicts 09:
  - **Presets.** 12 offers "Riffle / Gmail / Apple Mail". 09 and D20 define `riffle` and `superhuman`.
  - **Settings key.** 12 uses `keyboard.preset`; 09 calls it `base_keymap`.
  - **Sequence timeout.** 12 defaults to 1000 ms. 09's chord window is 1,500 ms, and 09's D6 explicitly rejects 1,000 ms.

  Change 12 to 09's presets, key name and 1500 ms default (slider range 1000–2500 ms).
- Status: open — Privacy & Security misses or contradicts 15 and 04:
  - **"Load from people in my contacts and Screener-allowed senders".** No spec gives Riffle a contacts source; 02 requests no People or Contacts scope.
  - **Remote-content exceptions.** REQ-SEC-09 requires a list of per-sender and per-domain exceptions that can be revoked in Settings, and 04 names a per-account allow setting. Neither control exists.
  - **Read receipts.** REQ-SEC-11's setting (prompt on `Disposition-Notification-To`, default off) is missing.
  - **Crash reports.** "Send crash reports" defaults to Ask, while 15 and REQ-SEC-27 say crash reporting is opt-in and off by default.

  Replace the contacts option with the exception table (sender, domain, account; each with a remove button), add the read-receipt control, set crash reports to Never by default (or state that Ask sends nothing until the user says yes), and point REQ-SET-17's Acceptance at the default value.
- Status: open — Other configurable things named elsewhere have no control:
  - **Menu bar extra** (REQ-PLT-09; D25): on by default when "keep running" is on.
  - **Attachment cache size cap** (REQ-ATT-03): default 5 GB.
  - **Account position, reorderable** (REQ-PRV-26 and REQ-PRV-27): it sets sidebar order, shortcuts and the default From.
  - **Hand-added aliases and signatures for Graph, IMAP and JMAP accounts** (REQ-PRV-25, REQ-CMP-16). 12's Send-as table is read-only and Gmail-only.

  The Accounts and Advanced panes are also written only for Gmail ("history 1234567", "Gmail API quota", History page size), although 02 ships Graph as Tier 2; give the Graph equivalents (delta token, throttling). Add each control with its default and key.
- Status: open — Undo settings conflict with 03. The "Undo toast stays for" default of 6 s contradicts REQ-TRI-26 ("Done · U to undo" for five seconds). The "Undo history" stepper allows 1–100, while REQ-TRI-25 requires the stack to hold at least 50 actions. Make the toast default 5 s (or change 03), and make the stepper range 50–500.
- Status: open — The background poll defeats Critical notifications. "Check for new mail" drops to 5 min while the app is hidden, which is exactly when the Critical banner (D54) matters, so a contract can arrive up to 5 minutes before Patrick hears of it. The Notifications pane also defaults "Allow notifications" to on, while REQ-PLT-07 asks for permission only "when the user first turns notifications on". Required:
  - keep the hidden-app interval at the user's chosen interval (or at most 60 s);
  - say when the permission prompt appears (recommended: after the first account is added, since Critical banners are on by default) and change REQ-PLT-07 to match;
  - add a REQ whose Acceptance reads: with Riffle hidden, a Critical fixture posts its banner within 60 s of arriving in Gmail.
- Status: open — The "Snippet lines" control (0/1/2, independent of density) contradicts 13. APP fixes Compact at 32 pt with a single line, and rejects free density knobs because they break row-height virtualisation. Either remove the control, or limit it to values that fit each density's row height and state those row heights in 13.
## Verdict
Verdict: CHANGES
