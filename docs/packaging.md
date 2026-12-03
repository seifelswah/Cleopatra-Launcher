# Packaging and distribution

Cleopatra is a Rust/egui desktop application. It ships a single binary plus a
`.desktop` entry and a 256x256 icon. Packaging metadata lives under `packaging/`.

## What this repository provides

- `.github/workflows/ci.yml` — format, clippy, tests and release build on every push/PR.
- `.github/workflows/release.yml` — on a `v*` tag, builds `x86_64` and `aarch64`
  tarballs, a `.deb`, and publishes a GitHub Release with checksums.
- `packaging/cleopatra-launcher.desktop` — freedesktop entry.
- `packaging/cleopatra-launcher.metainfo.xml` — AppStream metadata.
- `packaging/aur/PKGBUILD` — Arch/AUR source build.
- `packaging/flatpak/...yml` — Flatpak manifest (Flathub submission).
- `packaging/build-appimage.sh` — local AppImage build via linuxdeploy.
- Cargo metadata for `cargo-deb` and `cargo-generate-rpm`.

## Uploading to GitHub

No GitHub remote is configured in this checkout and no credentials are available
here, so pushing must be done by the maintainer:

```sh
git remote add origin git@github.com:<owner>/cleopatra-launcher.git
git push -u origin main
git push origin --tags
```

Create the repository on GitHub first (empty, no README/license, to avoid conflicts),
then push. Tag a release with `git tag v0.1.0 && git push origin v0.1.0` to trigger
the release workflow.

## Per-distribution status

Getting into an official distribution repository requires a maintainer in that
distribution to review and accept the package; this repository cannot submit on
its own. The steps below are what a maintainer (or the project owner) follows.

- **Arch Linux (AUR)**: submit `packaging/aur/PKGBUILD` to the AUR. Binary
  package (`cleopatra-launcher-bin`) can reuse the GitHub Release tarball.
  Official `[community]`/`[extra]` inclusion requires a Trusted User sponsor.
- **Debian/Ubuntu**: the `.deb` produced by `cargo deb` is suitable for a PPA
  or for submission to Debian (needs a Debian Developer sponsor and ITP bug).
- **Fedora**: build an RPM via `cargo generate-rpm` or a spec file and submit
  to Fedora's package review process (needs a Fedora packager sponsor).
- **openSUSE**: submit to OBS (Open Build Service) using the spec/RPM.
- **Flathub**: submit the manifest under `packaging/flatpak/` as a new Flathub
  app; Flathub reviewers handle the build. Network access is required at runtime
  (Minecraft downloads), which is declared in `finish-args`.
- **AppImage**: publish the AppImage produced by `packaging/build-appimage.sh`
  on GitHub Releases; no central store, but AppImageHub listing is optional.
- **Snap**: not provided. Snap packaging would need a `snapcraft.yaml` and
  confinement review; deferred because the launcher needs broad filesystem
  access for instance directories. TODO(verify): snap confinement feasibility.
- **Nix**: not provided. A `default.nix`/flake could be added; deferred.
  TODO(verify): nix packaging.

## Runtime dependencies

The binary needs a working OpenGL/Vulkan-capable graphics stack and, at runtime,
a Java runtime for Minecraft (detected/managed by the launcher). Secret Service
(GNOME Keyring/KDE Wallet) is required for Microsoft token storage.

## Limitations

- No live verification of packaging in this environment; CI is the verification
  path. AppImage/Flatpak/Snap submissions are manual and depend on external
  review.
- aarch64 builds are cross-compiled in CI and are not tested on hardware here.
- The release workflow's `.cargo/config.toml` is generated at build time for
  cross-compilation and is not committed.
