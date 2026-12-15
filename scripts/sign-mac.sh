#!/usr/bin/env bash
# Sign Fini.app with Developer ID, inside-out, with the hardened runtime (REQ-PLT-13, REQ-PLT-27).
#
#   scripts/sign-mac.sh <Fini.app> <TeamID> <profiles-dir> [keychain]
#
# <profiles-dir> holds fini.provisionprofile and sendhelper.provisionprofile
# (scripts/asc-provision.py). Each is embedded in its bundle, checked to grant the shared
# Keychain group, and the entitlements get the Team ID substituted (codesign does not expand
# $(TeamIdentifierPrefix) the way Xcode does). Order: send helper, CLI, then the app.
set -euo pipefail
APP="$1"; TEAM="$2"; PROFILES="$3"; KC="${4:-}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
C="$APP/Contents"
HELPER="$C/Library/LoginItems/FiniSendHelper.app"
GROUP="$TEAM.au.com.deverge.fini.shared"
WORK="$(mktemp -d)"; trap 'rm -rf "$WORK"' EXIT
KCARG=(); [[ -n "$KC" ]] && KCARG=(--keychain "$KC")
IDENTITY="Developer ID Application"

check_profile() { # <profile> <bundle id>
  security cms -D -i "$1" > "$WORK/p.plist"
  local appid; appid="$(/usr/libexec/PlistBuddy -c 'Print :Entitlements:com.apple.application-identifier' "$WORK/p.plist")"
  [[ "$appid" == "$TEAM.$2" ]] || { echo "::error::$1 is for $appid, not $TEAM.$2"; exit 1; }
  # Developer ID profiles grant "<TeamID>.*"; anything narrower must still cover the group.
  /usr/libexec/PlistBuddy -c 'Print :Entitlements:keychain-access-groups' "$WORK/p.plist" \
    | grep -E "^\s*($TEAM\.\*|$GROUP)\s*$" >/dev/null \
    || { echo "::error::$1 does not grant the Keychain group $GROUP"; exit 1; }
}
entitlements() { # <template> <out>
  sed -e "s/\$(TeamIdentifierPrefix)/$TEAM./g" -e "s/\$(TeamIdentifier)/$TEAM/g" "$1" > "$2"
  plutil -lint -s "$2"
}

# A release binary built without FINI_TEAM_ID refuses the Keychain at run time (15 D1).
for b in "$C/MacOS/Fini" "$HELPER/Contents/MacOS/fini-sendd"; do
  grep -a -q "$TEAM" "$b" || { echo "::error::$b was built without FINI_TEAM_ID=$TEAM"; exit 1; }
done
check_profile "$PROFILES/fini.provisionprofile" au.com.deverge.fini
check_profile "$PROFILES/sendhelper.provisionprofile" au.com.deverge.fini.sendhelper
cp "$PROFILES/fini.provisionprofile" "$C/embedded.provisionprofile"
cp "$PROFILES/sendhelper.provisionprofile" "$HELPER/Contents/embedded.provisionprofile"
entitlements "$ROOT/resources/Fini.entitlements" "$WORK/app.entitlements"
entitlements "$ROOT/crates/fini-sendd/packaging/FiniSendHelper.entitlements" "$WORK/helper.entitlements"

SIGN=(codesign --force --options runtime --timestamp "${KCARG[@]}" --sign "$IDENTITY")
"${SIGN[@]}" --entitlements "$WORK/helper.entitlements" "$HELPER"
"${SIGN[@]}" "$C/Helpers/fini"
"${SIGN[@]}" --entitlements "$WORK/app.entitlements" "$APP"

codesign --verify --deep --strict --verbose=2 "$APP"
for p in "$APP" "$C/Helpers/fini" "$HELPER"; do
  info="$(codesign -dvv "$p" 2>&1)"
  grep -q "^TeamIdentifier=$TEAM\$" <<<"$info" || { echo "::error::$p is not signed by team $TEAM"; exit 1; }
  grep -q "flags=.*runtime" <<<"$info" || { echo "::error::$p lacks the hardened runtime"; exit 1; }
done
for p in "$APP" "$HELPER"; do
  codesign -d --entitlements - --xml "$p" 2>/dev/null | grep -q "$GROUP" \
    || { echo "::error::$p is not entitled to $GROUP"; exit 1; }
done
echo "==> Signed $APP for team $TEAM"
