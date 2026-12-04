# Cleopatra Launcher

A lightweight, open-source Minecraft Java Edition launcher. 100% Rust. Linux first (Arch, CachyOS), Windows and macOS later.

## Stack (fixed)
- Rust stable, edition 2021 or later, Cargo workspace only if it earns its keep
- GUI: egui + eframe (wgpu or glow backend, pick whichever starts faster and measure)
- Async: tokio. HTTP: reqwest with rustls (no OpenSSL dependency)
- serde, serde_json, rusqlite (bundled feature), keyring, tracing + tracing-subscriber, notify-rust, zip, uuid, rfd, directories (XDG paths)
- Forbidden: Electron, Tauri, webviews, Node, Python, HTML/CSS frontends, embedded browsers
- Add a dependency only if it saves real work. Justify each new crate in the PR/summary (purpose, maintenance status, license).

## Architecture rules
- Core logic (minecraft/, accounts/, instances/, mods/, downloads/, storage/) must not import anything from ui/ or egui.
- UI talks to the core through channels or a command/event interface. The UI thread never does I/O, never blocks, never calls `.await` or `block_on`.
- Platform-specific code lives only in system/ behind traits. No Linux assumptions in the Minecraft core.
- Keep Minecraft operations behind internal traits so the underlying implementation can be swapped.
- Small modules. No speculative abstractions. No trait with only one implementation unless it is a platform or provider boundary.

Target layout:

```text
src/
  main.rs, app.rs
  ui/ (theme.rs, icons.rs, sidebar.rs, dashboard.rs, instances.rs, accounts.rs, downloads.rs,
       settings.rs, mod_browser.rs, instance_editor.rs, diagnostics.rs, components/)
  minecraft/ (versions, metadata, installer, launcher, java, loaders, assets, libraries)
  accounts/ (microsoft, offline, token_storage)
  instances/ (manager, configuration, isolation)
  mods/ (modrinth, curseforge, dependencies, installer)
  downloads/ (manager, queue, progress)
  storage/ (database, configuration)
  system/ (platform, notifications, paths)
  diagnostics/ (logs, crash_reports)
```

## Honesty rules
- No fake functionality. No placeholder button that pretends to work. If a feature is not built, hide it or show it disabled with a plain "Not implemented yet" tooltip.
- No simulated downloads, fake statistics, hardcoded example accounts, or invented crash explanations.
- Do not invent API endpoints, crate APIs, or file formats. Verify against official docs or crate source before using them. If you cannot verify something, say so in your summary and leave a `TODO(verify)` comment.
- Never claim performance numbers you did not measure.
- Never silently swallow errors. Surface them in the UI and in logs.
- No `unwrap()` or `expect()` on user-facing paths. Use `thiserror` for library-style errors, `anyhow` only at the application edge.

## Security rules
- No telemetry, analytics, ads, or mandatory account. No hidden network requests: every outbound host must be documented in docs/network.md.
- Never store or request Microsoft passwords. No hardcoded secrets or client secrets. Refresh tokens go in the OS credential store via keyring.
- Verify download hashes (SHA-1/SHA-256/SHA-512 as provided by the source). Download to a temp file, verify, then atomically rename. Never leave partial files in install directories.
- Treat mods, modpacks, and archives as untrusted. Protect against zip path traversal (zip-slip) and zip bombs (size limits). Never execute downloaded files.
- Build the JVM command with `std::process::Command` and separate args. Never use a shell.
- Confirm all destructive actions (delete instance, remove mod, reset settings).
- Offline profiles are clearly labeled "Offline" everywhere and never presented as authenticated accounts.
- Never distribute Minecraft game files. Download from Mojang's official metadata only.

## UI design system
- Palette in ui/theme.rs only: bg #F0F1F5, bg_alt #E6E7ED, surface #FFFFFF, surface_hover #F5F6F8, border #D8D9E0, text #111111, text_dim #5A5F6B, text_faint #8A8F9A, accent #6B7280 neutral grey by default (PLAY, selected nav, focus, progress, links only; users may switch to a colour preset), success #5E9A6B, error #B5524A, warning #B38A3E.
- Corner radius 4 px controls, 6 px panels; spacing grid 4, 8, 12, 16, 24, 32. No pills, shadows, gradients, glow, glassmorphism. A translucent window mode is allowed (opt-in setting); blur is compositor-dependent and cannot be forced by the app. Lists/tables with dividers preferred.
- Body 13 px, secondary 12 px, section title 15 px semibold, page title 20 px semibold; max three sizes per screen.
- Embed Inter and JetBrains Mono (logs/paths only). Set through egui FontDefinitions.
- One Lucide-style line icon set with 1.5 px stroke; no emoji.
- SVG app mark: pixel-art black cat silhouette on a white square; no pharaohs, pyramids, scarabs, ankhs, hieroglyph borders or gradients.
- Hover/focus changes background or border only; focus ring 1 px accent. Animations off except 120 ms hover/progress; honor reduce motion.
- Empty states: one short sentence and one real action. Copy plain and specific. Errors explain actual failure and available action.
- 220 px sidebar with wordmark/nav/account block, collapsing to an icon rail in narrow windows. 28 px text-only status bar with selected instance, launch state, active downloads and latest error.
- Support windows down to 480x320 and adapt content at 150% and 200% scale.
- For UI changes, run and capture a 1280x800 screenshot per screen and check palette, spacing, clipping, emoji and placeholder text. State explicitly if unavailable.

## Workflow and done
- Work one phase at a time. Before coding a phase, inspect the repo, state a short plan, and list assumptions. Keep `cargo build` green after every phase.
- Commit in small logical steps. Do not refactor unrelated code or rewrite files wholesale for small changes.
- Write meaningful tests for parsing, hashing, path safety, zip extraction, UUID generation, version/loader compatibility, dependency resolution, and command building as those features are implemented. Mock network with recorded fixtures, never live endpoints in tests.
- Do not add tests unless the phase/task calls for verification or a testable feature is being implemented.
- Report `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release`; report launch verification (or display limitation), screenshots and measured performance (or limitation). Never claim commands not run.
- Final format: files changed; architecture decisions; dependencies and rationale; build/run; actual tests; limitations/unverified items; exact next milestone.
- If credentials/approval/decisions block a subtask, document in docs/requirements.md and continue independent work.
