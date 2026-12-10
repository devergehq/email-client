# REQ-PLT-19: manual evidence

## Why no test

This is a CI-gated budget on the self-hosted runner `riffle-bench-m1` (D86), measured from `os_signpost` intervals in `cargo bench -p riffle-app --bench budgets`. That runner does not exist yet, and cold-launch timing on a shared build machine would be noise.

## Steps

1. On the named Mac mini M1 (or Patrick's Apple Silicon Mac, noting the model), with the fixture mailbox cached, run `cargo bench -p riffle-app --bench budgets -- cold_start`.
2. The report shows `cold_start_window_visible_p50 ≤ 300ms`, `cold_start_interactive_p50 ≤ 500ms` and `cold_start_interactive_p95 ≤ 800ms` over 20 cold launches.
3. Commit the report to `bench/manual/M1.json` with the machine model, OS build and commit.

### Tests covering the testable part

The benchmark harness is the app wave's (riffle-app owns `benches/budgets.rs`).
