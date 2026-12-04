# Direct dependencies

Versions are pinned by `Cargo.lock`; license identifiers come from the downloaded crate manifests. Upstream maintenance and release cadence were not individually audited; reassess before packaging a release.

| Crate | Version | Purpose | Declared license |
|---|---:|---|---|
| `directories` | 6.0.0 | Resolve platform config, data and cache directories. | MIT OR Apache-2.0 |
| `eframe` | 0.31.1 | Native window and glow renderer. Linux adds `x11`/`wayland`; Windows and macOS use the same default-features-disabled build with `glow`. | MIT OR Apache-2.0 |
| `egui` | 0.31.1 | UI widgets, visuals, input and navigation animation. | MIT OR Apache-2.0 |
| `egui_extras` | 0.31.1 | Render the embedded SVG logo at startup. | MIT OR Apache-2.0 |
| `rfd` | 0.15.4 | Native folder/file pickers. | MIT |
| `serde` | 1.0.229 | Serialize settings, instances, accounts and manifests. | MIT OR Apache-2.0 |
| `tokio` | 1.54.1 | Background runtime, downloads and command channel. | MIT |
| `toml` | 0.8.23 | Read and write TOML state files. | MIT OR Apache-2.0 |
| `tracing` | 0.1.44 | Structured application logging. | MIT |
| `tracing-appender` | 0.2.5 | Non-blocking daily rotating log writer. | MIT OR Apache-2.0 |
| `tracing-subscriber` | 0.3.23 | Log formatting and filtering. | MIT OR Apache-2.0 |
| `reqwest` | 0.12.28 | HTTPS client with rustls for Mojang, loaders, Modrinth and Microsoft. | MIT OR Apache-2.0 |
| `serde_json` | 1.0.154 | Version metadata, Modrinth and authentication JSON. | MIT OR Apache-2.0 |
| `sha1` | 0.10.7 | Verify Mojang metadata, client, libraries, assets and logging files. | MIT OR Apache-2.0 |
| `md-5` | 0.10.6 | Offline profile UUID generation. | MIT OR Apache-2.0 |
| `uuid` | 1.x | Format offline and account UUIDs. | MIT OR Apache-2.0 |
| `zip` | 2.6.1 | Read and safely extract native and content archives. | MIT |
| `keyring` | 3.6.3 | Store tokens in the OS credential store. Backends are target-specific: `linux-native` + `sync-secret-service`, `windows-native` (Credential Manager), `apple-native` (Keychain). | MIT OR Apache-2.0 |
| `image` | 0.25.10 | Decode project icons, skins and instance icons (PNG, JPEG, WebP). | MIT OR Apache-2.0 |
| `sha2` | 0.10.9 | Verify Modrinth SHA-512 hashes. | MIT OR Apache-2.0 |

## Build dependencies

| Crate | Scope | Purpose | Declared license |
|---|---|---|---|
| `winresource` 0.1 | Windows only | Embed the `.ico` and version metadata in the executable. Failure is a warning, not a build error. | MIT |

No runtime crate beyond the table above was added for Windows or macOS support. Platform differences use the standard library (`std::os::windows::process::CommandExt`), documented shell handlers, and target-specific features of crates already in use. That keeps the dependency surface and the audit burden identical on all three platforms.

## Deliberately not used

- OpenSSL: rustls is used instead so Windows and macOS need no extra TLS libraries.
- Tauri, Electron, webviews, Node, Python or HTML/CSS frontends: forbidden by the project's design rules.
- A third-party launcher library (`mc-launcher-core`, `lyceris`): evaluated in `docs/research.md`, not adopted.
- A system-memory crate: `/proc/meminfo`, `sysctl` and PowerShell CIM cover the three platforms without a new dependency.
