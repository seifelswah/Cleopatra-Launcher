# Visual QA

The current release launcher was run on the available Wayland desktop. The monitor output is 1024×768, and the app was tiled to about 460×726. The compact icon rail appeared, Mojang versions loaded, and Home controls fit in the narrow window. Temporary captures included the surrounding desktop and were not retained as project screenshots.

The requested 1280×800 screenshots cannot be produced on this output. This run did not inspect the minimum 480×320 window, a larger window, Settings at 150% and 200% scale, or all six pages. A human should verify these layouts on a display that can show them and confirm the sidebar marker transition after enabling animations.

Palette, dark surface layers, the selected navigation marker, embedded wordmark/logo, status bar, and actual Home/Settings content were checked on screen. The full visual QA checklist remains incomplete for the constraints above.

## Instance phase

The Instances and Home pages were captured on the same 1024×768 display, with the window tiled to about 460×726 (compact icon rail). The Instances create form, version list, empty state and disabled Create button fit without clipping; Home showed the "No instance selected" state with its Open Instances action, and the status bar reported Idle. The window was also run for eight seconds at release build with no crash. Not inspected: a populated instance list, delete confirmation, install progress, a launched game, and layouts at 1280×800, 150% and 200% scale.

## Instance, account, Modrinth and settings phase

The release binary was started on the available 1024×768 Wayland desktop and remained running for ten seconds without panicking; the compositor reported a visible, mapped `Cleopatra Launcher` window. A screen capture was attempted, but the desktop already had a fullscreen Minecraft window, so the capture showed the game rather than the launcher. The launcher window was therefore confirmed to start and map, but this phase did **not** capture or visually inspect the new Home, Instances, Modrinth, Accounts, Downloads and Settings layouts, the instance detail tabs, images, modals or 150%/200% scale. Interactive click-through of create → install → content install → PLAY was also not automated because no input-injection tool is available. A human should verify these on a display large enough for 1280×800.

The live checks that were run (outside the committed test suite, then removed) covered Fabric and Quilt loader profile/library installation, Modrinth search, plan, verified download, manifest listing, update check, disable and removal for a Fabric mod, a resource pack and a shader, plus a read/write/delete probe of the OS keyring. Microsoft sign-in itself was not exercised because it requires a registered public client ID and a real account.

## Icon, accent and server-join phase

The app icon was replaced with a new dark-tile violet-arc monogram (`assets/logo.svg`, `assets/icon-256.png`) and installed into the hicolor icon theme; the window sets `StartupWMClass=cleopatra-launcher` and embeds the PNG as its window icon. The accent was migrated from orange `#C87943` to violet `#7A5AF8`, with six deep swatches (Violet, Indigo, Teal, Emerald, Rose, Amber) offered as square 20×20 presets in Settings. A per-instance "Join a server on launch" field was added, appending `--quickPlayMultiplayer host:port` on 1.20+ and `--server`/`--port` on 1.19.4 and older; the Home page shows the join target and clarifies that offline accounts can only join offline-mode servers.

None of these were visually inspected in this run: the new icon in the OS launcher/taskbar, the violet palette and accent presets in Settings, the server field in the instance detail, or the Home join-target line. The e4mc "restart the launcher" refusal is vanilla online-mode session checking and is not fixable in the launcher; the host must enable offline mode (e4all, Lan Server Properties, EasyLAN, Custom LAN, or hosting from an offline account). Offline launch args (`--accessToken 0`, `--userType legacy`, offline UUID) remain unchanged and are covered by `cargo test`.
