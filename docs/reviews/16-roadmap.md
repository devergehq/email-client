Reviewer-session: 5e4cdafd-c2a4-481c-9241-31ddbcd2f491
Third re-review (session 5e4cdafd): `docs/spec/16-roadmap.md` at `5a28f82`, against decisions.md (D49, D92, D106, D110 to D118 binding), closing the REQ-KEY-02 half of the one finding still open from session a1a6af7d. The coverage script was extracted with the file's own `sed` pipeline and run in plain, `--macos-half`, `--google-half`, `--propose` and `--ids M4` modes. Plain mode prints `MAP-COVERAGE spec_reqs=492 assigned=492 unassigned=0 duplicated=0 unknown=0 rule_mismatch=0 windows_outside_m4=0 provider_outside_m3=0 override_bad=0 google_half=13 macos_half=3 RESULT=PASS` and exits 0. `--macos-half` prints REQ-KEY-02, REQ-MNU-15 and REQ-WIN-21. `--google-half` prints the same 13 ids as before. `--propose` gives `REQ-KEY-02 M4 4-windows`, and `--ids M4` lists it with ATT-11, KEY-17, MNU-14, MNU-15, SEC-03 and WIN-21.

Second re-review (session a1a6af7d): `docs/spec/16-roadmap.md` at `72ea95c`, against decisions.md (D49, D92, D106, D110 to D118 binding), closing the two findings still open from session cd972fdf. The coverage script was extracted as the file describes and run in plain, `--google-half`, `--macos-half` and `--propose` modes. Plain mode prints `MAP-COVERAGE spec_reqs=492 assigned=492 unassigned=0 duplicated=0 unknown=0 rule_mismatch=0 windows_outside_m4=0 provider_outside_m3=0 override_bad=0 google_half=13 macos_half=2 RESULT=PASS` and exits 0. `--google-half` prints the same 13 ids as before. `--macos-half` prints REQ-MNU-15 and REQ-WIN-21. `--propose` prints 492 lines: REQ-APP-07 and REQ-KEY-02 are `M1 1-override`. Six ids are `4-windows`: ATT-11, KEY-17, MNU-14 and SEC-03 begin "On Windows", and MNU-15 and WIN-21 do not.

Earlier review (session cd972fdf) — Reviewed: `docs/spec/16-roadmap.md` at `1e1cdab` (merged from `pasted-content-5c8a-always-5053aab3`), against GOAL-BRIEF.md, VISION.md and decisions.md (D39, D49, D60 and D110 to D117 binding). This is a re-review of the six findings from session 9c71863c. The embedded coverage script was extracted as the file describes and run in check mode, with `--google-half` and with `--propose`. It was also run on a scratch copy with one id removed from the tables and a bad override row added, to confirm the PROPOSED and override_bad paths.

Check mode output: `MAP-COVERAGE spec_reqs=491 assigned=491 unassigned=0 duplicated=0 unknown=0 rule_mismatch=0 windows_outside_m4=0 provider_outside_m3=0 override_bad=0 google_half=13 RESULT=PASS`.

`--google-half` prints 13 ids: ATT-21, PRV-07, PRV-08, PRV-09, PRV-17, PRV-19, PRV-20, PRV-34, RDR-21, SEC-01, SEC-02, SEC-13 and SET-07.

On the scratch copy, check mode printed `PROPOSED REQ-APP-07 M1 rule=1-override` and `OVERRIDE-WITHOUT-DECISION: REQ-APP-07` (the row cited a D999 that does not exist), with RESULT=FAIL.

## What holds up

- **The script checks what REQ-MAP-08, 14 and 15 claim.**
  - `--ids M` reads the generated table. The REQ-MAP-08 `comm -3` checks set equality against the `pass` lines that have non-empty evidence (the `[^ ]` guard), so an id with the wrong evidence kind, or an id only mentioned in passing, does not count.
  - `rule_mismatch` joins every table entry against the ordered rules.
  - `override_bad` requires the first `D<n>` in an override reason to be a row in decisions.md.
  - The google-half set is computed from the same rule output (`proposals`) as the tables.
- **The ordered rules are not circular.** Their inputs are requirement text, the hand-written override table, the S1–S5 "Proves" cells and the hand-written Later table. The script reads the Later table only from `## Later` to the next `## ` heading, which stops before the generated tables. No rule reads a generated table or an exit test.
- **Moves judged right:**
  - **REQ-RDR-21 → M3.** Its acceptance has real Microsoft fixture cases (M1, M2). Its Google cases are in the google-half set, so they are evidenced before the M1 dogfood. This is the same treatment REQ-SEC-13 gets.
  - **REQ-SET-07 → M3.** Its acceptance adds an alias on an IMAP account. The Gmail Send-as and colour cases are in the google-half set.
