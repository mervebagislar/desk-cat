#!/bin/bash
# Signs the built Desk Cat.app with your own Apple Development certificate,
# installs it in /Applications and starts it.
#
# Why: an unsigned (ad-hoc) build gets a new fingerprint every time, so
# macOS forgets its Accessibility permission after each update. Signed with
# the same certificate, the permission stays.
#
# Usage (after `npx tauri build --bundles app`):  ./scripts/mac-install.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# Which certificate signs the app, first match wins:
#   1. DESKCAT_IDENTITY (a certificate name or its SHA-1 hash)
#   2. scripts/signing-identity.local, a one-line file kept out of git
#   3. the first Apple Development certificate in your keychain
# List yours with: security find-identity -v -p codesigning
LOCAL_ID="scripts/signing-identity.local"
IDENTITY="${DESKCAT_IDENTITY:-}"
[ -z "$IDENTITY" ] && [ -f "$LOCAL_ID" ] && IDENTITY="$(head -1 "$LOCAL_ID")"
[ -z "$IDENTITY" ] && IDENTITY="$(security find-identity -v -p codesigning | sed -n 's/.*"\(Apple Development: [^"]*\)".*/\1/p' | head -1)"
[ -n "$IDENTITY" ] || { echo "No Apple Development certificate found. Set DESKCAT_IDENTITY."; exit 1; }
APP="src-tauri/target/release/bundle/macos/Desk Cat.app"
[ -d "$APP" ] || { echo "Build first: npx tauri build --bundles app"; exit 1; }

echo "Signing with: $IDENTITY"
echo "(If macOS asks for your login password for the keychain, enter it and pick 'Always Allow'.)"
codesign --force --options runtime -s "$IDENTITY" "$APP"
codesign --verify --strict "$APP"

pkill -x desk-cat 2>/dev/null && sleep 1 || true
rm -rf "/Applications/Desk Cat.app"
cp -R "$APP" /Applications/

mkdir -p dist-mac
rm -f "dist-mac/Desk Cat_0.1.0_aarch64.dmg"
hdiutil create -quiet -volname "Desk Cat" -srcfolder "/Applications/Desk Cat.app" -ov -format UDZO "dist-mac/Desk Cat_0.1.0_aarch64.dmg"

open "/Applications/Desk Cat.app"
echo "Installed and started. dmg: dist-mac/Desk Cat_0.1.0_aarch64.dmg"
