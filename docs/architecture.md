# Architecture

UI code stays in `ui/` and preferences in `storage/`. The UI sends `Command` values and receives `Event` values. Rendering and event handling stay on eframe's main thread. A Tokio multi-thread runtime outlives the native window and handles settings I/O on blocking workers and Mojang manifest HTTP requests asynchronously. `minecraft/versions` parses the Mojang manifest and caches it for six hours, with stale-cache fallback. `minecraft/launch` contains offline UUID and argument building; it is not wired to launch yet. `minecraft/java` detects and parses local Java runtimes.

`Settings` is a serde model stored as TOML under the OS config directory resolved by `directories` (`$XDG_CONFIG_HOME/cleopatra-launcher/settings.toml` on Linux). Logs use a daily rolling appender in the OS data directory (`$XDG_DATA_HOME/cleopatra-launcher`). The game directory is a user-selected path and is not inferred or created in Phase 1. Platform folder opening is isolated under `system/`; the OS path convention comes from `directories`.

The Home page lists official release and snapshot versions and lets the user select a version. Play remains disabled until installation and the full runtime launch path are implemented. The selected sidebar marker can slide between entries in 120 ms when the user enables animations. Motion is disabled by default.

Errors are carried as actual strings from I/O or task failures, shown in the central error banner and status bar, and should be logged. `thiserror` is reserved for core/library errors; application-edge errors can use strings initially. The launcher's UI has no direct network activity.

No game files are downloaded. Phase 2 remains incomplete until verified, resumable installation, library/assets handling, complete classpath construction and detached process tracking are implemented.
