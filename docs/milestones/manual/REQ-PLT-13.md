# REQ-PLT-13: manual evidence

## Why no test

Signing and notarisation need Patrick's Developer ID Application certificate, his Developer ID provisioning profiles, and a `notarytool` keychain profile. None of these exist in a build session.

## Steps

1. Download a release built by `.github/workflows/release.yml` (docs/RELEASING.md), unzip it, and check `shasum -a 256 -c` against its `.sha256`.
2. `spctl -a -vv Fini.app` reports `accepted` and `source=Notarized Developer ID`.
3. Run `codesign -dv --verbose=4` on each of `Fini.app`, `Fini.app/Contents/Helpers/fini` and `Fini.app/Contents/Library/LoginItems/FiniSendHelper.app`. Each shows `flags=0x10000(runtime)` and the same `TeamIdentifier`.
4. `ls Fini.app/Contents/embedded.provisionprofile` exists.

### Tests covering the testable part

`cargo test -p fini-sendd plt_27_helper_entitlements_declare_finis_shared_access_group` checks the helper's entitlements file that the signing step uses.
