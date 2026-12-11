# REQ-PLT-06: manual evidence

## Why no test

The Acceptance line needs a binary signed with Riffle's Developer ID and an embedded provisioning profile that grants Riffle's `keychain-access-groups`. Without that profile the data-protection Keychain refuses every call with `errSecMissingEntitlement` (-34018). A test session has neither the Developer ID nor the profile, and the account must be a real Gmail sign-in.

## Steps

1. Install the signed release build and add a Gmail account.
2. Build `cargo build --release -p riffle-platform --bin riffle-keychain-probe` and sign it with the Developer ID and a provisioning profile that grants Riffle's group. Then run `riffle-keychain-probe --group <TeamID>.com.devergehq.riffle.shared --account google-refresh/<account id>/-`. It prints `status 0 (errSecSuccess)` and the item. Take the account id from `riffle doctor`.
3. `grep -a -r "1//" ~/Library/Application\ Support/Riffle ~/Library/Logs/Riffle ~/Library/Preferences/com.devergehq.riffle.plist` finds nothing.
4. `grep -rn "write_credentials" crates` in the repo finds nothing.

### Tests covering the testable part

Logic tests run in `cargo test`:
- `cargo test -p riffle-platform plt_06_unentitled_binary_is_refused_by_data_protection_keychain` makes the real Security.framework call: the unsigned binary is refused with -34018, and the store reports `MissingEntitlement` rather than falling back.
- `plt_06_release_spec_uses_data_protection_keychain_with_team_group`, `plt_06_dev_spec_never_uses_the_shared_group`, `plt_06_release_build_never_falls_back_to_login_keychain` and `plt_06_every_d1_secret_kind_maps_to_a_distinct_parseable_item` cover the item attributes.
- `plt_06_windows_4kb_secret_round_trips_over_two_numbered_entries` and `plt_06_windows_shrinking_secret_removes_stale_chunks` cover the Windows split store.
