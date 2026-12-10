# REQ-PLT-07: manual evidence

## Why no test

`UNUserNotificationCenter` works only from an app bundle, and GPUI posts nothing without a bundle identifier. Whether the system prompt appears, and when, is visible only in the installed, signed app on a real login session, and Gmail actions from a notification need a real account.

## Steps

1. On a Mac where Riffle has never run (or after `tccutil reset All com.devergehq.riffle`), install the release build.
2. Sign in to the first Gmail account. No notification prompt appears during sign-in. It appears once when onboarding finishes. Allow it.
3. Send a Critical fixture message (e.g. from the test sender in the fixture kit) to the account. A banner with sound appears. Then send an Important one: a banner with no sound.
4. Choose Done on the Critical banner: the message leaves INBOX in Gmail, and no window opens.
5. Add a second account: no second prompt.
6. In System Settings → Notifications → Riffle, turn notifications off. Riffle's Settings → Notifications reads "Denied — open System Settings".
7. Run `cargo run -p riffle-app` from the repo: Settings shows "Notifications need the installed Riffle app".

### Tests covering the testable part

Logic tests run in `cargo test -p riffle-platform`:
- `plt_07_prompt_only_when_onboarding_finishes_with_first_account`
- `plt_07_denied_status_reads_open_system_settings`
- `plt_07_dev_binary_shows_installed_app_message` (the real macOS path, from an unbundled binary)
