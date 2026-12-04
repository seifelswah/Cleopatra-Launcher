# Visual QA

## Cross-platform presentation pass

The release binary was run on the available Wayland session using a 1920×1080 headless output, with a temporary settings directory so the maintainer's own configuration was not modified. The captures are the real application, not mockups: Home, Instances, Modrinth, Accounts and Settings, each captured in both the light and the dark palette. The instance, offline profile and installed mods shown come from an actual existing installation on this machine.

What was checked on screen:

- Light palette: `#F0F1F5` background, white surfaces, 4 px controls, 6 px panels.
- Dark palette: neutral near-black background, raised surfaces, the same control and panel geometry.
- The accent is the default neutral grey `#6B7280`: Play, selected navigation, progress bars and links are grey, and the 2 px rule under each page title is the faint text grey so it never competes with controls.
- Sidebar stays 220 px with the wordmark and account block; the selected item uses the neutral grey accent.
- Home: offline profile labelled **Offline**, Play / Verify / Instance settings actions, memory summary and the status bar.
- Instances: create form, import form, instance row, install state and the Overview/Mods/Resource Packs/Shaders/Settings/Game Files tabs.
- Modrinth: tabs, search/filter row, real project icons and download counts, installed-content list with real filenames.
- Settings: appearance (light selected, accent swatches), memory defaults and detected system memory, Microsoft client ID, detected Java runtimes, download concurrency.
- Accounts: Microsoft sign-in section with its real "client ID required" message, offline profile creation, saved accounts.
- No emoji, placeholder text or fabricated statistics are visible.

Palette, spacing and clipping were inspected at 1920×1080 at a 120% UI scale in both palettes. Not verified: the 480×320 minimum window, the compact icon rail at a narrow width, reverse-tab focus order and reduced-motion behavior. A previous run confirmed the compact icon rail on a 1024×768 display.

## Capture method and limitations

`grim` captured a Hyprland headless output; the window was fullscreened on that output. The application UI was not edited, cropped or retouched. The only preparation was selecting navigation pages and parking the mouse pointer outside the captured output.

Windows and macOS were not run visually. Their window chrome, bundle icon, installer pages and Retina behavior remain unverified until someone runs them.

## Earlier phases

- A 1024×768 run confirmed the compact icon rail, version list loading and Home controls at a narrow window.
- A previous capture attempt was blocked by a fullscreen game and produced no usable screenshot; it is superseded by this pass.
- The visual QA checklist for 150%/200% scale and click-through of create → install → PLAY remains open.
