#!/usr/bin/env bash
# Build Fini and assemble Fini.app (REQ-PLT-13). Adapted from Allele's script/bundle-mac.sh.
#
#   scripts/bundle-mac.sh            # debug build
#   scripts/bundle-mac.sh --release  # release build
#
# Output: target/<profile>/Fini.app, ad-hoc signed. scripts/sign-mac.sh re-signs it with
# Developer ID. Layout (paths fini-platform's identity.rs expects):
#   Contents/MacOS/Fini                                           the app (fini-app)
#   Contents/Helpers/fini                                         the CLI (fini-cli); not MacOS/,
#     where it would be the same file as MacOS/Fini on a case-insensitive volume
#   Contents/Library/LoginItems/FiniSendHelper.app                the send helper (fini-sendd)
#   Contents/Library/LaunchAgents/au.com.deverge.fini.sendhelper.plist
#   Contents/Resources/Fini.icns
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PROFILE=debug; FLAG=""
[[ "${1:-}" == "--release" ]] && { PROFILE=release; FLAG=--release; }

VERSION="${FINI_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)}"
BUILD_NUMBER="$(git -C "$ROOT" rev-list --count HEAD 2>/dev/null || date +%s)"

echo "==> Building Fini $VERSION ($PROFILE, build $BUILD_NUMBER)"
cargo build $FLAG -p fini-app -p fini-cli -p fini-sendd

BIN="$ROOT/target/$PROFILE"
APP="$BIN/Fini.app"
C="$APP/Contents"
HELPER="$C/Library/LoginItems/FiniSendHelper.app"
rm -rf "$APP"
mkdir -p "$C/MacOS" "$C/Helpers" "$C/Resources" "$C/Library/LaunchAgents" "$HELPER/Contents/MacOS"

cp "$ROOT/resources/Info.plist" "$C/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" -c "Set :CFBundleVersion $BUILD_NUMBER" "$C/Info.plist"
cp "$ROOT/resources/Fini.icns" "$C/Resources/Fini.icns"
cp "$BIN/fini-app" "$C/MacOS/Fini"
cp "$BIN/fini" "$C/Helpers/fini"

PKG="$ROOT/crates/fini-sendd/packaging"
sed -e "s/\$(FINI_VERSION)/$VERSION/g" "$PKG/Info.plist" > "$HELPER/Contents/Info.plist"
cp "$BIN/fini-sendd" "$HELPER/Contents/MacOS/fini-sendd"
cp "$PKG/au.com.deverge.fini.sendhelper.plist" "$C/Library/LaunchAgents/"
plutil -lint -s "$C/Info.plist" "$HELPER/Contents/Info.plist" "$C/Library/LaunchAgents/au.com.deverge.fini.sendhelper.plist"

# Copying binaries in and adding plists breaks the linker's ad-hoc signatures. Re-sign
# inside-out (never --deep, which Apple advises against) so a local build launches.
codesign --force --sign - "$HELPER"
codesign --force --sign - "$C/Helpers/fini"
codesign --force --sign - "$APP"
codesign --verify --deep --strict "$APP"
echo "==> $APP"
