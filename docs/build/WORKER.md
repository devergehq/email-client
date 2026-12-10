# Worker brief: building Riffle M1

Read `docs/BUILD-BRIEF.md` first. It holds the rules, and this file adds the mechanics.

## Setup, every shell command

Your environment pins an old Rust through `RUSTUP_TOOLCHAIN`. Start every shell command that runs cargo with:

```
unset RUSTUP_TOOLCHAIN RUSTUP_TOOLCHAIN_SOURCE
```

The repo's `rust-toolchain.toml` (1.100.1) then applies. GPUI 0.3 does not build on 1.93.

Get the orchestrator's latest work:

```
git fetch /Users/patrickdorival/.allele/workspaces/email-client/5053aab3 pasted-content-5c8a-always-5053aab3 && git merge --no-edit FETCH_HEAD
```

Do this at the start and again before your final commit.

## Your requirement ids

Extract the roadmap's coverage script:

```
S=$(mktemp); sed -n '/^```bash map-coverage$/,/^```$/p' docs/spec/16-roadmap.md | sed '1d;$d' > $S
```

Then:
- `bash $S --ids M1` gives the M1 ids;
- `bash $S --google-half` and `bash $S --macos-half` give the half-evidence ids.

Your prompt names your area prefixes. Read each id's full text and its Acceptance line in `docs/spec/*.md`, along with the decisions it cites in `docs/spec/decisions.md`.

## Ownership

- Edit **only the crates your prompt gives you**, plus `docs/milestones/M1.md`, `docs/milestones/manual/`, and `docs/spikes/` if your prompt names a spike.
- If you need a dependency on another crate, add it to **your** crate's `Cargo.toml`.
- If you need a type in a crate you don't own, define a local one and report the need. Don't edit the other crate.
- Third-party crates go in your crate's `[dependencies]`. Leave the root `Cargo.toml` alone, except to add a `[workspace.dependencies]` entry if two of your crates share one.

## Tests and evidence

- **Test names carry the id slug:** REQ-SEC-05 becomes `sec_05_…`. If one test covers several ids, its name carries every slug.
- **Each test exercises the Acceptance line.** A test that asserts a constant, or never calls the code under test, does not count.
- **No network in tests:**
  - Gmail: recorded JSON fixtures served from a local mock HTTP server (bind 127.0.0.1:0).
  - UI: `gpui::TestAppContext`.
  - Never use real credentials, never call real Google endpoints, never send mail.
- **No `#[ignore]`, `todo!()` or `unimplemented!()`.**
- **Evidence lines:** append one per id to `docs/milestones/M1.md`, using exactly this form:

  ```
  - REQ-SEC-05 | pass | cargo test -p riffle-store sec_05_blob_cache_encrypted
  ```

  `google-half` and `macos-half` lines use the same form.
- **Manual evidence:** only for an id no test can run, such as Developer ID signing, VoiceOver listening, or performance on Patrick's real mailbox. Write `- REQ-… | manual | docs/milestones/manual/REQ-….md`, and give the file `## Why no test` and `## Steps` sections. The whole project may use only 30 of these, so ask the orchestrator before you write one.
- **Spec problems:** report a requirement that is contradictory or impossible to the orchestrator. Do not change the requirement.

## Done means

- `cargo build --workspace` and `cargo test --workspace` pass with your changes merged on top of the orchestrator's branch.
- `bash scripts/m1-check.sh` runs. It fails until every area is done, which is expected, but your ids must not appear in `bad_evidence`.
- You commit, then send the orchestrator ONE message with:
  - your branch and workspace;
  - the ids you covered, and any you did not, each with its reason;
  - your `M1-CHECK` line.

Never edit `scripts/m1-check.sh` or `scripts/spec-check.sh`. Never push.
