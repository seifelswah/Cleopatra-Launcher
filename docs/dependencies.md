# Phase 1 direct dependencies

Versions are pinned by `Cargo.lock`; license identifiers below come from the downloaded crate package manifests. Maintenance/release cadence was not individually audited before this foundation build. Reassess upstream activity before a release.

| Crate | Version | Purpose in this phase | Declared license |
|---|---:|---|---|
| `directories` | 6.0.0 | Resolve platform config and data directories. | MIT OR Apache-2.0 |
| `eframe` | 0.31.1 | Native egui window and glow renderer. | MIT OR Apache-2.0 |
| `egui` | 0.31.1 | UI widgets, visuals, input and navigation animation. | MIT OR Apache-2.0 |
| `egui_extras` | 0.31.1 | Render the embedded SVG logo at startup. | MIT OR Apache-2.0 |
| `rfd` | 0.15.4 | Native game-directory folder picker. | MIT |
| `serde` | 1.0.229 | Serialize settings structure. | MIT OR Apache-2.0 |
| `tokio` | 1.54.1 | Background settings task runtime and command channel. | MIT |
| `toml` | 0.8.23 | Read and write the settings file. | MIT OR Apache-2.0 |
| `tracing` | 0.1.44 | Structured application error logging. | MIT |
| `tracing-appender` | 0.2.5 | Non-blocking daily rotating log file writer. | MIT |
| `tracing-subscriber` | 0.3.23 | Format and filter file/debug logging. | MIT |

HTTP, database, account, notification and archive crates are intentionally deferred until phases that use those features.
