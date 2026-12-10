# Decisions log

Choices only Patrick can make. Each one was posted to Allele's decision list or is listed here, and work continues with the assumed option until he answers.

| # | Question | Assumed | Posted | Where it lands |
|---|---|---|---|---|
| D1 | `E` Done: archive (remove INBOX) vs a `riffle/done` label | Archive | b6b15c1fd007 | TRI, AGT |
| D2 | Screener on by default, seeded from 24 months of Sent, screened mail keeps INBOX | Yes | 706b6429ed76 | TRI |
| D3 | Microsoft Entra app registration owner | Riffle-owned multi-tenant app in the Deverge tenant, unverified, BYO override | 9747ffc4bef7 | PRV |
| D4 | Client accounts without written consent | Add them, excluded from agents and remote models until consent is recorded | 90fb3af8b344 | SEC, AGT |
| D5 | Working name | Riffle | baa05ffdfe11 | all |
| D6 | Gmail's IMPORTANT marker alone puts mail in Important | Only as the last-resort default | not posted (cap of 5) | TRI |
| D7 | Request `gmail.settings.basic` to mirror rules and mutes as Gmail filters | No for MVP; opt-in later | not posted | TRI, PRV |
| D8 | Snooze and Screener state kept in a hidden `riffle/state` message per account | Yes | not posted | TRI |
| D9 | Local search index: tantivy (overrides VISION's "SQLite+FTS"; FTS5 rejected) | tantivy | not posted | SRC |
| D10 | Renderer tie-break if both spike harnesses pass | Blitz | not posted | RDR |
| D11 | Cloud attachments (Drive/OneDrive): shown as link chips only, no extra OAuth scopes in v1 | Yes | not posted | ATT |
| D20 | Default keymap: VISION keys (U undo, Z snooze, H metadata) with a "superhuman" preset available | VISION keys default | not posted | KEY |
| D21 | Undo-send default window | 10 s (Off/5/10/20/30) | not posted | CMP |
| D22 | Gmail send-later: local login-item daemon only (token never leaves Keychain) vs self-hosted worker | Local daemon | not posted | CMP, PLT |
| D23 | ⌘0 unified, ⌘1–9 accounts; zoom Actual Size moves to ⌥⌘0 | Yes | not posted | KEY, MNU |
| D24 | Agent drafts stay local in the review queue, never written to Gmail Drafts | Local only | not posted | AGT, CMP |
| D25 | Keep running with window closed (default on); open at login (default off); menu bar extra | Yes | not posted | PLT, SET |
| D26 | Distribution: Developer ID, not sandboxed, outside Mac App Store (paid Apple Developer membership) | Yes | not posted | PLT |
| D27 | Cloud key for built-in agent applies only to accounts ticked one by one; client Workspaces excluded by default | Yes | not posted | AGT, SEC |
| D28 | Minimum macOS 13 | 13 | not posted | PLT |
| D50 | Default layout: three-pane, reader collapsible to Superhuman stacked mode | Three-pane | not posted | WIN |
| D51 | Accent colour | Riffle Blue #1F5FD6 (+7 alternatives) | not posted | APP |
| D52 | Dark-mode HTML mail default | Adapt, else white paper card | not posted | APP, RDR |
| D53 | Screener default scope | Personal accounts only (conflicts with D2: reconcile in review) | not posted | SET, TRI |
| D54 | Notification defaults | Critical: banner + sound; Important: banner; others off | not posted | SET |
| D29 | Single source of truth for key bindings: 09-keyboard-commands.md owns every binding; 03, 06, 11 and 02 reference commands by name and defer to its table | 09 is canonical | orchestrator | KEY, MNU, TRI, ATT, PRV |
| D30 | MCP transport: stdio + 0600 Unix socket by default; loopback Streamable HTTP is opt-in (off), token-bound, Origin-checked, for local clients only. Cloud agents (e.g. ChatGPT "Bob") are not reachable in v1 and keep using Gmail directly | As stated (15 owns transport) | orchestrator | AGT, SEC |
| D31 | Canonical owners: classification pipeline and class vocabulary → 03 (`riffle/class/{critical,important,notification,marketing}`); consent and the never-send type → 15; local store (SQLCipher) and credentials → 15; drafts-queue UI → 05, drafts tool contract → 08; crate layout and process model → 14 | As stated | orchestrator | all |
| D32 | Never-send capability type is named `HumanCaller` (15's name); send code lives only in a `riffle-send` crate that `riffle-mcp` cannot depend on, including transitively | As stated | orchestrator | AGT, PLT, SEC |
| D33 | `riffle-sendd` (send-later login-item helper) is a stated exception to the single-process model: it links `riffle-send` and the store, never `riffle-mcp`, and only runs when send-later is used | As stated | orchestrator | PLT, CMP |
| D34 | Agent drafts UI name is "Agent Drafts" (05); the design-manifest frame name stays "Agents — Drafts Review Queue". Drafts are written to the provider only on Approve | As stated | orchestrator | CMP, AGT |
| D40 | Microsoft Entra registration: Deverge-tenant multi-tenant public client gets Microsoft publisher verification (AI Cloud Partner Program ID) before Tier 2 ships; until then client M365 tenants need admin consent | Verify before Tier 2 | 300c9320d2b1 | PRV |
| D41 | Google Cloud layout: one External project, In production, one Desktop client reused for every Google account; an Internal Deverge project is optional hardening | One External project | f5bcfbfc8795 | PRV |
| D42 | Tier 3a generic IMAP/SMTP authenticates with app passwords only at launch; user-configured OAUTHBEARER/XOAUTH2 endpoints come in a later milestone | App password only at launch | not posted | PRV |
| D43 | Triage state record (snooze due times, Screener decisions) on non-Gmail providers: Graph hidden folder (`isHidden`), IMAP `Riffle/State` folder, JMAP role-less `Riffle State` mailbox | Yes | not posted | PRV, TRI |
| D44 | IMAP servers without keyword support: device-only local labels as a marked exception to VISION's "no local-only triage state" | Allow, marked device-only | 9f8640e8e954 | PRV, TRI |
| D45 | Data-owner class defaults to `client` unless the address's domain is on the own-domains list, seeded with deverge.com.au and consumer webmail domains | Seed with deverge.com.au and consumer domains | 0661947ae934 | SEC, AGT |