- **Other placements spot-checked.** Rule 6 and the non-AGT rule-7 placements were checked token by token, for example REQ-SRC-04 on `agent:bob` and REQ-WIN-14 on an MCP client label. All are genuine dependencies on the index or on an agent.

## Findings

- Status: closed — **M1 cannot honestly end with cancelling Superhuman.** Resolved:
  - M1 is multi-account Google under D49, which supersedes D100.
  - REQ-TRI-01 to 03, REQ-USR-02, REQ-CMP-13, REQ-KEY-23 and REQ-TRI-47 are all in the M1 table.
  - MCP and agents are M2, apart from the model-free rules engine (D113, needed by REQ-USR-09).
  - The REQ-MAP-11 acceptance names the Google accounts and the R10 pivot note.
  - Client consent is handled by R10 and D115.
- Status: closed — **S3 de-risks an index design that D60 has already rejected.** Resolved:
  - S3 now spikes FTS5 (`unicode61` and `trigram`) inside SQLCipher at 500,000 messages, with the wipe plus `VACUUM` cost and an HMAC corruption case.
  - R3's kill limits match D117, and its pivots run in order: incremental vacuum, per-account FTS database, 24-month window.
  - D110 supersedes D103, and the M2 scope says FTS5.
  - S5 and R5 use `HumanCaller` (D32).
  - "tantivy" now appears only in D110's rejected-options cell.
- Status: closed — **M1's exit never tests the Google half of requirements counted later.** Resolved:
  - D112, the "Google-half evidence" section, REQ-MAP-15 and the `--google-half` mode are in place.
  - The set contains every id the finding named: PRV-20, SEC-01, SEC-02, SEC-13 and ATT-21.
  - The M1 exit requires those lines before the dogfood starts.
- Status: closed — **REQ-MAP-08's Acceptance compares counts, not ids.** Resolved:
  - The evidence-line format is defined (D114): `- <id> | pass|google-half | <evidence>`.
  - The acceptance is now a `comm -3` set equality between `--ids M` and the `pass` lines with non-empty evidence.
- Status: closed — **The assignment rules cannot place a new id without judgement.** Resolved:
  - D111 replaces the circular rule with an ordered list of eight rules plus override rows that each need a D row.
  - The agent and MCP case is rule 7, with REQ-AGT-23 to 25 placed by override (D113). The local index and library case is rule 6 (D110).
  - Check mode prints a `PROPOSED <id> <milestone> rule=<n>` line for each unassigned id, and `--write` prints `PLACED`. Both were verified on a scratch copy.
  - Remaining misplacements by the rules are a separate defect, below.
- Status: closed — **Two exit criteria depend on things the plan does not control or define.** Resolved:
  - Client consent is R10, with a kill criterion and pivots for both M1 and M2 (D115), and REQ-MAP-16 checks the row.
  - "No data loss" is defined as the `riffle-diag reconcile` record. REQ-MAP-17 checks it with `jq` for zero message-count, label-set, draft-count and lost-outbox mismatches over five or more dates (D116).
