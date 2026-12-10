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
| D60 | Local search index: SQLite FTS5 inside the SQLCipher store (replaces D9's tantivy, which would need a custom encrypted Directory) | FTS5 in SQLCipher | not posted | SRC, SEC |
| D61 | Local SPF re-verification | None: provider SPF verdict only, labelled "provider only"; DKIM and DMARC re-verified locally | not posted | RDR, SEC |
| D62 | Authentication-Results trust and sender-claimed headers | Trust only the topmost provider-id header above the provider's first Received hop; show all others under "claimed by sender" (not ignored) | not posted | RDR, SEC |
| D63 | WebView thread layout, if WebView wins the spike | One pooled WKWebView per expanded card (max 8 live), clipped by one container view | not posted | RDR |
| D64 | Attachment text extraction owner and engine | ATT owns it; sandboxed `riffle-extract` helper (PDFKit plus pure-Rust OOXML); Later local-index milestone | not posted | ATT, SRC, AGT, SEC |
| D65 | Calendar invite cards and RSVP | Later, as VISION says; `.ics` is an ordinary attachment in MVP; Google-organised invites default to "Respond in Google Calendar" | not posted | ATT |
| D66 | Attachment library key (`G A` is Agent Drafts) | `G F` | not posted | ATT, KEY |
| D67 | Tracker-pixel size rule | Declared width or height of 2 px or less, CSS-hidden images, and tracker-list hosts; undeclared sizes are fetched for allowed senders | not posted | RDR, SEC |
| D68 | Saved-search unread counts in MVP | One threads.list page per account, exact to 99 then "99+", at most every 5 min, first 10 searches | not posted | SRC |
