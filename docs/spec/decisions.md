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
| D12 | Important view: Gmail's `IMPORTANT` counts only as the stage-8 default (overrides VISION's `IMPORTANT ∪ STARRED ∪ rules`; rejected: VISION's union, because Gmail marks much CI mail important) | Stage-8 default only; starred non-critical threads still show in Important | 973f68236150 | TRI |
| D13 | MVP scope: promote the four-class classifier, Screener, mute and snooze into the MVP (VISION lists only the Important/Other split and marks snooze later) | Promote all four | fa530d1f6612 | TRI, MAP |
| D14 | Reclassify must not be bound to `C` (Compose in Gmail and Superhuman); the key itself is chosen in 09 per D29 | Compose keeps `C`; 01 and 03 name commands, not keys | not posted | TRI, KEY |
| D15 | Screener seeding and bypass (changes D2): seed from Sent recipients plus senders read, starred or replied to in 24 months; mail decided at stages 1–5 bypasses the Screener; mail in the inbox at connection is never screened | Yes | not posted | TRI |
| D16 | Riffle state on client Workspaces (changes D8): per-account "Store Riffle state on this account", Local only by default for client Workspaces (no `riffle/*` labels, no `riffle/state` message) | Local only for client Workspaces; On for personal and administered | not posted | TRI, USR, SEC |
| D17 | An authenticated critical detector overrides user rules and sender memory unless a rule opts in ("Also applies to critical mail", off by default) | Yes | not posted | TRI |
| D18 | No sender avatars, Gravatar, BIMI logos or favicons fetched; initials in the account colour instead | No fetching | not posted | USR, RDR, SEC |
| D19 | macOS notifications per class: Critical on, Important, Notifications and Marketing off by default | Yes | not posted | TRI, SET |