- Status: closed — **Two of the five regenerated moves are wrong.** Resolved (5e4cdafd), by fix (a):
  - The override table no longer has a REQ-KEY-02 row. `--propose` gives `REQ-KEY-02 M4 4-windows`, and the generated M4 table's KEY row is `REQ-KEY-02, REQ-KEY-17`.
  - `--macos-half` prints REQ-KEY-02, so its macOS case must have a `macos-half` line in `M1.md` before the dogfood (D118, REQ-MAP-15). The keymap is therefore tested in M1 and counted in M4.
  - REQ-MAP-04's exception list now reads "REQ-USR-17 and REQ-PLT-01 today". KEY-02 is gone from it.
  - The "macOS-half evidence" prose says KEY-02's fixture test "lives in `riffle-app` and so does not run in the REQ-PLT-02 Windows job". This matches PLT-02's `--exclude riffle-app` and the 14 crate layout.
  - REQ-APP-07 is still `M1 1-override` (D92).
  - Plain mode prints `RESULT=PASS` with `override_bad=0`.

  Re-review (a1a6af7d):
  - **Resolved, REQ-APP-07.**
    - An override row `REQ-APP-07 | M1` cites D92, and D92 exists. `--propose` gives `M1 1-override`.
    - Rule 5 and the provider heuristic both use `(^|[^A-Za-z])Graph([^A-Za-z]|$)`. Tested with awk, it matches "Microsoft Graph", "Graph." and "(Graph)", and does not match "Graphite", "GraphQL" or "graph".
  - **Still missing, REQ-KEY-02.** Its override reason is false as the spec stands.
    - The row says the Windows half "runs in the REQ-PLT-02 CI job".
    - But REQ-PLT-02's acceptance runs `cargo test --workspace --exclude riffle-app`. The crate layout in 14-platform-architecture.md puts the keymap in `riffle-app` ("GPUI views, keymap, menus").
    - So the test that "loads the `riffle` preset" never runs on Windows. Counted fully in M1 by override, KEY-02's "zero differences … on Windows" case is tested in no milestone.
  - **Fix: either of these.**
    - (a) Drop the KEY-02 override. Rule 4 then places it in M4, and because its text does not begin "On Windows" it joins `--macos-half` automatically (D118). Also remove KEY-02 from REQ-MAP-04's exception list.
    - (b) Move the binding table and preset loading into a non-UI crate (for example `riffle-core` or a new `riffle-keymap`), with a decisions row and the 14 layout updated, so the PLT-02 job really runs the test.
  - **REQ-APP-07 (accent sets, "Follow system accent") → M3 is a regex false positive.** Rule 5's `Graph` matches "Graphite" in its acceptance. The requirement has no provider content at all, and it is not in the google-half set. As placed, the accent settings are never tested before the M1 dogfood.
  - **REQ-KEY-02 (the default keymap equals 09's binding table) → M4 is wrong.** It went to M4 because its acceptance says "on macOS and on Windows". But the check is a fixture-comparison unit test, and REQ-PLT-02 (D106) runs the non-UI crates' tests on `windows-latest` from the first pull request. So the whole acceptance can pass in M1. As placed, the central keyboard requirement of a keyboard-first daily driver is not counted until M4.
  - **Missing:**
    - an override row `| REQ-APP-07 | M1 | … (D92) |`
    - an override row `| REQ-KEY-02 | M1 | … Windows half runs in the REQ-PLT-02 CI job (D106) |`
    - then a rerun of `--write`
  - Optionally, anchor rule 5's `Graph` (and the matching provider heuristic) so it no longer matches "Graphite". Otherwise the next accent edit moves APP-07 again.
- Status: closed — **REQ-WIN-21's macOS case has no M1 evidence.** Resolved (a1a6af7d):
  - D118 and the "macOS-half evidence" section add the `macos-half` kind (only in `M1.md`).
  - The script's `macos_half` selects ids whose deciding rule is `4-windows` and whose requirement text does not match `\*\* On Windows`. `--macos-half` prints exactly REQ-MNU-15 and REQ-WIN-21. The other four rule-4 ids (ATT-11, KEY-17, MNU-14, SEC-03) all begin "On Windows" and are correctly left out.
  - REQ-MAP-15's acceptance adds a second `comm -3` between `--macos-half` and the `macos-half` lines with non-empty evidence. The M1 exit criterion requires those lines before the dogfood starts.
  - A future "(on Windows, X does the same)" acceptance joins the set without any edit.

  The original finding follows.
  - Counting WIN-21 in M4 is correct by the rules: its acceptance includes "on Windows, `F6` does the same", which needs a running Windows UI.
  - But its macOS behaviour, `Ctrl-Tab` pane focus with the inactive selection colour, ships and is relied on in M1. Nothing requires it to be tested there.
  - D112 closed exactly this gap for Google cases counted in M2 or M3, but it does not cover M4.
  - **Missing:** extend the M1 half-evidence rule and the script to rule-4 ids whose requirement text does not begin "On Windows". Today that is WIN-21, and KEY-02 if it is not overridden. Record them as `macos-half` (or `google-half`) lines in `M1.md`, and widen REQ-MAP-15's `comm` to that set. A future "(on Windows, X does the same)" acceptance would otherwise also drop silently to M4.

Final scan (a1a6af7d): beyond REQ-KEY-02 above, I found no other real defect. D118 exists in decisions.md, every override cites an existing D row (`override_bad=0`), and the google-half set is unchanged at 13 ids.

Final scan (5e4cdafd): I found no real defect. There is one cosmetic note, not raised as a finding. D118's text in decisions.md gives "(REQ-WIN-21, REQ-MNU-15 today)" as examples, but the set it binds is whatever `--macos-half` prints, and that now includes KEY-02. The roadmap prose names all three.

## Verdict

Verdict: PASS
