# Cleopatra Launcher

A lightweight, open-source Minecraft Java Edition launcher written in Rust with egui. It manages isolated instances, installs the official game files, installs Fabric and Quilt loaders, adopts existing Forge/NeoForge installations, browses and installs Modrinth mods, resource packs and shaders, signs in with a Microsoft account, and configures memory, Java, resolution and JVM arguments per instance.

## Build and run

Requires stable Rust and the native graphics/windowing development packages for eframe on your Linux distribution.

```sh
cargo run --release
```

## Install

### From a release (recommended)

Download the latest tarball, `.deb`, or AppImage from the
[GitHub Releases](https://github.com/cleopatra-launcher/cleopatra-launcher/releases) page.

- **Debian / Ubuntu**: `sudo apt install ./cleopatra-launcher_*.deb`
- **Fedora / openSUSE (RPM)**: `sudo rpm -i cleopatra-launcher-*.rpm` or `sudo dnf install ./cleopatra-launcher-*.rpm`
- **Arch / CachyOS (AUR)**: `yay -S cleopatra-launcher` (or build `packaging/aur/PKGBUILD` manually)
- **Any distro (AppImage)**: `chmod +x Cleopatra-Launcher-*.AppImage && ./Cleopatra-Launcher-*.AppImage`
- **Flatpak**: `flatpak install --user cleopatra-launcher.flatpak` (once published to Flathub)

### From source

```sh
git clone https://github.com/cleopatra-launcher/cleopatra-launcher.git
cd cleopatra-launcher
cargo build --release
./target/release/cleopatra-launcher
```

Official inclusion in each distribution's repository is tracked in `docs/packaging.md`.

## Screenshots

Drop PNG files into `screenshots/` and they will be shown here. Expected names:

![Dashboard](screenshots/dashboard.png)
![Instances](screenshots/instances.png)
![Mod browser](screenshots/mod_browser.png)
![Accounts](screenshots/accounts.png)

## What works

- **Instances** — create with a name, Minecraft version, loader and category; each instance owns its game folder, saves, mods, options, logs and screenshots. Rename, duplicate, icon, import, open, and confirmed delete. Custom working directories are supported.
- **Game installation** — official Mojang metadata only, SHA-1 and size verification, atomic file replacement, repair of existing installations, and the version-specific natives layout.
- **Loaders** — Fabric and Quilt profiles and libraries are downloaded from the official meta/maven services with verified hashes. Imported Forge and NeoForge folders reuse their existing profile and libraries; automatic Forge/NeoForge installer execution is not implemented.
- **Modrinth** — search, filters, sort, project pages, galleries, compatible version lists, required dependency resolution, conflict checks, verified downloads, enable/disable without deletion, updates, and removal. Resource packs and shaders use the same pipeline; shaders are filtered through Iris/OptiFine/Canvas compatibility and the UI states the Iris requirement.
- **Accounts** — Microsoft device-code sign-in through Microsoft, Xbox Live and Minecraft Services, multiple accounts, switching, removal, profile skins, automatic token refresh, and OS keyring-only token storage. Offline profiles remain clearly separate and labelled.
- **Launch settings** — per-instance RAM limits, Java runtime selection/detection, JVM and game arguments, resolution, fullscreen, and custom game directory. Global memory defaults apply to new instances.
- **Home / status** — play, verify, install, live game log, install/content progress, and a status bar.

Microsoft sign-in needs a registered public client application ID, because Microsoft does not allow launchers to ship a secret. See `docs/requirements.md`. Cleopatra does not bypass ownership checks: entitlement and profile are verified before an account is accepted.

Settings, instances and accounts are stored as TOML under the XDG config directory; daily logs live under the XDG data directory. Tokens never go in those files.

## Third-party assets

Inter and JetBrains Mono are embedded under the SIL Open Font License; their license texts are in `assets/fonts/`. The geometric Cleopatra logo is project artwork. Navigation icons are drawn as native line geometry in the Lucide style.
