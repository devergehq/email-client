Reviewer-session: cd972fdf-df06-46f8-9597-eb9a4e059678
Reviewed: `docs/spec/16-roadmap.md` at `1e1cdab` (merged from `pasted-content-5c8a-always-5053aab3`), against GOAL-BRIEF.md, VISION.md and decisions.md (D39, D49, D60 and D110 to D117 binding). This is a re-review of the six findings from session 9c71863c. The embedded coverage script was extracted as the file describes and run in check mode, with `--google-half` and with `--propose`. It was also run on a scratch copy with one id removed from the tables and a bad override row added, to confirm the PROPOSED and override_bad paths.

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
- Status: open — **Two of the five regenerated moves are wrong.**
  - **REQ-APP-07 (accent sets, "Follow system accent") → M3 is a regex false positive.** Rule 5's `Graph` matches "Graphite" in its acceptance. The requirement has no provider content at all, and it is not in the google-half set. As placed, the accent settings are never tested before the M1 dogfood.
  - **REQ-KEY-02 (the default keymap equals 09's binding table) → M4 is wrong.** It went to M4 because its acceptance says "on macOS and on Windows". But the check is a fixture-comparison unit test, and REQ-PLT-02 (D106) runs the non-UI crates' tests on `windows-latest` from the first pull request. So the whole acceptance can pass in M1. As placed, the central keyboard requirement of a keyboard-first daily driver is not counted until M4.
  - **Missing:**
    - an override row `| REQ-APP-07 | M1 | … (D92) |`
    - an override row `| REQ-KEY-02 | M1 | … Windows half runs in the REQ-PLT-02 CI job (D106) |`
    - then a rerun of `--write`
  - Optionally, anchor rule 5's `Graph` (and the matching provider heuristic) so it no longer matches "Graphite". Otherwise the next accent edit moves APP-07 again.
- Status: open — **REQ-WIN-21's macOS case has no M1 evidence.**
  - Counting WIN-21 in M4 is correct by the rules: its acceptance includes "on Windows, `F6` does the same", which needs a running Windows UI.
  - But its macOS behaviour, `Ctrl-Tab` pane focus with the inactive selection colour, ships and is relied on in M1. Nothing requires it to be tested there.
  - D112 closed exactly this gap for Google cases counted in M2 or M3, but it does not cover M4.
  - **Missing:** extend the M1 half-evidence rule and the script to rule-4 ids whose requirement text does not begin "On Windows". Today that is WIN-21, and KEY-02 if it is not overridden. Record them as `macos-half` (or `google-half`) lines in `M1.md`, and widen REQ-MAP-15's `comm` to that set. A future "(on Windows, X does the same)" acceptance would otherwise also drop silently to M4.

## Verdict

Verdict: CHANGES
