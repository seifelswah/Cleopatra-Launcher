# Requirements needing external action

## Microsoft sign-in

Microsoft account sign-in is implemented with the official device-code flow, but it needs a public client application ID registered in Microsoft Entra:

1. Register a public client application in the Microsoft Entra admin center.
2. Enable **Allow public client flows** (device code).
3. Add the Microsoft Graph delegated scope `XboxLive.signin` and `offline_access` is requested automatically.
4. Paste the application (client) ID into **Accounts → Application (client) ID** (or Settings).

The client ID is not a secret and is stored in `settings.toml`. No client secret is used or requested. Minecraft Services access is subject to Microsoft/Xbox account eligibility; the launcher verifies entitlements and the Java profile and surfaces errors such as missing Xbox profiles, child-account restrictions and accounts that do not own Java Edition. It never bypasses these checks.

Token storage uses `keyring`. On Linux this requires an unlocked Secret Service session (GNOME Keyring/KDE Wallet) or the keyutils fallback; if the credential store is unavailable, sign-in reports an error and tokens are not written to disk in plaintext. On macOS the Keychain is used, and on Windows Credential Manager.

## Forge and NeoForge

Automatic execution of the Forge/NeoForge installer is not implemented. Existing Forge/NeoForge installations can be imported and launched: Cleopatra finds the installed loader profile, verifies or downloads its missing libraries, merges it with the official vanilla metadata, and launches it. Creating a Forge/NeoForge instance from scratch is intentionally not offered (the UI explains this) rather than silently producing a non-modded instance.

## Modrinth

No API key or user account is needed. The launcher uses the public v2 API with a descriptive User-Agent, respects HTTP 429 rate limits, and verifies published hashes. Modrinth's terms and project licenses apply to downloaded content.

## CurseForge

Not implemented. CurseForge integration would require an approved third-party API key and acceptance of its API terms; no key is available or included.

## Visual QA

The available display is 1024×768, so the 1280×800 screenshots and 150%/200% scale checks requested by the design checklist remain unverified. Interactive click-through automation also depends on a working input-injection daemon that is not available in this environment.
