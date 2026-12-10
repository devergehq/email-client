# REQ-PLT-14: manual evidence

## Why no test

Sparkle is a framework embedded in the signed bundle. The Acceptance line needs a network capture of a real update check, a published test appcast, and an archive signed with the EdDSA release key. A session has no signed bundle, no release key and no network.

## Steps

1. `defaults read /Applications/Riffle.app/Contents/Info SUFeedURL` prints `https://github.com/devergehq/riffle/releases/latest/download/appcast.xml`.
2. Start Little Snitch or `sudo tcpdump -i any -n 'tcp port 443'`, then choose Riffle → Check for Updates… and let a download finish. The only hosts contacted are github.com, objects.githubusercontent.com and release-assets.githubusercontent.com.
3. Point a test build at a test appcast with a higher version: the update prompt appears.
4. Corrupt one byte of that archive's `sparkle:edSignature`: Sparkle rejects the update, and the old version keeps running.

### Tests covering the testable part

Logic tests run in `cargo test -p riffle-platform`:
- `plt_14_never_installs_with_unsaved_compose_or_pending_outbox`
- `plt_14_updater_contacts_only_allowed_https_hosts`
