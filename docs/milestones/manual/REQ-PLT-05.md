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

The row-label and role tests belong to the app wave (riffle-app owns the views). This file covers only the listening part.
