# Cross-platform portability audit

This document records what was inspected before Windows and macOS support was
added, what was already portable, and what had to change. It is kept for
contributors so the same questions do not have to be answered twice.

## Baseline

One Rust binary built with eframe/egui 0.31 on the glow renderer. Core logic
(`minecraft/`, `instances/`, `accounts/`, `mods/`, `downloads/`, `storage/`)
does not import egui. `ui/` sends `Command` values over a Tokio-managed channel
and receives `Event` values on the UI thread.

The Linux release path was working: `cargo fmt`, `cargo clippy --all-targets`,
`cargo test`, `cargo build --release`, AppImage/deb/RPM/AUR/Flatpak metadata and
a Linux-only CI/release workflow existed.

## What was already portable

| Area | Status before the port |
|---|---|
| Minecraft version metadata, libraries, assets, natives | Portable. Natives are selected from Mojang's `os.name`/`os.arch` rules with the macOS `osx` alias and arm64/x86 classifiers handled. |
| Hash verification, atomic file replacement, zip-slip and zip-bomb limits | Portable. Uses `std`, `sha1`, `sha2` and `zip`. |
| Launch command construction | Portable. Separate arguments, `std::env::join_paths` (which uses `;` on Windows and `:` elsewhere), no shell. |
| Offline UUIDs and argument substitution | Portable. |
| Modrinth client, dependency planning, content manifest | Portable. |
| Configuration, instances, accounts storage | Portable through `directories`. |
| UI, theme, fonts, icons | Portable. Inter and JetBrains Mono are embedded. |
| Microsoft device-code flow | Portable. `reqwest` with rustls avoids OpenSSL on every target. |
| Forge/NeoForge installer adoption | Portable process handling, but Java had to be discoverable on Windows/macOS. |

## Portability problems found

1. **`system/mod.rs` mixed three platforms in one file.** Java discovery,
   memory detection, URL/folder opening and windowing assumptions were
   interleaved. Splitting it into `linux.rs`, `windows.rs` and `macos.rs`
   behind one API was the first change.
2. **`keyring` only declared Linux backends.** `Cargo.toml` enabled only
   `linux-native` and `sync-secret-service`, so macOS Keychain and Windows
   Credential Manager were compiled out. This was the only hard build blocker.
3. **Java discovery ignored Windows and macOS conventions.** No
   `Program Files\Eclipse Adoptium`, no `/Library/Java/JavaVirtualMachines`,
   no `/usr/libexec/java_home`, no Homebrew prefixes, no Microsoft Store or
   `.minecraft/runtime` trees. On macOS a Finder-launched app also has a minimal
   `PATH`, so `PATH` alone finds almost nothing.
4. **Windows memory detection used `wmic`**, which is removed from current
   Windows 11 installations. The CIM query is now primary.
5. **Java probes and game launch had no Windows process flags**, so a console
   window could flash for each candidate JVM probe and on launch.
6. **Release builds had no `windows_subsystem = "windows"`**, so a release
   executable opened a console window.
7. **No Windows or macOS packaging.** Only a bare binary tarball existed. There
   was no `.ico`, no `.icns`, no `.app` bundle, no DMG, no installer, and no
   macOS `Info.plist` (which eframe needs for a proper GUI bundle).
8. **CI and release were Linux-only**, including the shell commands and
   dependency installation.
9. **User-facing errors said "XDG config directory"** even on platforms that
   have no XDG directories.
10. **Documentation drift.** `docs/dependencies.md` claimed keyring's
    `apple-native`/`windows-native` features were enabled (they were not), and
    `docs/requirements.md` still called Forge/NeoForge installation
    unimplemented while `minecraft/loaders.rs` downloads and runs the official
    installer. Both are corrected.
11. **Screenshot slot was empty.** `screenshots/` existed but had no images and
    README linked to files that were not there.

## Architecture after the port

```text
src/system/mod.rs        shared API, PATH/JAVA_HOME/~/.jdks scanning,
                         official-launcher runtime scanning, process helper
src/system/linux.rs      /usr/lib/jvm, Steam/Flatpak runtimes, /proc/meminfo,
                         xdg-open
src/system/windows.rs    Program Files JDK vendors, Store launcher runtime,
                         PowerShell CIM memory query, rundll32/explorer
src/system/macos.rs      /usr/libexec/java_home, JavaVirtualMachines, Homebrew,
                         JetBrains JBR, hw.memsize, open
```

`system::command()` adds `CREATE_NO_WINDOW` on Windows and is used for every
JVM probe, the Forge installer and the game process. On Linux and macOS it is
a plain `Command`.

No new crates were added. Platform-specific libraries are enabled through
target-specific feature tables for crates that were already dependencies
(`keyring`).

## Verified versus unverified

- **Linux**: built, tested, linted and launched in this environment. Real
  screenshots were captured from that build.
- **Windows and macOS**: implemented against documented platform APIs. The CI
  workflow is configured to build them on `windows-latest` and `macos-latest`.
  They could not be compiled or executed on this Linux machine (no MinGW or
  Apple SDK toolchain and no root access to install them), so their first real
  verification is the first CI run, followed by running the artifacts on those
  systems. This limitation is repeated in the README.
