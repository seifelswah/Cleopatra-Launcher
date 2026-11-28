# Architecture

UI code stays in `ui/` and preferences in `storage/`. The UI sends `Command` values and receives `Event` values. Rendering and event handling stay on eframe's main thread. A Tokio multi-thread runtime outlives the native window and handles settings I/O on blocking workers and Mojang HTTP requests asynchronously. `minecraft/versions` parses the Mojang manifest and caches it for six hours, with stale-cache fallback. `minecraft/installer` downloads clients, libraries, natives, assets, and logging configuration, verifies SHA-1 and size, and skips verified files on reruns. Native archive extraction enforces path, entry-count, and expanded-size limits. `minecraft/launch` builds offline UUIDs and JVM/game arguments; `minecraft/java` detects local runtimes using paths supplied by `system/`.

`Settings` is a serde model stored as TOML under the OS config directory resolved by `directories` (`$XDG_CONFIG_HOME/cleopatra-launcher/settings.toml` on Linux). Logs use a daily rolling appender in the OS data directory (`$XDG_DATA_HOME/cleopatra-launcher`). The game directory is user-selected or defaults to `<OS data dir>/game`. Platform folder opening and Java candidate paths are isolated under `system/`.

The Home page lists official release and snapshot versions, lets the user enter an offline profile name, installs a selected version, and launches it through `std::process::Command`. Game output is drained on reader threads into a bounded in-memory log view. The child process is owned by a detached waiter thread, so closing the launcher does not kill the game. The selected sidebar marker can slide between entries in 120 ms when the user enables animations. Motion is disabled by default. The window collapses the sidebar to an icon rail below 760 points and allows down to 480x320, with scrollable content.

Errors are carried as actual strings from I/O or task failures and shown in the central error banner, status bar, or game log. The UI performs no direct network activity.

Offline mode does not authenticate a Minecraft account. Microsoft authentication remains out of scope until Phase 3. Game files are downloaded only from official URLs in Mojang metadata.
