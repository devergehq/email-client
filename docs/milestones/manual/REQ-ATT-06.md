# REQ-ATT-06: manual evidence

## Why no test

Dragging to Finder needs a real drag session: the AppKit dragging pasteboard with an `NSFilePromiseProvider`, the window server, and Finder as the drop target. None of these exist under GPUI's headless test context. What Riffle controls is tested: which file URL (if any) is offered at drag start, the download from the provider at drop time, writing the plaintext into the drop folder (collision rule, quarantine), and that no cache path is ever offered. Finder accepting the promise needs a person and a display.

## Steps

1. Open Riffle with a test account and open a message with two attachments: `big.pdf` (about 5 MB, not yet downloaded: its chip shows no cached tick) and `small.pdf` (already cached).
2. Note the SHA-256 of each file as the provider holds it (`shasum -a 256` on copies downloaded from Gmail web).
3. Select both chips and drag them onto an empty Finder window.
4. Both files appear in the Finder window. `big.pdf` appears once its download finishes.
5. In Terminal, run `shasum -a 256` on both dropped files. The hashes match step 2.
6. Start a second drag and hold it over a pasteboard viewer that shows the drag pasteboard (for example Pasteboard Viewer). No `public.file-url` item starts with `~/Library/Caches/Riffle/blobs`.
7. Run `xattr -p com.apple.quarantine` on both dropped files. The value's agent field is `Riffle`.

### Tests covering the testable part

`cargo test -p riffle-app att_06_drag_out_writes_plaintext_at_drop_and_never_offers_cache_path` asserts the following. An uncached attachment offers only a promise, with no file URL. A cached one offers a file URL in the per-session decrypt directory and never under the cache. At drop time, the uncached file is downloaded once from the mock Gmail server (request log) and both files are written to the drop folder with SHA-256 matching the provider's bytes. `cargo test -p riffle-app att_10_every_written_file_carries_quarantine_naming_riffle` covers quarantine on dropped files.
