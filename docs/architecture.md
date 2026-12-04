# Architecture

UI code stays under `ui/`; core logic under `minecraft/`, `instances/`, `accounts/`, `mods/`, `storage/` and `system/` never imports egui. The UI sends `Command` values and receives `Event` values. Rendering and event handling stay on eframe's main thread. A Tokio multi-thread runtime outlives the native window and performs HTTP, downloads, hashing, filesystem work and Java detection on workers; the UI thread never blocks or performs I/O. The same process runs on Linux, Windows and macOS; there is no per-platform application or UI.

## Platform boundary

Everything the operating system provides is behind `src/system/`:

```text
src/system/mod.rs        shared API
                         JAVA_HOME / PATH / ~/.sdkman / ~/.jdks / ~/.gradle
                         ~/.minecraft/runtime scanning
                         system::command() (CREATE_NO_WINDOW on Windows)
src/system/linux.rs      /usr/lib/jvm, /usr/java, /opt/java, Steam and
                         Flatpak runtimes, /proc/meminfo, xdg-open
src/system/windows.rs    Program Files JDK vendors, LOCALAPPDATA Adoptium,
                         Microsoft Store launcher runtime, %APPDATA%\.minecraft,
                         PowerShell CIM memory query, rundll32/explorer
src/system/macos.rs      /usr/libexec/java_home, {/Library,~/Library}/Java,
                         Homebrew opt prefixes, JetBrains JBR, Minecraft
                         runtime, sysctl hw.memsize, open
```

`system::command()` is the only way JVM processes are started: Java probes, the Forge/NeoForge installer and the game itself. On Windows it adds `CREATE_NO_WINDOW` so no console flashes; the game window is unaffected. On Linux and macOS it is a plain `Command`.

The `keyring` dependency is declared per target: `linux-native` + `sync-secret-service`, `windows-native`, or `apple-native`. The token code is shared; only the credential store differs. There is no plaintext fallback.

Release builds on Windows use the `windows` subsystem, and `build.rs` embeds the `.ico` and version metadata. macOS needs an `.app` bundle for correct activation, icons and Retina behavior; `packaging/macos/Info.plist` is the source for that bundle.

## Minecraft installation

`minecraft/versions` parses the Mojang manifest and caches it for six hours, with stale-cache fallback. `minecraft/installer` downloads clients, libraries, natives, assets and logging configuration, verifies SHA-1 and size, and skips verified files. Downloads use temporary files and atomic renames. Native selection follows Mojang's `os.name`/`os.arch` rules, including the `osx` alias and arm64/x86 classifiers. Native extraction enforces path, entry-count and expanded-size limits, rejects symlinks, and follows the layout the version metadata asks for: modern versions point `java.library.path` at `${natives_directory}/java` and preserve the archives' internal paths, while older versions use the flat natives folder.

`minecraft/loaders` installs Fabric and Quilt from their official meta services: it lists stable loader versions, fetches the loader profile, derives Maven paths, fetches missing checksums from maven `.sha1` files, downloads every library into `libraries/`, and verifies published hashes. The installer merges the loader profile into the vanilla metadata (main class, JVM/game arguments and libraries) and writes it under `versions/<loader-id>/`; the install report records that merged path and the loader classpath.

Forge and NeoForge installers are downloaded from their official Maven hosts, verified, and executed with `--installClient` using a detected Java runtime; the resulting profile is then adopted. `adopt_existing` also finds a profile already installed in the instance, verifies or reuses its libraries, and launches it. No installer output is trusted; the profile and libraries are validated before use.

`minecraft/launch` builds offline UUIDs and JVM/game arguments, adds per-instance memory, JVM arguments, window size and fullscreen flags, and substitutes either an offline identity or a Microsoft access token/UUID. Argument strings are split by a small quote-aware parser and never passed through a shell. The classpath is built with `std::env::join_paths`, so the separator is correct on Windows. `minecraft/java` detects local runtimes using paths supplied by `system/`, picks the requested major version or the closest newer one, and can list every discovered runtime for the settings UI.

