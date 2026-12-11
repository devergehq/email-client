# REQ-SEC-40 — manual evidence

## Why no test
The Acceptance line runs on a notarised release build. It checks the helper app's real code-signing entitlements and its embedded Developer ID provisioning profile. It also needs a real Gmail send-later delivered while the main app is quit. All of this needs Patrick's Developer ID, notarisation and mailbox. The steps overlap REQ-PLT-27's, and one pass covers both.

## Steps
1. In the notarised build, run `codesign -d --entitlements - Riffle.app/Contents/Library/LoginItems/RiffleSendHelper.app` and `codesign -d --entitlements - Riffle.app`. Both list the same Team-ID `keychain-access-groups` group.
2. `Riffle.app/Contents/Library/LoginItems/RiffleSendHelper.app/Contents/embedded.provisionprofile` exists. `security cms -D -i` on it lists that group.
3. Schedule a Gmail message 2 minutes ahead, then quit Riffle. Confirm with `pgrep -x Riffle`, which prints nothing. Within 3 minutes of the due time:
   - the message is in Gmail Sent;
   - `log show --predicate 'process == "riffle-sendd"' --last 5m` shows no `errSecMissingEntitlement` (-34018).
4. Run `launchctl print gui/$(id -u)` while a scheduled send exists: it lists the helper's launch agent. Once the queue empties, it is gone.

### Tests covering the testable part
These run in `cargo test -p riffle-sendd` and `cargo test -p riffle-store`:
- `plt_27_helper_entitlements_declare_riffles_shared_access_group`
- `plt_25_launch_agent_runs_helper_every_60s`
- `plt_25_app_quit_due_message_reaches_gmail_sent_and_agent_unregisters`, against mock Gmail
- `plt_25_scheduled_queue_with_sendd_lock`
