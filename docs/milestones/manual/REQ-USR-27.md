# REQ-USR-27: manual evidence

## Why no test

The acceptance times Open thread to the first message body being rendered, on the 50,000-message mailbox, at p95 over 100 cached threads. Text shaping and the frame actually reaching the screen happen in GPUI's Metal renderer on real hardware; the headless runner prepares the body but draws no frame.

## Steps

1. With the release build and the same ~50,000-message cache as REQ-USR-26, open Riffle on the unified inbox, reading pane visible.
2. Start a QuickTime screen recording of the window.
3. Press J then Return, twenty times in a row at about one press a second, moving down the list (the threads are cached, so no network is involved).
4. Stop the recording. Step frame by frame through the three openings that looked slowest: from the frame the selection moves to the first frame showing the message body text.
5. Pass when each of those three is 100 ms or less (6 frames at 60 fps).

### Tests covering the testable part

`cargo test -p riffle-app usr_27_open_thread_shows_first_body_within_100ms_on_50k_cache` opens 100 pseudo-random threads of a 50,000-message cache in the reader and checks the first message body is ready within 100 ms at p95. This file covers only the drawn frame.