## Instances

`instances/mod.rs` owns the persistent model: Minecraft version, loader kind/version, category, icon, game folder, last install report, and per-instance launch settings. Instances are isolated; every content operation targets the selected instance's `mods`, `resourcepacks` or `shaderpacks` folder under its working directory. Custom working directories only move saves/options, while versions, libraries and assets stay in the launcher-managed folder.

Creation validates names, categories, memory and resolution settings. Import detects a vanilla installation or an existing loader profile and matches the Minecraft version against the Mojang manifest. Duplicates receive a fresh game folder so worlds and options are not silently shared. Deletion requires confirmation and refuses to remove folders that are not direct children of the current instances base.

## Accounts

`accounts/mod.rs` stores the account list and selection in `accounts.toml` (no secrets). Offline accounts use the standard offline UUID and are labelled "Offline" everywhere. Microsoft accounts use the Minecraft profile ID.

`accounts/microsoft.rs` implements the official public-client device-code flow: Microsoft OAuth device code and token endpoints, Xbox Live user authentication, XSTS authorization for the Minecraft relying party, Minecraft Services login, entitlement check and profile fetch. It handles pending/slow-down/declined/expired responses, child-account and region XSTS errors, and refuses accounts that do not own Java Edition or have no Java profile. Access and refresh tokens are serialized only into the OS credential store through `keyring` (Secret Service on Linux, Credential Manager on Windows, Keychain on macOS); the launcher never requests Microsoft passwords or a client secret, and never writes tokens to TOML or logs. Expired Minecraft tokens are refreshed on launch; keyring failures surface as errors and do not fall back to plaintext storage.

## Modrinth content

`mods/modrinth.rs` is a typed client for the Modrinth v2 API with HTTPS-only host checks for `api.modrinth.com` and the CDN. Search uses facets for project type, Minecraft version, loader and category. Project and version models retain only fields the UI uses.

`mods/content.rs` plans before downloading. A plan selects a version compatible with the instance's Minecraft version and loader, walks required dependencies recursively with a bounded graph, resolves each dependency's compatible version, detects two-version conflicts and declared incompatibilities, and reports optional/external dependencies. Nothing is downloaded until the user confirms the plan. Installation downloads to a unique temporary file in the target folder, verifies Modrinth's SHA-512 (falling back to SHA-1), then atomically replaces the file. A per-instance `.cleopatra/content.toml` manifest records project, version, title, filename, kind and enabled state.

Enable/disable renames `.jar`/`.zip` to `.disabled` and back; removal deletes only the file in the content directory after confirmation. Updates compare the installed version ID with the newest compatible Modrinth version. Resource packs use the same pipeline without a loader filter. Shaders are filtered through Iris/OptiFine/Canvas loaders, and the UI states that Iris or OptiFine must be installed for the instance.

## UI and images

Navigation is Home, Instances, Modrinth, Accounts, Downloads and Settings. The Modrinth page switches between Mods, Resource Packs and Shaders and also hosts the installed-content manager; instance details provide Overview, Mods, Resource Packs, Shaders, Settings and Game Files tabs. A single background image loader fetches and decodes Modrinth icons/gallery images, Minecraft skins and local instance icons, enforcing HTTPS hosts and a 20 MiB limit, then uploads decoded RGBA textures on the UI thread.

Settings, instances and accounts are serde models stored as TOML under the OS config directory resolved by `directories`; logs use a daily rolling appender in the OS data directory. On Linux these are XDG folders, on Windows `%APPDATA%`/`%LOCALAPPDATA%`, on macOS `~/Library/Application Support` and `~/Library/Caches`.

Errors are carried as actual strings from I/O, network or task failures and shown in the page error banner, status bar, or game log. Network hosts are limited to the documented lists in `docs/network.md`.
