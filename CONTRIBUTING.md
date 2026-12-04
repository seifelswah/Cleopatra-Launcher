# Contributing to Cleopatra Launcher

Thanks for helping. This project is a Rust desktop launcher, not a web app, and it has a few rules that keep it that way.

## Before you start

- Read [`AGENTS.md`](AGENTS.md) for the product, UI and security rules. It is the source of truth for scope.
- Read [`docs/architecture.md`](docs/architecture.md) and [`docs/portability.md`](docs/portability.md).
- For a larger change, open an issue first so the approach can be agreed before code is written.

## Set up

```sh
git clone https://github.com/seifelswah/Cleopatra-Launcher.git
cd Cleopatra-Launcher
cargo build
cargo run
```

Linux needs the windowing/GL development packages listed in the README. Windows uses the MSVC toolchain. macOS needs the Xcode command line tools.

## Checks

Run these before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

CI runs the same checks on Linux, Windows and macOS. Fix warnings instead of allowing them.

## Code rules

- `minecraft/`, `accounts/`, `instances/`, `mods/`, `storage/` and `system/` must not depend on `ui/` or egui.
- The UI thread must not block or do I/O. Add a `Command` and an `Event` instead.
- Platform-specific code belongs in `src/system/{linux,windows,macos}.rs` behind the shared API in `src/system/mod.rs`.
- Use `std::process::Command` with separate arguments. Never build a shell command line.
- Do not add placeholder UI. If something is not implemented, hide it or disable it with a "Not implemented yet" tooltip.
- Never invent crate APIs, endpoints or file formats. Verify against documentation or source and leave `TODO(verify)` if you cannot.
- Add a dependency only when it removes real work, and say why in the pull request (purpose, maintenance, license). Prefer the platform APIs already used.
- Errors are surfaced, not swallowed. No `unwrap()`/`expect()` on user-facing paths.

## Tests

- Parsing, hashing, path safety, zip extraction, UUIDs, compatibility and command building need unit tests.
- Mock network access with recorded fixtures; never call live endpoints in tests.
- A bug fix should come with a regression test where the logic is testable.

## Screenshots and visual changes

- The palette, spacing, typography and motion rules in `AGENTS.md` are not suggestions.
- For a UI change, capture the real application at a desktop size; do not mock images, add fake data or edit the UI in an image editor. Screenshots in this repository are generated from a release build.
- Report what you could not inspect (for example, 150% scaling) instead of claiming it was verified.

## Commits and pull requests

- Small, logical commits with an imperative subject line.
- One topic per pull request; do not refactor unrelated files.
- Describe what changed, why, which checks you ran, and what remains unverified.
- Do not commit tokens, client secrets, API keys, personal paths or large generated binaries.

## Security

- Report vulnerabilities privately to the maintainers rather than in a public issue.
- Keep the documented network host list in `docs/network.md` current whenever you add a request.
- Treat downloaded mods and archives as untrusted: preserve zip-slip and size limits.
