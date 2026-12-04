![Cleopatra Launcher](docs/assets/hero.png)

# Cleopatra Launcher

Cleopatra is a lightweight, open-source launcher for **Minecraft: Java Edition**, written entirely in Rust with an egui interface. It installs the official game files, keeps every instance isolated, manages Fabric, Quilt, Forge and NeoForge, browses Modrinth, and signs in with a Microsoft account. It runs natively on Linux, Windows and macOS from one shared code base.

It is not a wrapper around another launcher and it does not ship, mirror or patch Minecraft. Game files come from Mojang's official metadata, and every download is hash-verified.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/home-dark.png">
    <img src="docs/screenshots/home.png" alt="Cleopatra Launcher home screen with a selected instance, Play button and launch settings" width="900">
  </picture>
</p>

## Features

- **Isolated instances.** Each instance has its own game folder, worlds, options, mods, logs and screenshots. Create, rename, duplicate, import, re-icon and delete with confirmation.
- **Official installation.** Version metadata, the client jar, libraries, natives, assets and logging configuration come from Mojang, checked against SHA-1 and size, written through temporary files and atomic renames. Verify/repair fixes broken installs.
- **Mod loaders.** Fabric and Quilt profiles are installed from their official meta and Maven services. Forge and NeoForge are installed by their official installers, or adopted from an existing installation without duplicating files.
- **Modrinth.** Search, filter and sort projects; view galleries and compatible versions; resolve required dependencies; detect conflicts; download with SHA-512 verification and manage installed mods, resource packs and shaders (enable, disable, update, remove).
- **Accounts.** Microsoft device-code sign-in through Microsoft, Xbox Live and Minecraft Services. Multiple accounts, token refresh, skins, and OS-keyring-only token storage. Offline profiles are clearly labelled and only work on offline-mode servers.
- **Launch control.** Per-instance memory limits, Java runtime selection, JVM and game arguments, resolution, fullscreen, a join-on-launch server and custom game directories.
- **Download manager and diagnostics.** Live download progress, install verification results, a streaming game log and a status bar that reports the selected instance, launch state and active downloads.

## Screenshots

<table>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/instances-dark.png">
        <img src="docs/screenshots/instances.png" alt="Instance creation, import and instance details">
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/modrinth-dark.png">
        <img src="docs/screenshots/modrinth.png" alt="Modrinth mod browser and installed content manager">
      </picture>
    </td>
  </tr>
  <tr>
    <td align="center"><sub>Instances, import and per-instance settings</sub></td>
    <td align="center"><sub>Modrinth browser and installed content</sub></td>
  </tr>
</table>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/settings-dark.png">
    <img src="docs/screenshots/settings.png" alt="Appearance, memory, Microsoft sign-in, Java runtime and download settings" width="900">
  </picture>
</p>

The captures follow your GitHub theme and switch between the launcher's light and dark palettes. Both variants of every page, including Accounts, are in [`docs/screenshots`](docs/screenshots).

## Supported platforms

| Platform | Status | Notes |
|---|---|---|
| **Linux** (x86_64, aarch64) | Supported, built and tested here | X11 and Wayland. Native packages, `.deb`, AppImage and AUR/Flatpak metadata. |
| **Windows** 10/11 (x86_64) | Supported; CI build, not yet run on hardware here | Portable ZIP and per-user installer. Credential Manager for tokens. |
| **macOS** 10.15+ (Apple Silicon and Intel) | Supported; CI build, not yet run on hardware here | Universal `.app` and DMG. Keychain for tokens. |

Windows and macOS support lives in the same binary and the same core code; only Java discovery, memory detection, credential-store backend and packaging are platform-specific. Those two platforms were **not executed on hardware in this repository's development environment**, so runtime confirmation there is the responsibility of CI and of users filing bugs. Linux was built, tested and launched.

## Installation

