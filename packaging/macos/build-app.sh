#!/usr/bin/env bash
# Build a macOS .app bundle from an already-built binary.
#
#   packaging/macos/build-app.sh [path-to-binary] [output-directory]
#
# Defaults to target/release/cleopatra-launcher and dist/. The bundle is
# unsigned; distribution builds need a Developer ID and notarization, which are
# maintainer credentials this repository does not hold.
set -euo pipefail

BINARY="${1:-target/release/cleopatra-launcher}"
OUT_DIR="${2:-dist}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
APP="$OUT_DIR/Cleopatra Launcher.app"

if [ ! -f "$BINARY" ]; then
  echo "Binary not found: $BINARY" >&2
  exit 1
fi

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m 755 "$BINARY" "$APP/Contents/MacOS/cleopatra-launcher"
sed "s/__VERSION__/$VERSION/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
install -m 644 assets/platform/macos/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
printf 'APPL????' > "$APP/Contents/PkgInfo"

# Ad-hoc signature keeps Gatekeeper from rejecting a locally built bundle when
# it is run from the machine that built it. It is not a distribution signature.
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true
fi

echo "Built $APP"
