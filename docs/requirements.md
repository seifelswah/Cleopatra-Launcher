# Requirements needing external action

## Microsoft sign-in

Microsoft account sign-in is implemented with the official device-code flow, but it needs a public client application ID registered in Microsoft Entra:

1. Register a public client application in the Microsoft Entra admin center.
2. Enable **Allow public client flows** (device code).
3. Add the Microsoft Graph delegated scope `XboxLive.signin`; `offline_access` is requested automatically.
4. Paste the application (client) ID into **Accounts → Application (client) ID** or Settings.

The client ID is not a secret and is stored in `settings.toml`. No client secret is used or requested. Minecraft Services access is subject to Microsoft/Xbox account eligibility; the launcher verifies entitlements and the Java profile and surfaces errors such as missing Xbox profiles, child-account restrictions and accounts that do not own Java Edition. It never bypasses these checks.

Token storage uses `keyring` with the backend of the host OS: Secret Service/keyutils on Linux, Credential Manager on Windows and Keychain on macOS. If the credential store is unavailable, sign-in reports an error and tokens are not written to disk in plaintext.

## Forge and NeoForge

Automatic installation is implemented. When an instance is created with Forge or NeoForge and installed, `minecraft/loaders` fetches the official installer jar from `maven.minecraftforge.net` or `maven.neoforged.net`, verifies its published SHA-1 when available, runs it with `--installClient` using a detected Java runtime, then adopts the resulting profile and libraries. Existing installations can be imported and adopted without running the installer.

Remaining limitation: the installer needs a Java runtime that can run it, and unusual installer failures are surfaced as the installer's own exit status rather than interpreted. The launcher does not bundle Java.

## Java runtimes

Java is detected from `JAVA_HOME`, `PATH`, SDKMAN, Gradle's JDK cache, `.jdks`, the official Minecraft launcher's `runtime` tree, and the platform JDK locations (`/usr/lib/jvm`, `Program Files` vendors and the Microsoft Store launcher, `/usr/libexec/java_home`, Homebrew, JetBrains JBR). The launcher does not download or manage Java yet. A version whose required Java major is missing cannot be launched; the UI states the requirement.

## Modrinth

No API key or user account is needed. The launcher uses the public v2 API with a descriptive User-Agent, respects HTTP 429 rate limits, and verifies published hashes. Modrinth's terms and project licenses apply to downloaded content.

## CurseForge

Not implemented. CurseForge integration requires an approved third-party API key and acceptance of its API terms; no key is available or included. This is a documented limitation, not a hidden feature.

## Signing and notarization

Windows Authenticode and Apple Developer ID signing/notarization need maintainer credentials and paid programs. Release artifacts are therefore unsigned, and macOS requires the user to approve the app on first launch. The workflows are ready for a signing step once credentials exist.

## Verification environment

Linux is the only platform executed in the development environment. Windows and macOS are compiled by CI but their runtime behavior must be verified by users or maintainers on those systems. High-DPI 150%/200% scaling and the 480×320 minimum window were not fully exercised. See `docs/portability.md` and `docs/visual-qa.md`.
