# REQ-PLT-27: manual evidence

## Why no test

The Acceptance line needs the signed `RiffleSendHelper.app` with its own embedded Developer ID provisioning profile, the Keychain test binary entitled to Riffle's group and to a second test group, and a real Gmail account to receive a scheduled send. All of these need Patrick's Developer ID and mailbox.

## Steps

1. `codesign -d --entitlements - Riffle.app/Contents/Library/LoginItems/RiffleSendHelper.app` and the same command on `Riffle.app` print equal `keychain-access-groups` arrays.
2. `security cms -D -i Riffle.app/Contents/Library/LoginItems/RiffleSendHelper.app/Contents/embedded.provisionprofile` shows the same Team ID and access group.
3. Schedule a Gmail message 2 minutes ahead and quit Riffle (`pgrep -x Riffle` is empty). Within 3 minutes of the due time it is in Gmail Sent. `log show --predicate 'process == "riffle-sendd"' --last 5m` shows no -34018.
4. Run `riffle-keychain-probe` (from REQ-PLT-06, signed with a profile granting Riffle's group and a second test group) in three modes:
   - `--list` prints only `group=<TeamID>.com.devergehq.riffle.shared` items;
   - `--group <TeamID>.test.second` prints `errSecItemNotFound`;
   - `--list --login-keychain` prints `errSecItemNotFound`.

### Tests covering the testable part

Logic tests run in `cargo test -p riffle-sendd`:
- `plt_27_helper_entitlements_declare_riffles_shared_access_group`
- `plt_25_launch_agent_runs_helper_every_60s`
- `plt_25_app_quit_due_message_reaches_gmail_sent_and_agent_unregisters` (mock Gmail)
