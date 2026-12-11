# REQ-PLT-05: manual evidence

## Why no test

Every control and message-list row must expose an AccessKit role and label, and focus must move the VoiceOver cursor. The labels can be asserted in GPUI's headless test context (app wave), but whether VoiceOver actually *announces* them, and follows focus, needs a person listening with VoiceOver on a real display.

## Steps

1. Install the release build and open Riffle with at least one account.
2. Turn VoiceOver on (Cmd-F5).
3. Focus the message list and press J five times. Each row is announced as "<sender>, <subject>, <account>, <class>, unread" (the last word only when unread), and the VoiceOver cursor moves with the selection.
4. Open Accessibility Inspector (Xcode → Open Developer Tool), choose Riffle, and run Audit on the main window. No control is reported with a missing role or an empty label.
5. Turn VoiceOver off (Cmd-F5).

### Tests covering the testable part

`cargo test -p riffle-app plt_05_controls_and_rows_expose_roles_and_labels` renders the main window headlessly and asserts every interactive AccessKit node has a role and a non-empty label, including the row label above. `cargo test -p riffle-app plt_05_row_label` checks the row label format. This file covers only the listening part.
