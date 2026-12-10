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
| D12 | Important view: Gmail's `IMPORTANT` counts only as the stage-8 default (overrides VISION's `IMPORTANT ∪ STARRED ∪ rules`; rejected: VISION's union, because Gmail marks much CI mail important) | Stage-8 default only; starred non-critical threads still show in Important | 973f68236150 | TRI |
| D13 | MVP scope: promote the four-class classifier, Screener, mute and snooze into the MVP (VISION lists only the Important/Other split and marks snooze later) | Promote all four | fa530d1f6612 | TRI, MAP |
| D14 | Reclassify must not be bound to `C` (Compose in Gmail and Superhuman); the key itself is chosen in 09 per D29 | Compose keeps `C`; 01 and 03 name commands, not keys | not posted | TRI, KEY |
| D15 | Screener seeding and bypass (changes D2): seed from Sent recipients plus senders read, starred or replied to in 24 months; mail decided at stages 1–5 bypasses the Screener; mail in the inbox at connection is never screened | Yes | not posted | TRI |
| D16 | Riffle state on client Workspaces (changes D8): per-account "Store Riffle state on this account", Local only by default for client Workspaces (no `riffle/*` labels, no `riffle/state` message) | Local only for client Workspaces; On for personal and administered | not posted | TRI, USR, SEC |
| D17 | An authenticated critical detector overrides user rules and sender memory unless a rule opts in ("Also applies to critical mail", off by default) | Yes | not posted | TRI |
| D18 | No sender avatars, Gravatar, BIMI logos or favicons fetched; initials in the account colour instead | No fetching | not posted | USR, RDR, SEC |
| D19 | macOS notifications per class: Critical on, Important, Notifications and Marketing off by default | Yes | not posted | TRI, SET |
| D35 | Screener default resolves D2 vs D53: on by default for accounts with Ownership = Mine, off for administered and client accounts (user can enable). Seeded from Sent; screened mail keeps INBOX on the provider. D53 supersedes D2's "every account" | As stated | orchestrator | TRI, SET, PRV |
| D36 | Sidebar views and their names are owned by 03 (TRI); 10, 11, 12 and 13 reference 03's view list and never define views of their own | 03 is canonical | orchestrator | WIN, MNU, SET, APP |
| D37 | Notification defaults: Important mail = Banner (D54 and 12 win); D19's "Important off" is superseded. Critical = Banner + sound; all other classes None | As stated | orchestrator | TRI, SET |
| D38 | Update feed: Sparkle appcast at `https://github.com/devergehq/riffle/releases/latest/download/appcast.xml`; allowed update hosts are `github.com` and GitHub's release-asset CDN hosts (`objects.githubusercontent.com`, `release-assets.githubusercontent.com`). 14 names this; 01 references it | As stated | orchestrator | USR, PLT, SEC |
| D40 | Microsoft Entra registration: Deverge-tenant multi-tenant public client gets Microsoft publisher verification (AI Cloud Partner Program ID) before Tier 2 ships; until then client M365 tenants need admin consent | Verify before Tier 2 | 300c9320d2b1 | PRV |
| D41 | Google Cloud layout: one External project, In production, one Desktop client reused for every Google account; an Internal Deverge project is optional hardening | One External project | f5bcfbfc8795 | PRV |
| D42 | Tier 3a generic IMAP/SMTP authenticates with app passwords only at launch; user-configured OAUTHBEARER/XOAUTH2 endpoints come in a later milestone | App password only at launch | not posted | PRV |
| D43 | Triage state record (snooze due times, Screener decisions) on non-Gmail providers: Graph hidden folder (`isHidden`), IMAP `Riffle/State` folder, JMAP role-less `Riffle State` mailbox | Yes | not posted | PRV, TRI |
| D44 | IMAP servers without keyword support: device-only local labels as a marked exception to VISION's "no local-only triage state" | Allow, marked device-only | 9f8640e8e954 | PRV, TRI |
| D45 | Data-owner class defaults to `client` unless the address's domain is on the own-domains list, seeded with deverge.com.au and consumer webmail domains | Seed with deverge.com.au and consumer domains | 0661947ae934 | SEC, AGT |
| D60 | Local search index: SQLite FTS5 inside the SQLCipher store (replaces D9's tantivy, which would need a custom encrypted Directory) | FTS5 in SQLCipher | not posted | SRC, SEC |
| D61 | Local SPF re-verification | None: provider SPF verdict only, labelled "provider only"; DKIM and DMARC re-verified locally | not posted | RDR, SEC |
| D62 | Authentication-Results trust and sender-claimed headers | Trust only the topmost provider-id header above the provider's first Received hop; show all others under "claimed by sender" (not ignored) | not posted | RDR, SEC |
| D63 | WebView thread layout, if WebView wins the spike | One pooled WKWebView per expanded card (max 8 live), clipped by one container view | not posted | RDR |
| D64 | Attachment text extraction owner and engine | ATT owns it; sandboxed `riffle-extract` helper (PDFKit plus pure-Rust OOXML); Later local-index milestone | not posted | ATT, SRC, AGT, SEC |
| D65 | Calendar invite cards and RSVP | Later, as VISION says; `.ics` is an ordinary attachment in MVP; Google-organised invites default to "Respond in Google Calendar" | not posted | ATT |
| D66 | Attachment library key (`G A` is Agent Drafts) | `G F` | not posted | ATT, KEY |
| D67 | Tracker-pixel size rule | Declared width or height of 2 px or less, CSS-hidden images, and tracker-list hosts; undeclared sizes are fetched for allowed senders | not posted | RDR, SEC |
| D68 | Saved-search unread counts in MVP | One threads.list page per account, exact to 99 then "99+", at most every 5 min, first 10 searches | not posted | SRC |
| D100 | M1 scope: one Google account (personal Gmail) vs VISION's multi-account MVP | One account in M1; multi-account in M2 | not posted | MAP |
| D101 | When a cross-provider requirement counts as shipped | In the first milestone whose exit test runs its whole acceptance line (Google half built in M1, counted in M3) | not posted | MAP |
| D102 | "Per provider" acceptance in REQ-PRV-20 and REQ-PRV-34 | The providers shipped by that milestone; JMAP (Tier 3b, REQ-PRV-18) is Later and its case is re-run then | not posted | MAP, PRV |
| D103 | Milestone for the local tantivy index and offline search | M2, after spike S3; M1 uses provider search plus the five-minute local merge | not posted | MAP, SRC |
| D104 | Milestone for the attachment library | M2, with the local index | not posted | MAP, ATT |
| D105 | Calendar invite cards and iTIP replies (REQ-ATT-22, REQ-ATT-23) | Later, per VISION; an iTIP reply is a send path needing its own review | not posted | MAP, ATT |
| D106 | Windows CI build and stub platform traits before M4 | Required from M1 (REQ-PLT-02, REQ-USR-17) | not posted | MAP, PLT |
| D107 | M0 time box | Five working days plus the OAuth day-8 refresh wait; M0 closes by working day 9 | not posted | MAP |
| D108 | A spike hits its kill criterion | Take the pivot in the risk register at once and record a decisions row the same day | not posted | MAP |
| D109 | Four-class classifier, Screener, mute and snooze | Ship in M1, following D13 | not posted | MAP, TRI |
| D80 | Global "Pause agents" semantics: refuse every MCP call (15 REQ-SEC-24, 12 REQ-SET-11) vs refuse writes only, with `agents_paused` (-32010), stop the inbox agent's model calls, and keep reads, subscriptions and the event log working | Writes only; revoking a client is the way to cut off reads (08 REQ-AGT-35). 15 and 12 to align | not posted | AGT, SEC, SET, PLT |
| D81 | Agent Drafts outcomes reported to the authoring agent: Approve / Edit / Discard only vs adding Reject with an optional reason; `draft_reviewed` outcomes `approved \| edited \| discarded \| rejected` | Add Reject with optional reason (05 to add it to the queue) | not posted | AGT, CMP |
| D82 | MCP `set_class` writes the stage-6 input label `ai/class/<class>`, which 03's pipeline resolves into `riffle/class/*`, vs writing `riffle/class/*` directly | `ai/class/*` input label (03 unchanged) | not posted | AGT, TRI |
| D83 | System notifications: GPUI 0.3 `show_system_notification` for posting and responses, with `riffle-platform` only for the permission status GPUI lacks, vs `riffle-platform` for all notification work | GPUI for posting, `riffle-platform` for status (verified at gpui tag v0.3.0) | not posted | PLT |
| D84 | `SecretStore` implementation: declared in `riffle-core`, implemented in `riffle-platform` on the data-protection Keychain and Credential Manager (split entries), vs GPUI `write_credentials` (internet-password items with no access group; Windows refuses blobs over 2,560 bytes) | `riffle-platform`; GPUI credentials unused | not posted | PLT, SEC |
| D85 | `riffle-sendd` packaging and store access: a helper app `Contents/Library/LoginItems/RiffleSendHelper.app` with its own provisioning profile and Riffle's keychain access group, run by an `SMAppService` launch agent every 60 s only while a Gmail scheduled send exists, opening the store only while holding `writer.lock` (exits if the app holds it) | As stated | not posted | PLT, CMP, SEC |
| D86 | Performance gating: REQ-PLT-19/21/22 as a required CI check on self-hosted runner `riffle-bench-m1` (Mac mini M1 8 GB, macOS 15); REQ-PLT-20 (ProMotion frame times) as a manual per-milestone run on a 14-inch MacBook Pro, recorded in `bench/manual/<milestone>.json` | As stated (needs a self-hosted Mac mini) | not posted | PLT, MAP |
| D39 | Local search index = SQLite FTS5 inside the SQLCipher store (D60 wins over the encrypted-tantivy option); REQ-SEC-38 aligns to it | FTS5 in SQLCipher | orchestrator | SRC, SEC, PLT |
| D46 | Non-trusted Authentication-Results headers: shown in the metadata panel under "Claimed by sender" (D62), never used for any warning, badge or class decision. REQ-SEC-13 aligns: "ignored for verdicts, displayed as claimed" | As stated | orchestrator | RDR, SEC |
| D47 | Decrypted hand-off copies (Open, Open with, drag-out, Copy) live in the 0700 per-session decrypt dir as 0400 files until Riffle quits, and are wiped on quit and again at next launch; Quick Look copies are wiped when the panel closes. REQ-SEC-07 aligns to 06 | As stated | orchestrator | ATT, SEC |
| D48 | Provider trust-boundary data (inbound boundary hosts and authserv-id per provider) is defined in 02 (PRV) and referenced by 04 and 15 | 02 owns | orchestrator | PRV, RDR, SEC |
| D49 | M1 = multi-account Google (personal Gmail + Workspace accounts, unified inbox, Critical band, Screener) so Patrick can cancel Superhuman at M1 exit; MCP/agents stay in M2. Supersedes D100's single-account M1 | Multi-account Google in M1 | orchestrator | MAP, USR, TRI |
| D70 | Mute key: `M` (09 draft) vs `Shift-M` (03 draft, Superhuman) | `Shift-M` in both presets, so Mute is no longer a preset difference | not posted | KEY, TRI, MNU |
| D71 | Screener keys: `Y`/`N` (03) vs `Y`/`B` (09) vs `Y`/`X` (11); 11's "Send to Feed" | `Y` screen in, `N` screen out; Send to Feed dropped (03 has no Feed class) | not posted | KEY, TRI, MNU |
| D72 | Reclassify key: `C` then `1`–`4` (collides with Compose) vs another chord | `Shift-C` then `1`–`4`, and `Shift-C` then `S` applies the class to the sender; `C` stays Compose | not posted | KEY, TRI, MNU |
| D73 | Go-to chords and single keys for every view | `G I` Inbox (Critical band + Important), `G O` Other (repeat cycles), `G N` Notifications, `G P` Marketing, `G Y` Screener, `G S`, `G D`, `G T`, `G E` All Mail, `G A` Agent Drafts, `G F` Files (D66), `G M` Muted, `G Z` Snoozed, `G Q` Outbox, `G L` picker; `W` opens Possibly critical; 11's Critical and Feed go-tos removed | not posted | KEY, TRI, MNU, ATT |
| D74 | Account and view shortcuts: 11's `⌘1`–`⌘9` views / `⌃1`–`⌃9` accounts, 02's `G 1`–`G 9`, vs D23 | D23 stands: `⌘0` all accounts, `⌘1`–`⌘9` accounts; views by `G` chords; `⌃1`–`⌃9` never bound (Spaces); Message Viewer loses `⌘0` | not posted | KEY, MNU, PRV |
| D75 | Re-auth key: `R` only in a focused banner (02) vs also a key from the list | Both: `R`/`Enter` in the focused banner (reached with `Ctrl-Tab`, since `Tab` switches splits), plus `Shift-R` from the list or reader; `R` elsewhere is Reply | not posted | KEY, PRV |
| D76 | Undo-send durability: in-memory hold vs persisted Outbox entry; behaviour on quit, crash and sleep | Persisted `held` Outbox entry; `Cmd-Q` offers Send Now and Quit (default) / Quit and Send at Next Launch / Cancel; after crash or wake the 15-minute overdue rule applies; sends share the one undo stack | not posted | CMP, TRI, PLT |
| D77 | `Cmd-Z` in a text field: triage undo (Global) vs text undo | Text undo in every text context, also during an undo-send hold; the send is undone with `U`, the toast or the palette | not posted | KEY, CMP, MNU |
| D78 | Windows exceptions for keys the system takes: Actual size (`Ctrl+Shift+0` is a layout hotkey) and Sidebar (`Ctrl+Shift+S` is Save As, `Ctrl+Shift+B` is Bcc) | Actual size `Ctrl+Shift+Backspace`; Sidebar `Ctrl+Shift+E`; `Ctrl+Shift+digit`, `Ctrl+Alt`, `Win` and `Alt+letter` never bound | not posted | KEY, MNU |
| D79 | Agent Drafts keys and the Pause agents shortcut (11's `⌥⌘D` is the system Dock toggle) | `Enter` Approve, `I` Edit, `Delete`/`#` Discard, `Shift-Delete` Reject with reason (D81); never `Cmd-Enter`; `agents.toggle_pause` on `⇧⌘.` / `Ctrl+Shift+.`; Agent Drafts window reached by `G A` | not posted | KEY, CMP, AGT, MNU, SEC |
| D56 | MCP limits and scope names are owned by 08 (AGT): batch cap 1–100 (default 50), read limits 120 calls/min and 2,000 bodies/hr, 600 changes/hr, scopes `read:*`/`write:*`. 12's Agents & MCP pane mirrors 08's values and names exactly | 08 is canonical | orchestrator | AGT, SET |
| D57 | Agent-draft `draft_reviewed` is emitted once, at the terminal event: on send → `approved` (body unchanged since the agent wrote it) or `edited` (changed in compose after Approve); on discard → `discarded`; on Reject → `rejected` with reason. Approve itself only writes the provider draft (D34) and emits nothing | As stated | orchestrator | CMP, AGT |
| D90 | Menu bar set and order: the brief's nine menus vs adding Format for compose commands | Ten menus in Apple Mail's order with Go after View: Riffle, File, Edit, View, Go, Mailbox, Message, Format, Window, Help | not posted | MNU |
| D91 | Account colour palette (the old Blue matched the accent; the old Orange sat in the red family) | Cyan, Ochre, Orchid, Forest, Mauve, Olive, Umber, Mustard, chosen by script; no blue, no orange or red | not posted | APP, SET, MNU |
| D92 | The seven alternative accents and the "Follow system accent" mapping | Indigo, Purple, Pink, Teal, Green, Sky, Graphite; macOS Red → Pink, Orange and Yellow → Graphite (red is Critical, amber is warning) | not posted | APP, SET |
| D93 | When the notification permission prompt appears, given Critical banners are on by default (D37) | Once, after the first account finishes connecting; never at first launch with no accounts (14 REQ-PLT-07 to align) | not posted | SET, PLT |
| D94 | Mail polling while Riffle is hidden | Same interval as when shown (default 30 s); the old 5 min hidden interval is dropped so Critical banners arrive within 60 s | not posted | SET, PLT |
| D95 | Crash reports default | Off (opt-in toggle), not "Ask" (REQ-SEC-27) | not posted | SET, SEC |
| D96 | Toolbar height in Compact density (44 pt) vs a fixed band, since GPUI sets the traffic-light position only at window creation | 52 pt in every density; other density heights scale with the text-size factor | not posted | WIN, APP |
| D97 | Account-colour distance from the accent: ΔE00 ≥ 20 from all eight accent sets (review example) vs a split limit | ΔE00 ≥ 20 from Riffle Blue and from `critical.text`, ≥ 10 from the seven alternatives; a script search found no eight-colour palette clearing 20 against all eight sets | not posted | APP |
| D98 | Chord timeout slider range: 500–2000 ms (09's change list) vs 1000–2500 ms (SET review) | 1000–2500 ms, default 1500 ms; 09 D6 rejects 1000 ms as too short a default, so nothing shorter is offered | not posted | SET, KEY |
| D99 | Text size vs zoom | Text size (11–18 pt) scales the whole UI including row heights; zoom (⌘= / ⌘−) scales only reader and compose content, 50–300 %, per window | not posted | APP, MNU, SET |
