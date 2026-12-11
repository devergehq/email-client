# REQ-PLT-21: manual evidence

## Why no test

This is a CI-gated budget on `riffle-bench-m1` (D86), measured from key-to-paint signposts. The runner does not exist yet, and frame timing needs a logged-in GUI session on stable hardware.

## Steps

1. On the named Mac (or Patrick's Apple Silicon Mac, noting the model), run `cargo bench -p riffle-app --bench budgets -- local_actions open_thread`.
2. The report shows `key_to_paint_p95 ≤ 16ms`, `open_text_thread_p95 ≤ 50ms` and `open_html_thread_p95 ≤ 150ms`.
3. Add the numbers to `bench/manual/M1.json`.

### Tests covering the testable part

The benchmark harness is the app wave's (riffle-app).
