# Network access

The Home page fetches Mojang's official version manifest from `https://piston-meta.mojang.com/mc/game/version_manifest_v2.json`. Metadata contains per-version URLs, which the installer will use in a later implementation. Cargo may contact `crates.io` and its configured registry/mirror at build time.

No game files are currently downloaded. Before enabling installation, document each host present in verified Mojang metadata (including library, asset, and client hosts) and restrict requests to those URLs.
