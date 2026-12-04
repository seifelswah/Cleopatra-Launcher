# Changelog

All notable changes are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions use [Semantic Versioning](https://semver.org/).

## [0.1.0] — 2026-12-04

First public release.

### Added

- Native Linux, Windows and macOS support from one Rust code base.
- Isolated Minecraft instances with create, rename, duplicate, import, icon, open-folder and confirmed delete.
- Official Mojang install and repair with SHA-1 and size verification, atomic replacement and safe native extraction.
- Fabric and Quilt loader installation; Forge and NeoForge installation through their official installers and adoption of existing profiles.
- Modrinth search, project pages, dependency planning, verified downloads, enable/disable, update checks and removal for mods, resource packs and shaders.
- Microsoft device-code sign-in with entitlement checks, multiple accounts, token refresh and OS credential store storage; clearly labelled offline profiles.
- Per-instance memory, Java runtime, JVM/game arguments, resolution, fullscreen and join-on-launch settings.
- Live install/content progress, streaming game log, status bar and diagnostics.
- Linux packages (AppImage, deb, RPM metadata, AUR, Flatpak manifest), Windows portable ZIP and NSIS installer, macOS universal app and DMG.
- Cross-platform CI (format, clippy, tests, release build) and tagged release workflow.

### Fixed

- `keyring` only enabled the Linux backends, so Credential Manager and Keychain were compiled out.
- Windows memory detection used `wmic`, which recent Windows 11 installations no longer include.
- Release executables on Windows opened a console window.
- Java probes and game launches could flash a console window on Windows.
- Platform error messages referred to XDG directories on every platform.
- Documentation claimed Forge/NeoForge installation was unimplemented and that keyring's platform features were already enabled.

### Known limitations

- Windows and macOS builds are compiled in CI but were not run on hardware during this release.
- Java runtimes are detected, not downloaded.
- CurseForge, modpack import and signed/notarized binaries are not available yet.
- Microsoft sign-in requires a registered public client ID; no secret is shipped.

[0.1.0]: https://github.com/seifelswah/Cleopatra-Launcher/releases/tag/v0.1.0
