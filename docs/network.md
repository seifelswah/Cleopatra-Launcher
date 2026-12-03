# Network access

Cleopatra makes only the requests required by the action the user starts. There is no telemetry, analytics, advertising, account requirement (offline profiles work) or hidden background upload/download. Every request uses HTTPS and is checked against the host lists below, including redirects.

## Mojang

- `piston-meta.mojang.com` — version manifest and version metadata.
- `piston-data.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com` — client jars and logging configuration listed in metadata.
- `libraries.minecraft.net` — library jars listed in version metadata.
- `resources.download.minecraft.net` — asset objects addressed by hashes in the official asset index.

Game files are only downloaded from these official metadata URLs. The launcher never redistributes Minecraft files.

## Mod loaders

- `meta.fabricmc.net` — Fabric loader version list and profile metadata.
- `maven.fabricmc.net` — Fabric loader, intermediary and Mixin libraries.
- `meta.quiltmc.org` — Quilt loader version list and profile metadata.
- `maven.quiltmc.org` — Quilt loader libraries.
- `maven.minecraftforge.net` — Forge version metadata (maven-metadata.xml), installer jar and library URLs (only missing libraries are fetched).
- `maven.neoforged.net` — NeoForge version metadata (maven-metadata.xml), installer jar and library URLs (only missing libraries are fetched).

Forge/NeoForge installers are downloaded and executed (with `--installClient`) only when the user creates a Forge/NeoForge instance. The installer runs with the user's Java runtime and writes into the instance's game directory.

## Modrinth

- `api.modrinth.com` — search, project and version metadata.
- `cdn.modrinth.com`, `cdn-raw.modrinth.com` — project icons, gallery images and content files.

Content downloads verify the published SHA-512 (or SHA-1). The client sends a `CleopatraLauncher/0.1.0` User-Agent and surfaces HTTP 429 rate-limit responses to the user. Modrinth's API terms and rate limits are respected; no Modrinth account is required.

## Microsoft authentication

Only used when the user starts Microsoft sign-in or an authenticated account is used/refreshed:

- `login.microsoftonline.com` — device code and token endpoints for the configured public client application.
- `user.auth.xboxlive.com` — Xbox Live user authentication.
- `xsts.auth.xboxlive.com` — XSTS authorization for Minecraft.
- `api.minecraftservices.com` — Minecraft login, entitlement check and profile.
- `textures.minecraft.net` — the account's Minecraft skin texture for display.

No Microsoft password, client secret, or token is ever sent anywhere except these official endpoints, written to logs, or stored outside the OS credential store.

## Images

`cdn.modrinth.com`, `cdn-raw.modrinth.com` and `textures.minecraft.net` are also used by the background image loader for project art and skins. Images are capped at 20 MiB.

Cargo may contact `crates.io` and its configured registry/mirror at build time. `xdg-open` (or the platform equivalent) is used only when the user clicks a link or an “open folder” button.
