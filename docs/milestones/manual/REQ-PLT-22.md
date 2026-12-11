# REQ-PLT-22: manual evidence

## Why no test

This is a CI-gated budget on `riffle-bench-m1` (D86). It needs a 30-minute idle run of the full app, measured with `footprint` and `ps`, on stable hardware. A build session cannot run it.

## Steps

1. Launch Riffle with the fixture provider and polling active, open the main window, and leave it idle for 30 minutes. Note `ps -o cputime= -p $(pgrep -x Riffle)` at the start and at the end.
2. `footprint $(pgrep -x Riffle)` reports ≤ 300 MB.
3. Close every window, wait 1 minute, and run `footprint` again: ≤ 150 MB.
4. The CPU-time difference divided by the 1,800 s wall time is ≤ 1%.
5. Add the numbers to `bench/manual/M1.json`.

### Tests covering the testable part

None in this crate set. The idle-sync path is the gmail-sync worker's.
