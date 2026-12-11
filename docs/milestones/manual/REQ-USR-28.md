# REQ-USR-28: manual evidence

## Why no test

The acceptance times the palette's first drawn frame with a focused input (50 ms), first local search results (200 ms) and first server results at a 100 ms round trip (1.5 s), on the 50,000-message mailbox at p95. Drawn frames need the real renderer, and the server leg needs the real Gmail API behind a real network; tests run with no network.

## Steps

1. With the release build and the ~50,000-message cache, open Riffle on the unified inbox. Turn on Network Link Conditioner with a 100 ms delay profile (Xcode › Additional Tools), or use a connection you have measured at about 100 ms round trip.
2. Start a QuickTime screen recording of the window.
3. Palette, ten times: press ⌘K, type "a", press Escape.
4. Search, five times: press /, type a sender's name you have mail from (for example a colleague's first name), press Return, wait until results stop changing, press Escape twice.
5. Stop the recording. Step through it frame by frame:
   - Palette: from the frame before it appears to the first frame showing "a" in its field. Pass at 50 ms or less (3 frames) for the slowest two.
   - Search: from the Return to the first result row, 200 ms or less (12 frames) for the slowest; and to the first row marked as a server result, 1.5 s or less.
6. Turn Network Link Conditioner off.

### Tests covering the testable part

`cargo test -p riffle-app usr_28_palette_within_50ms_and_local_search_within_200ms_on_50k_cache` opens the palette and types into it within 50 ms, and finds a sender's threads in local search within 200 ms, at p95 of 20 and on the cold first run, over a three-account, 50,000-message mailbox. This file covers the drawn frames and the server leg.
