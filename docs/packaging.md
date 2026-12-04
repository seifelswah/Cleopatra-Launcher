# Packaging and distribution

Cleopatra is a single Rust/egui binary with per-platform packaging metadata. All builds come from the same code base.

## Artifacts

| Platform | Artifact | Produced by |
|---|---|---|
| Linux x86_64 | `.tar.gz` + SHA-256, `.deb`, AppImage | `release.yml` |
| Windows x86_64 | portable `.zip` + SHA-256, NSIS `-setup.exe` | `release.yml` |
| macOS universal | `.app`, `.dmg` + SHA-256, `.app.zip` | `release.yml` |

Every release attaches the artifacts and SHA-256 checksums to a GitHub Release created from a `v*` tag.

## Icons and branding

- `assets/icon-1024.png` — master mark (pixel-art black cat on a white square).
- `assets/icon-256.png` — window icon embedded in the binary at build time.
- `assets/platform/linux/cleopatra-{16..512}.png` — hicolor icon sizes for Linux packages.
- `assets/platform/windows/cleopatra.ico` — multi-size Windows icon, embedded by `build.rs` and used by the installer.
- `assets/platform/macos/AppIcon.icns` — macOS bundle icon.
- `docs/assets/hero.png`, `docs/promotional/social-preview.png` — repository artwork.

The ICNS file is an `icns` container of PNG payloads (`icp4`, `icp5`, `icp6`, `ic07`–`ic10`). Regenerating it needs the PNG sizes listed in the container; `iconutil` on macOS is the usual tool, but the committed file was produced from the same master PNGs and is valid on macOS.

## Linux

- `.github/workflows/release.yml` builds the tarball, `.deb` (cargo-deb) and AppImage (linuxdeploy).
- `packaging/cleopatra-launcher.desktop` and `.metainfo.xml` are installed by the packages.
- `packaging/aur/PKGBUILD` builds the AUR package.
- `packaging/flatpak/io.github.cleopatra-launcher.CleopatraLauncher.yml` is the Flatpak manifest.
- `packaging/build-appimage.sh` builds locally with linuxdeploy.

Runtime requirements: an OpenGL-capable graphics stack, a Java runtime for Minecraft (detected, not bundled), and an unlocked Secret Service provider for Microsoft tokens.

## Windows

- Portable package: `cleopatra-launcher.exe`, `LICENSE`, `README.md` in a ZIP.
- Installer: `packaging/windows/installer.nsi`, per-user install under
  `%LOCALAPPDATA%\Programs\Cleopatra Launcher`, Start Menu and desktop shortcuts,
  a standard uninstaller and uninstall registry entries. No administrator prompt.
- The executable embeds the `.ico` and version metadata through `build.rs` and
  `winresource`; if the resource compiler is unavailable the build continues with
  a warning and the executable keeps the window icon set at runtime.
- Tokens use Windows Credential Manager.
- Binaries are unsigned; SmartScreen may warn.

## macOS

- `packaging/macos/Info.plist` defines the bundle (`org.cleopatra.cleopatra-launcher`,
  executable name, icon, minimum system 10.15, high resolution, games category).
- `packaging/macos/build-app.sh` builds the `.app` from a binary and ad-hoc signs it locally.
- `packaging/macos/build-dmg.sh` creates the compressed DMG with `hdiutil`.
- CI builds `aarch64-apple-darwin` and `x86_64-apple-darwin` separately and combines them with `lipo` into a universal binary.
- Tokens use the Keychain.
- Distribution builds are unsigned and not notarized; users must approve the app on first launch.

## CI

- `ci.yml`: `cargo fmt --check` once on Linux, then clippy with `-D warnings`, tests and a release build on Ubuntu, Windows and macOS. Linux installs the X11/Wayland/GL and D-Bus development packages.
- `release.yml`: triggered by `v*` tags or manually; builds all three platforms and publishes the release.

## Verification status

- Linux artifacts were built from this checkout: `cargo build --release` and the local release binary were run and captured for screenshots. The `.deb`, AppImage, Flatpak and AUR recipes were not rebuilt in this environment.
- Windows and macOS jobs are defined but could not be executed on the Linux development machine. Their success depends on the GitHub runners; treat the first tagged run as the verification point.
- Code signing requires maintainer credentials that this repository does not hold.

## Uploading to GitHub

```sh
git remote add origin git@github.com:seifelswah/Cleopatra-Launcher.git
git push -u origin main
git tag v0.1.0 && git push origin v0.1.0
```

The tag starts the release workflow. Do not publish artifacts from an untested local build as a release.
