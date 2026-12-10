# REQ-PLT-13: manual evidence

## Why no test

Signing and notarisation need Patrick's Developer ID Application certificate, his Developer ID provisioning profiles, and a `notarytool` keychain profile. None of these exist in a build session.

## Steps

1. Build and sign the release bundle with the release script (`scripts/release.sh` once the packaging worker adds it), using the Developer ID identity.
2. `spctl -a -vv Riffle.app` reports `accepted` and `source=Notarized Developer ID`.
3. Run `codesign -dv --verbose=4` on each of `Riffle.app`, `Riffle.app/Contents/MacOS/riffle` and `Riffle.app/Contents/Library/LoginItems/RiffleSendHelper.app`. Each shows `flags=0x10000(runtime)` and the same `TeamIdentifier`.
4. `ls Riffle.app/Contents/embedded.provisionprofile` exists.

### Tests covering the testable part

`cargo test -p riffle-sendd plt_27_helper_entitlements_declare_riffles_shared_access_group` checks the helper's entitlements file that the signing step uses.
