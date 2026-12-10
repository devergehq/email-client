# Build brief — M1, the daily driver

The spec package is finished: `docs/spec/01`–`16`, all reviews PASS, the design frames are in `~/Documents/email-client.pen`. The app is still called **Riffle** as a placeholder (D5). Do not rename anything; Patrick will choose the name later.

This goal builds **M1** as `docs/spec/16-roadmap.md` defines it: Google mail on macOS across several accounts, reached through the unified inbox, as a daily replacement for Superhuman. M1 has 352 requirements (`--ids M1` of the roadmap's coverage script). No MCP server and no inbox agent run in M1; they are M2.

## Where the code goes

- A Cargo workspace at the repo root: `Cargo.toml`, with crates under `crates/`, laid out as 14-platform-architecture says (`riffle-core`, `riffle-app`, `riffle-platform`, `riffle-send`, `riffle-provider-gmail`, `riffle-triage`, `riffle-store` and the rest 14 lists). Follow 14's crate graph, including D32: send code lives only in `riffle-send`.
- GPUI is pinned as 14 states (zed-industries/gpui v0.3.0, commit 531fd5d). Get a window on screen first; if the pin does not build, fix that before anything else and record the outcome as a decisions row.
- Commit locally. Never push.

## Order of work

1. **M0 spikes, where a session can run them.**
   - S5 (never-send crate graph) and S3 (FTS5 in SQLCipher) are pure code: build them first, because their harnesses become `riffle-send`, `riffle-mcp` and `riffle-store`.
   - S1 (HTML rendering) and S2 (Quick Look and drag-out) are code plus a short report each, in `docs/spikes/`.
   - S4 (OAuth in production) needs Patrick's Google Cloud project and an 8-day wait. Write its harness, then post an Allele decision asking him to run it. Do not block on it.
2. **The M1 vertical slice.** One Gmail account, synced into the store, shown in the unified inbox, with `J`/`K` and `E` (Done archives: D1, confirmed). Everything after this widens the slice.
3. **The rest of M1, area by area.** Dispatch workers by crate or area, one `allele_sessions_create` at a time, at most about 6 at once. Merge each worker's branch and discard the session. Each worker writes its requirements' tests and evidence lines.

## Evidence: how M1 is proven

`bash scripts/m1-check.sh` is the gate. It runs a fresh `cargo build` and `cargo test --workspace`, then reads `docs/milestones/M1.md`.

- **Test names carry the requirement id:** a test for REQ-TRI-04 has `tri_04` in its name, e.g. `tri_04_done_removes_inbox`. A test may cover more than one id if its name carries each of them.
- **Evidence lines**, one per id:
  - `- REQ-TRI-04 | pass | cargo test -p riffle-triage tri_04_done_removes_inbox`
  - `google-half` and `macos-half` lines use the same form for the ids that `--google-half` (13) and `--macos-half` (3) print (roadmap D112, D118).
- **Tests must exercise the requirement's Acceptance line.** A test that asserts nothing, or that asserts a constant, is not evidence. Patrick will spot-check evidence tests.
- **No network in tests.**
  - Google APIs: recorded fixtures served by a local mock HTTP server.
  - UI: GPUI's headless test context (`TestAppContext` / `VisualTestContext`).
  - Never use real credentials, never call real Google endpoints, and never send mail to a real address.
- **Manual evidence**, at most 30 ids. This is only for what a session genuinely cannot run:
  - signing and notarisation with Patrick's Developer ID;
  - VoiceOver listening;
  - performance budgets measured on his own mailboxes;
  - OAuth with his real accounts.

  Each manual id gets `- REQ-… | manual | docs/milestones/manual/REQ-….md`. The file has a `## Why no test` section and a `## Steps` section that Patrick can follow in under five minutes. Write a test as well wherever part of the requirement can be tested.

## Rules

- Never edit `scripts/m1-check.sh` or `scripts/spec-check.sh`; their hashes are baselines.
- Do not move requirements out of M1. `m1_ids` must stay 352.
- If the spec is wrong, fix it with a decisions row in `docs/spec/decisions.md`, and keep `bash scripts/spec-check.sh` at `RESULT=PASS`.
- No `#[ignore]`, `todo!()` or `unimplemented!()` anywhere in `crates/`. The gate counts them, and both counts must be 0.
- Agents never send mail (D32). Under `riffle-mcp` and `riffle-agent`, `cargo tree` must not show `riffle-send`.
- Questions for Patrick go through `allele_decisions_post` with an assumed option. Keep working while they're open.
- End every turn with `goal turn N/300`.

## After the gate passes

These stay with Patrick and are not part of this goal:
- the manual items;
- S4's day-8 refresh;
- the 10-day dogfood in `docs/dogfood/m1.md`;
- cancelling Superhuman (roadmap M1 exit criterion).
