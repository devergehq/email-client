# REQ-PLT-20: manual evidence

## Why no test

This is a manual per-milestone budget by design (D86): it needs a 14-inch MacBook Pro with a 120 Hz ProMotion panel and GPUI frame signposts on a real display.

## Steps

1. On the 14-inch MacBook Pro, on power, open Riffle with the 10,000-row fixture inbox.
2. Run the 10-second automated fling (`cargo bench -p riffle-app --bench budgets -- scroll_fling`) once at 120 Hz. Then set the display to 60 Hz in System Settings → Displays and run it again.
3. `bench/manual/M1.json` shows at most 1% of frames over 8.3 ms at 120 Hz and zero frames over 16.7 ms at 60 Hz, with the machine model, OS build and Riffle commit. Commit it.

### Tests covering the testable part

The benchmark harness is the app wave's (riffle-app).
