# Cleopatra Launcher

An open-source Minecraft Java Edition launcher foundation, written in Rust. This Phase 1 build provides the dark desktop shell and persistent settings; Minecraft installation, accounts, instances, mod management and downloads are not implemented yet.

## Build and run

Requires stable Rust and the native graphics/windowing development packages for eframe on your Linux distribution.

```sh
cargo run --release
```

Settings are stored as TOML under the XDG config directory. Daily logs are stored under the XDG data directory. Phase 1 makes no runtime network requests.

## Third-party assets

Inter and JetBrains Mono are embedded under the SIL Open Font License; their license texts are in `assets/fonts/`. The geometric Cleopatra logo is project artwork. Navigation icons are drawn as native line geometry in the Lucide style.
