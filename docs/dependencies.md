# Direct dependencies

Versions are pinned by `Cargo.lock`; license identifiers below come from the downloaded crate package manifests. Upstream maintenance and release cadence were not individually audited in this phase; reassess before packaging a release.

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
| `reqwest` | 0.12.28 | HTTPS client with rustls for Mojang metadata and game downloads. | MIT OR Apache-2.0 |
| `serde_json` | 1.0.154 | Parse version manifest and version JSON. | MIT OR Apache-2.0 |
| `sha1` | 0.10.7 | Verify version metadata, client, libraries, assets and logging files. | MIT OR Apache-2.0 |
| `md-5` | 0.10.6 | Offline profile UUID generation. | MIT OR Apache-2.0 |
| `uuid` | 1.x | Format the offline profile UUID. | MIT OR Apache-2.0 |
| `zip` | 2.6.1 | Read and safely extract native library archives. | MIT |
| `keyring` | 3.6.3 | Store Microsoft refresh/access tokens in the OS credential store. Linux uses Secret Service/keyutils, macOS the Keychain, Windows Credential Manager. | MIT OR Apache-2.0 |
| `image` | 0.25.10 | Decode Modrinth icons/gallery images, Minecraft skins and local instance icons. Built with only PNG, JPEG and WebP support. | MIT OR Apache-2.0 |
| `sha2` | 0.10.9 | Verify Modrinth's published SHA-512 content hashes. | MIT OR Apache-2.0 |

Database and notification crates remain deferred. `keyring` is configured with `linux-native`, `sync-secret-service`, `apple-native` and `windows-native` so the same account code compiles per platform; on Linux the Secret Service backend requires an unlocked session keyring, and a failure is reported instead of falling back to plaintext storage.
