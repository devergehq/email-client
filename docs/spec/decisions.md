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
| D40 | Microsoft Entra registration: Deverge-tenant multi-tenant public client gets Microsoft publisher verification (AI Cloud Partner Program ID) before Tier 2 ships; until then client M365 tenants need admin consent | Verify before Tier 2 | 300c9320d2b1 | PRV |
| D41 | Google Cloud layout: one External project, In production, one Desktop client reused for every Google account; an Internal Deverge project is optional hardening | One External project | f5bcfbfc8795 | PRV |
| D42 | Tier 3a generic IMAP/SMTP authenticates with app passwords only at launch; user-configured OAUTHBEARER/XOAUTH2 endpoints come in a later milestone | App password only at launch | not posted | PRV |
| D43 | Triage state record (snooze due times, Screener decisions) on non-Gmail providers: Graph hidden folder (`isHidden`), IMAP `Riffle/State` folder, JMAP role-less `Riffle State` mailbox | Yes | not posted | PRV, TRI |
| D44 | IMAP servers without keyword support: device-only local labels as a marked exception to VISION's "no local-only triage state" | Allow, marked device-only | 9f8640e8e954 | PRV, TRI |
| D45 | Data-owner class defaults to `client` unless the address's domain is on the own-domains list, seeded with deverge.com.au and consumer webmail domains | Seed with deverge.com.au and consumer domains | 0661947ae934 | SEC, AGT |
