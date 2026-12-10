# REQ-RDR-09 — first paint ≤ 150 ms p95 on an Apple M1

## Why no test
The acceptance names the S1 spike corpus (Patrick's 20 real messages) and an Apple M1 machine. Neither is available to a build session. **Current indication: likely FAIL.** In a release build on an M2 Ultra, a 246 KB, 2,000-row table takes 277 ms to lay out (docs/spikes/html-rendering.md), so the 1 MB case will probably miss the budget. Follow-ups are listed in the spike doc.

## Steps
1. Put the 20 corpus messages as `.eml` files in `~/riffle-corpus/` (see 04 "Week-one spike plan").
2. On an Apple M1, run `cargo bench -p riffle-render` (or the spike harness named in the spike doc) with `RIFFLE_CORPUS=~/riffle-corpus`.
3. Pass if the reported p95 time to first paint is ≤ 150 ms. Record the number in docs/milestones/M1.md beside this line.
