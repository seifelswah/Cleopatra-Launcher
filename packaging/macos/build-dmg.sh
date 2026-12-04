#!/usr/bin/env bash
# Package a built .app into a DMG. macOS only (uses hdiutil).
#
#   packaging/macos/build-dmg.sh [app-path] [version]
set -euo pipefail

APP="${1:-dist/Cleopatra Launcher.app}"
VERSION="${2:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)}"
DMG="Cleopatra-Launcher-${VERSION}-macos-universal.dmg"

if [ ! -d "$APP" ]; then
  echo "App bundle not found: $APP" >&2
  exit 1
fi

rm -f "$DMG"
hdiutil create -volname "Cleopatra Launcher" -srcfolder "$APP" -ov -format UDZO "$DMG"
echo "Built $DMG"
