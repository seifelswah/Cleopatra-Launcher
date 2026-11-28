# Architecture

Phase 1 keeps UI code in `ui/` and durable preferences in `storage/`. The UI sends `Command` values and receives `Event` values; no Minecraft feature modules exist until a phase needs them. UI rendering and event handling remain on eframe's main thread. A Tokio multi-thread runtime is created before the window and performs settings reads/writes through `spawn_blocking`; it returns results through a channel. The runtime outlives the native window. eframe uses its glow backend in Phase 1; no comparative startup measurement was made.

`Settings` is a serde model stored as TOML under the OS config directory resolved by `directories` (`$XDG_CONFIG_HOME/cleopatra-launcher/settings.toml` on Linux). Logs use a daily rolling appender in the OS data directory (`$XDG_DATA_HOME/cleopatra-launcher`). The game directory is a user-selected path and is not inferred or created in Phase 1. Platform folder opening is isolated under `system/`; the OS path convention comes from `directories`.

The selected sidebar marker can slide between entries in 120 ms when the user enables animations. Motion is disabled by default.

Errors are carried as actual strings from I/O or task failures, shown in the central error banner and status bar, and should be logged. `thiserror` is reserved for core/library errors; application-edge errors can use strings initially. The launcher's UI has no direct network activity.

No Minecraft/account/mod module is implemented in this foundation phase. Future core commands and events are defined near the application boundary then moved into feature modules when they are real; the UI must not perform blocking I/O or call a runtime itself.
