# Build ownership ledger (orchestrator)

| Worker (session) | Crates | Ids |
|---|---|---|
| build-core-store (bbea1689) | riffle-core, riffle-store | SEC (M1), google-half SEC-01/02/13, PLT-15, S3 spike |
| build-gmail-sync (0f468e9c) | riffle-provider, riffle-gmail, riffle-sync | PRV (M1), google-half PRV-07/08/09/17/19/20/34, PLT-16, PLT-18 |
| build-mime-render (52827da1) | riffle-mime, riffle-render | RDR (M1), google-half RDR-21, S1 spike; reader-view ids reported for the app wave |
| build-platform-send (324bd824) | riffle-platform, riffle-send, riffle-sendd, riffle-cli, riffle-mcp, riffle-agent, .github/ | PLT (M1) except 04/05/15/16/18, S5 spike |
| build-triage-rules (ab7d37c3) | riffle-triage, riffle-rules | TRI, AGT-23/24/25 |
| build-app-shell (a18bf022) | riffle-app (first) | WIN, APP, KEY, MNU, PLT-04, PLT-05, macos-half KEY-02/MNU-15/WIN-21 |
| wave 3: app feature workers | riffle-app modules | CMP, SRC, ATT, SET, USR, reader views, TRI views |

Manual evidence approved: 11 of 30. PLT-13, 27, 19, 20, 21, 22, 05 (VoiceOver part), 14, 06, 07, 11.

## Handed on from finished workers

- From gmail-sync: PRV-10 key half (Ctrl-Tab, R, Shift-R; call AccountSync::reauthenticate()), PRV-26/27 UI (Settings drag, Cmd-1 filter, live dot; model in riffle_provider::accounts::AccountRegistry). Owner: app wave.
- riffle-store should implement riffle_sync::SyncStore for a durable outbox and cursors (core-store worker).
- The SEC-13/RDR-21 parser reads riffle_provider::trust_boundary::trust_boundary(kind) (PRV-38 G1 half; owner of the parser).
- From mime-render: RDR-06, RDR-07 (GPUI reader view), reader UI wiring (OpenedBody paint, banner, dark toggle, MetadataPanel, thread layout, ReadTracker, BrowserExport cleanup). Owner: app wave.
- From mime-render: production DNS TxtSource + call riffle_mime::localauth::verify_at_sync at sync; RawSourceCache key derived from the SEC cache root key. Owner: core-store / sync.
- S1 Blitz is provisional; fidelity bar unmeasured (needs Patrick corpus); RDR-05 is M0.
- From triage-rules: TRI-02, 04, 14, 28, 31, 42, 44 need view, platform, gmail or keymap tests (logic tested in riffle-triage); view parts of TRI-03, 15, 26, AGT-25, TRI-29 Dock tile. Owner: app wave (TRI-14 label creation: gmail; TRI-42 banner: platform+app).
- Integration seam (owner: app integration worker): riffle_triage OpQueue drains into LabelSink -> implement over riffle_sync outbox, with sync reporting 4xx back for revert; build riffle_rules::MailItem at ingest from sync+mime (verified DKIM/DMARC from riffle_mime::localauth).
- core requests (core-store): serde derives on ids; extra state on UndoEntry.
- APP-16: the pen design-token frame uses $bg/$panel/$accent(orange) names, not 13's tokens. Owner: orchestrator (pencil), rename design variables to 13 vocabulary.

## Wave 3 (riffle-app areas, layout 10fc884)

