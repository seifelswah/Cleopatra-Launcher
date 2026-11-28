# Network access

The Home page fetches Mojang's official version manifest from `https://piston-meta.mojang.com/mc/game/version_manifest_v2.json`. The installer follows URLs in the official manifest and version metadata, checks that requested and redirected hosts are on this list, and uses HTTPS only:

- `piston-meta.mojang.com` — version manifest and version metadata.
- `piston-data.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com` — version client jars and logging configuration files listed in metadata.
- `libraries.minecraft.net` — library jars listed in version metadata.
- `resources.download.minecraft.net` — asset objects addressed by hashes in the official asset index.

No telemetry or other runtime requests are made. Cargo may contact `crates.io` and its configured registry/mirror at build time.
