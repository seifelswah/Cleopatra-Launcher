#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-0.1.0}"
ARCH="x86_64"
APPDIR="AppDir"

rm -rf "$APPDIR" Cleopatra_Launcher*.AppImage
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/256x256/apps"

cargo build --release
install -Dm755 "target/release/cleopatra-launcher" "$APPDIR/usr/bin/cleopatra-launcher"
install -Dm644 "packaging/cleopatra-launcher.desktop" "$APPDIR/usr/share/applications/cleopatra-launcher.desktop"
install -Dm644 "assets/icon-256.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/cleopatra-launcher.png"

# AppImage requires the desktop file and icon at the AppDir root.
cp "packaging/cleopatra-launcher.desktop" "$APPDIR/cleopatra-launcher.desktop"
cp "assets/icon-256.png" "$APPDIR/cleopatra-launcher.png"

if ! command -v linuxdeploy >/dev/null 2>&1; then
  echo "linuxdeploy not found; download from https://github.com/linuxdeploy/linuxdeploy/releases" >&2
  exit 1
fi

ARCH="$ARCH" linuxdeploy --appdir "$APPDIR" --output appimage
mv Cleopatra_Launcher*.AppImage "Cleopatra-Launcher-${VERSION}-${ARCH}.AppImage"
echo "Built Cleopatra-Launcher-${VERSION}-${ARCH}.AppImage"