Download the latest artifact from [GitHub Releases](https://github.com/seifelswah/Cleopatra-Launcher/releases).

### Linux

- **AppImage**: `chmod +x Cleopatra-Launcher-*.AppImage && ./Cleopatra-Launcher-*.AppImage`
- **Debian/Ubuntu**: `sudo apt install ./cleopatra-launcher_*.deb`
- **Arch/CachyOS**: build [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD) (AUR publication is maintainer work).
- **Flatpak**: the manifest is in [`packaging/flatpak`](packaging/flatpak) but the app is not on Flathub yet, so build it locally.

### Windows

- **Installer**: run `Cleopatra-Launcher-*-setup.exe`. It installs per user, so no administrator prompt is required.
- **Portable**: unzip `cleopatra-launcher-windows-x86_64-portable.zip` and run `cleopatra-launcher.exe`.

The Windows builds are unsigned. SmartScreen may warn about an unknown publisher.

### macOS

Open `Cleopatra-Launcher-*-macos-universal.dmg`, drag **Cleopatra Launcher.app** to Applications. The build is unsigned and not notarized: on first launch, right-click the app and choose **Open**, or allow it under *System Settings → Privacy & Security*.

## Build from source

Requires a stable Rust toolchain and the platform toolchain below.

```sh
git clone https://github.com/seifelswah/Cleopatra-Launcher.git
cd Cleopatra-Launcher
cargo build --release
```

Run the binary from `target/release/cleopatra-launcher` (`cleopatra-launcher.exe` on Windows).

### Linux prerequisites

```sh
# Debian/Ubuntu
sudo apt install libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev libxkbcommon-dev \
  libdbus-1-dev pkg-config
```

An OpenGL-capable GPU and driver are required by the glow renderer. Microsoft token storage needs an unlocked Secret Service provider (GNOME Keyring or KDE Wallet).

### Windows prerequisites

Install the MSVC Rust toolchain (`x86_64-pc-windows-msvc`) with Visual Studio Build Tools. No additional system libraries are needed.

### macOS prerequisites

Install the Xcode Command Line Tools. For a universal app:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
lipo -create target/{aarch64,x86_64}-apple-darwin/release/cleopatra-launcher \
  -output target/cleopatra-launcher-universal
packaging/macos/build-app.sh target/cleopatra-launcher-universal dist
packaging/macos/build-dmg.sh "dist/Cleopatra Launcher.app"
```

### Requirements for the game

- A Java runtime. Cleopatra detects installed JDKs/JREs and the runtimes bundled by the official launcher; it does **not** download Java automatically.
- A Microsoft account that owns Minecraft: Java Edition for online play, or an offline profile for offline-mode servers.
- Microsoft sign-in needs a registered public client application ID, because Microsoft does not allow launchers to embed a secret. See [`docs/requirements.md`](docs/requirements.md).

## Technology

| Layer | Choice |
|---|---|
| Language | Rust 2021, stable |
| UI | egui/eframe 0.31, glow renderer, embedded Inter and JetBrains Mono |
| Async and HTTP | Tokio, reqwest with rustls (no OpenSSL) |
| Storage | TOML files for settings, instances and accounts; `keyring` for tokens |
| Game metadata | Mojang, Fabric, Quilt, Forge, NeoForge and Modrinth public APIs |
| Packaging | AppImage, deb, RPM metadata, AUR, Flatpak manifest, Windows NSIS, macOS app/DMG |

The direct dependency list, versions and licenses are in [`docs/dependencies.md`](docs/dependencies.md). Every outbound host is documented in [`docs/network.md`](docs/network.md).

## Project structure

```text
src/
  main.rs, app.rs          process setup, command/event channel, application state
  ui/                      theme, icons, sidebar, pages and reusable components
  minecraft/               versions, installer, loaders, launch, Java, network
  accounts/                Microsoft device flow, offline profiles, storage
  instances/               instance model, creation, import, duplication
  mods/                    Modrinth client and content installation
  storage/                 TOML settings, instances and accounts
  system/                  platform boundary
    linux.rs, windows.rs, macos.rs
docs/                      architecture, network, packaging, portability, QA
packaging/                 Linux, Windows and macOS packaging inputs
assets/                    fonts, logo and per-platform icon sets
```

Core modules never import egui. The UI sends commands and receives events; all I/O runs on a Tokio runtime, and the UI thread never blocks. Platform differences are limited to `src/system/`.

## Development status

Version **0.1.0** is an early public release. Working: official installs and repairs, Fabric/Quilt/Forge/NeoForge, Modrinth content, Microsoft and offline accounts, per-instance launch settings, and cross-platform packaging.

Known limitations:

- Windows and macOS runtime behavior is not yet verified on real machines (CI compiles both).
- Java is detected, not downloaded or managed.
- CurseForge is not implemented because it needs an approved API key.
- Microsoft sign-in requires your own public client ID; no client secret is shipped.
- Release binaries are unsigned and macOS builds are not notarized.
- The interface is designed for desktop sizes down to 480×320; high-DPI scaling is implemented but 150%/200% is not fully exercised.

## Roadmap

The next milestones are tracked in [`ROADMAP.md`](ROADMAP.md): managed Java runtimes, Windows/macOS runtime validation, signed releases, modpack imports and automated UI tests.

## Contributing

Bug reports and pull requests are welcome. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) first: it covers the architecture rules, the no-fake-functionality policy, tests, formatting and commit expectations.

## License

MIT. See [`LICENSE`](LICENSE).

Cleopatra Launcher is not affiliated with Mojang Studios or Microsoft. Minecraft is a trademark of Mojang Synergies AB.
