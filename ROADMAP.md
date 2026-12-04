# Roadmap

This is a working plan, not a promise of dates. Items move as bugs and platform feedback arrive.

## 0.1 — cross-platform foundation (current)

- [x] One shared Rust code base for Linux, Windows and macOS
- [x] Linux packaging: AppImage, `.deb`, RPM metadata, AUR, Flatpak manifest
- [x] Windows portable build and per-user NSIS installer
- [x] macOS universal `.app` and DMG
- [x] Target-specific credential store (Secret Service, Credential Manager, Keychain)
- [x] Platform Java discovery for standard JDK locations, Homebrew, the Microsoft Store launcher and `.minecraft/runtime`
- [x] Windows process flags, memory detection and executable resources
- [x] Cross-platform CI and release workflows

## 0.2 — platform validation

- [ ] Run the Windows build on Windows 10/11 and record results
- [ ] Run the macOS build on Apple Silicon and Intel
- [ ] Verify Microsoft sign-in and token refresh on all three platforms
- [ ] Verify launch, natives extraction and Forge/NeoForge installers on Windows and macOS
- [ ] Test high-DPI UI at 150% and 200%
- [ ] Audit file dialogs (rfd) on each desktop environment

## 0.3 — runtime management

- [ ] Detect and let the user pick a runtime before install, with a clear minimum
- [ ] Download Mojang's official Java runtime where the license allows it, with hashes and user consent
- [ ] Show the Java requirement on version selection
- [ ] Improve crash reports with the real exit code, log tail and mod list

## 0.4 — content and modpacks

- [ ] Modrinth modpack (`.mrpack`) import and export
- [ ] Loader-aware update checks across all installed instances
- [ ] Optional dependency selection in the install plan
- [ ] CurseForge only if an approved API key and terms are available

## Later

- [ ] Signed and notarized release binaries (Windows Authenticode, Apple Developer ID)
- [ ] Automatic updates with signature verification
- [ ] Server list and quick-join history
- [ ] Localization
- [ ] Accessibility pass on focus order, contrast and reduced motion

## Not planned

- Telemetry, analytics, ads or a mandatory account
- Bundling or redistributing Minecraft game files
- Bypassing Microsoft/Xbox ownership or authentication checks
- Webviews, Electron, Tauri, Node, Python or HTML/CSS frontends