| Worker (session) | Owns | Ids |
|---|---|---|
| build-inbox-integration (ce1f1fff) | src/inbox, src/views/inbox, src/integration | TRI view halves, triage-loop USR ids, integration seam, PRV-10 wiring |
| build-reader (593935fe) | src/reader, src/views/reader | RDR-06, RDR-07, RDR view parts, RDR-28 AccessKit |
| build-compose (f5912177) | src/compose, src/views/compose | CMP |
| build-settings (a28c6a33) | src/settings, src/views/settings | SET, PRV-26/27 UI, AGT-25 Preview |
| pending | src/search, src/attachments | SRC, ATT, remaining USR |
- From core-store: SEC-12 sandboxed renderer (reader), SEC-27 whole-app no-network capture (app/integration), SEC-14 local DKIM/DMARC at sync + SEC-28 Google revoke (backend-glue), PLT-16 evidence via riffle-sync (backend-glue). SEC-40 manual approved (14/30).
- riffle-store gives typed APIs; impl SyncStore for Store goes in riffle-sync, impl ScheduledQueue over Store in riffle-sendd (backend-glue). Wiring: ScrubbingWriter for tracing, renderer fetches only RemotePlan.fetch, TrustRule built from TrustBoundary.
| build-backend-glue (c35d6750) | sync, gmail, sendd, provider, store, mime, platform | SEC-14, SEC-28, PLT-16 + SyncStore/ScheduledQueue impls, TrustRule, keychain check, spell-check trait |
| build-search-attachments (afe79210) | src/search, src/attachments (+views) | SRC, ATT, google-half ATT-21 |
- Manual approved: ATT-04, ATT-06, ATT-09 (Quick Look, drag to Finder, Open With; window-server half only), bringing the total to 17/30.
- Shell (unowned since app-shell was discarded): search-attachments adds Area::rows hook (default None).
- backend-glue: attachment-metadata table in riffle-store (for search-attachments).
- reader done (593935fe): integration installs reader::configure BodySource (raw bytes, ProviderFacts, stored LocalAuthResult); reader marks read on open (inbox must not); mailto: passes URL to riffle.compose (compose fills recipient). Spec gap: no 09 command id for Open in browser.
- inbox-integration done (ce1f1fff): boot wired in main.rs. Shell items still unowned: TRI-03 filter persistence via SavedWindow, TRI-28 sidebar unread counts from Hub.triage.inbox.sidebar_counts(), Ctrl-Tab order (Banner after List). backend-glue: sync account builder, notification post API (TRI-42), production TxtSource.
- compose done (f5912177), kept alive for: PRV-01 (tests through riffle-sync test-support, drop riffle-gmail dev-dep), main.rs install_human/use_file_store/set_driver, Draft.id keying.
| build-shell-usr (8a641c25) | shell (app, views/main, state, menus, keymap, window) | TRI-03, TRI-14, TRI-28, SEC-12, SEC-27, remaining USR |
- settings done (a28c6a33, discarded): ⌘, and settings::init wired by orchestrator. Triage reads settings (done_plan, triage_settings, keyword_list, core_account), set_preset, account buttons -> shell-usr. SET-21 poll interval param -> backend-glue.
- Manual approved: USR-19, USR-26, USR-27, USR-28 (18/30 once written). Ctrl-Tab stays per spec 10.
- TRI-14 labelHide defect in riffle-gmail ensure_label -> backend-glue.
- KEY-13 palette p95 25 ms under load avg 39 -> shell-usr to speed up rank (bound unchanged).
- compose follow-up merged (f5912177, discarded): PRV-01 fixed via riffle_sync::test_support; main.rs calls compose::boot. Account register + 4 UI hooks (TextBuffer selection, reader selection, image paste, file dialog) -> shell-usr.
- backend-glue done (c35d6750, discarded): SEC-14, SEC-28, PLT-16, TRI-14 pass. App wiring (google_account, with_local_auth, SET-21, TRI-42 Notifier, take_rejections, MNU-20 trait) -> shell-usr.
- search-attachments now owns Provider trait additions (search_threads, thread_meta, message_parts, fetch_attachment, ranged_attachments) + riffle-gmail impl, for PRV-01-compliant SRC/ATT.
| build-final-integration (9217740a) | riffle-app (all), small changes anywhere | USR-20, USR-25 + PRV-29 flow; then unowned wiring |
- shell-usr, search-attachments done and discarded. D124-D126 recorded. PRV-38 second clause tested by orchestrator. USR-17 manual pending decision 0a505c81c8c5. RDR-29 undo question 04a4c600bfc9.
- final-integration done (9217740a, discarded): USR-20, USR-25/PRV-29 flow, account buttons, DoneLabel, CMP-19/21/22 UI, store/reader/attachments wiring, highlights, saved-search counts.
| build-live-search (988ea63e) | riffle-app search, integration, reader | live provider search fan-out (run_query had no provider call), saved-search count refresh, reader ProviderFacts per account |
- live-search known gaps (M1-acceptable): agent: search empty until M2 audit log; synced_since uses internal date; first from:me on a new account may precede alias fetch.
