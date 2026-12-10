# REQ-USR-26: manual evidence

## Why no test

The acceptance times a cold launch, from process start to the first drawn frame in which the unified list accepts Next thread, on an Apple-silicon Mac with three accounts and 50,000 cached messages, at p95 over 20 launches. Process start, dyld, Metal setup and the first real frame only exist in a release build on real hardware; the headless test runner has no frames to time.

## Steps

1. On an Apple-silicon Mac, with the release build installed and three accounts synced so the cache holds about 50,000 messages (Settings › Accounts shows the counts), quit Riffle.
2. Start a screen recording with QuickTime Player (File › New Screen Recording), recording the Dock and the Riffle window area.
3. Twenty times: click Riffle in the Dock; as soon as the window appears press J repeatedly until the list selection moves; quit with ⌘Q; wait two seconds.
4. Stop the recording. Step through it frame by frame (arrow keys) for the three launches that looked slowest: from the frame the Dock icon starts bouncing to the first frame the selection moves.
5. Pass when each of those three is 1.0 s or less (the slowest three bound the 95th percentile of twenty from above).

### Tests covering the testable part

`cargo test -p riffle-app usr_26_unified_list_accepts_next_thread_from_a_50k_cache_within_budget` builds the window model over a three-account, 50,000-message cache and checks that the unified list exists and accepts Next thread within 1.0 s, at p95 of 20 and on the cold first run. This file covers only process start and the first drawn frame.
