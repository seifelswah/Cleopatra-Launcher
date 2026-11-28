# Phase 1 research

Checked 2026-11-28. Cargo registry lookup was blocked by DNS, so release dates and a complete crates.io inventory could not be independently verified. The referenced projects have materially different scopes:

| Candidate | Verified surface and limits | Recommendation |
|---|---|---|
| Modrinth Daedalus | Its project README describes a metadata query/generation service, currently work in progress; it says full Forge/Fabric artifact reposting is planned and launcher documentation is future work. Repository advertises MIT. It is not a client-side install/launch library. No Quilt/NeoForge support or async client API verified. | Do not use as launcher core. |
| `lyceris` 1.1.3 | docs.rs lists metadata/version structures, downloads, install, launch, config and auth modules. Crate API is visible, but compatibility, async behavior, maintenance/release date, and support for the requested loader set were not verified from accessible source. | Reassess after source/license review; do not adopt on this evidence. |
| `mc-launcher-core` 0.1.2 | docs.rs describes vanilla/Fabric/Quilt/Forge/NeoForge profile install, libraries/assets/natives, command building and offline/Microsoft account helpers. It says Java runtime management is not part of its new facade. Async behavior, maturity and license were not verified here. | Strongest candidate to evaluate in a later engine phase, behind internal traits; do not integrate yet. |

Microsoft sign-in for a desktop public client uses an application (client) ID and browser-based authorization code with PKCE; public clients cannot keep a client secret. The game authentication chain then exchanges Microsoft OAuth credentials for Xbox Live, requests XSTS for the Minecraft relying party, and calls Minecraft Services for entitlement/profile. Minecraft Java Services app-ID access/approval is not established by the official Microsoft public-client documentation reviewed here; treat allow-list approval as an external requirement and confirm with Microsoft/Xbox developer support before claiming production access. Child-account restrictions and ownership entitlement failures must be surfaced from returned errors.

Linux notes: `keyring` behavior depends on the Secret Service backend and a running unlocked GNOME Keyring/KDE Wallet; handle unavailable service without storing tokens insecurely. eframe's wgpu/glow backends run through the selected Wayland or X11 backend and GPU drivers, so test both where available. `rfd` file dialogs depend on platform portal/native dialog support, especially the XDG desktop portal on Wayland. Java discovery must consider `JAVA_HOME`, `PATH`, `/usr/lib/jvm`, SDKMAN and user-managed JDK locations without assuming a distro. `directories` resolves XDG config/data/state locations with platform fallbacks.

CurseForge access uses its documented API and requires an individually issued API key after a developer application and acceptance of the third-party API terms; approval is reviewed by Overwolf. No key is included in the launcher.

## Sources

- [Daedalus repository README](https://github.com/modrinth/daedalus)
- [`lyceris` docs.rs API](https://docs.rs/lyceris/1.1.3/lyceris/)
- [`mc-launcher-core` docs.rs API](https://docs.rs/mc-launcher-core/0.1.2/mc_launcher_core/)
- [Microsoft public and confidential client applications](https://learn.microsoft.com/en-us/entra/identity-platform/msal-client-applications)
- [Microsoft identity platform authentication flows](https://learn.microsoft.com/en-us/entra/identity-platform/authentication-flows-app-scenarios)
- [Microsoft Xbox services authentication](https://learn.microsoft.com/en-us/gaming/gdk/docs/services/fundamentals/s2s-auth-calls/service-authentication/live-xbox-live-authentication)
- [CurseForge API key application process](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key)
- [CurseForge API terms](https://support.curseforge.com/support/solutions/articles/9000207405-curseforge-3rd-party-api-terms-and-conditions)
