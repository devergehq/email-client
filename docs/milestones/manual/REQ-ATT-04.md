# REQ-ATT-04: manual evidence

## Why no test

The system Quick Look panel (QLPreviewPanel) is a window-server panel. It cannot be opened, stepped or closed under GPUI's headless test context, and it cannot be observed there either. What Riffle controls can be tested, and is: the decrypted copies, the stepping order, deleting the copies on close, and focus returning to the chip. Showing the panel, and its own next and close controls, needs a real display.

## Steps

1. Open Riffle with a test account and open a message with three PDF attachments: `a.pdf`, `b.pdf`, `c.pdf`.
2. Press Tab. The first chip (`a.pdf`) shows the focus ring.
3. Press Space (Quick Look attachment). The Quick Look panel opens and previews `a.pdf`.
4. In Terminal, run `ls -la ~/Library/Caches/Riffle/decrypt/*/`. The session directory has mode `drwx------` and holds `a.pdf`, `b.pdf` and `c.pdf`.
5. Click the panel's next arrow (or press the right arrow). The panel previews `b.pdf`.
6. Close the panel with its close button. The `b.pdf` chip has the keyboard focus ring.
7. Run the `ls` from step 4 again. The directory holds none of the three files.

### Tests covering the testable part

`cargo test -p riffle-app att_04_quick_look_steps_and_close_returns_focus_and_deletes_copies` drives Tab and Space through the keymap. It asserts the three decrypted copies are in the per-session decrypt directory with the right bytes, that the panel is asked to start at the first item, and that after one step and a close the second chip is focused and every copy is deleted. `cargo test -p riffle-app att_33_no_plaintext_in_cache_and_handoffs_use_0700_dir` checks that the Quick Look copy's directory is `0700`.
