# Releasing

`.github/workflows/release.yml` builds the installers. Pushing a tag `v<version>` builds every
platform and leaves a **draft** GitHub release with the files and `SHA256SUMS.txt`; nothing is
public until you publish it. *Actions › Release › Run workflow* only builds: the files are the run's
artifacts. (The button appears once the workflow is on the default branch.)

## Steps

1. If `catalog/apps.toml` or an icon changed, sign the app list again on the computer that has the
   key: `python -I catalog/tools/build_catalog.py <catalog-signing-key.pem>`, and once more with
   `--sample` for the tests. A tag build stops when the signed list is older than `apps.toml`.
2. Set the version, `[workspace.package] version` in the root `Cargo.toml`
   (`cargo xtask version set X.Y.Z[-pre]`), and commit. It lives only there.
3. Tag and push: `git tag vX.Y.Z`, then `git push origin vX.Y.Z`. The tag must match the version;
   one with a suffix (`v0.2.0-rc.1`) becomes a pre-release.
4. When the run is done, check the draft under *Releases* and publish it.

## Code signing

Without the secrets below everything still builds, but unsigned, and the release notes say so.
Set them under *Settings › Secrets and variables › Actions* of the repository; never commit them.

**Windows** (`packaging/windows/sign.ps1` signs the three programs and the `.msi`). Either set of
secrets:

| Secret | Content |
|---|---|
| `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET` | An Azure app registration with the role that signs with the certificate profile |
| `AZURE_SIGNING_ENDPOINT` | The account's region address, such as `https://weu.codesigning.azure.net` |
| `AZURE_SIGNING_ACCOUNT`, `AZURE_CERT_PROFILE` | Names of the Azure Artifact Signing (formerly Trusted Signing) account and its public-trust profile |

| Secret | Content |
|---|---|
| `WINDOWS_CERTIFICATE` | A code-signing certificate with its key as a `.pfx` file, base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | Its password |

Certificate authorities now keep new keys on a hardware token or in their cloud, so a new
certificate usually can't be exported as a `.pfx`; use Azure, or adapt `sign.ps1` to the provider's
tool. A self-signed certificate does not help: Windows doesn't trust it on other computers.

**macOS** (needs an Apple Developer Program membership):

| Secret | Content |
|---|---|
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD` | The *Developer ID Application* certificate with its key as a `.p12` file, base64, and its password |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | Apple account, an app-specific password and the team ID, for notarization |

**Linux** packages are not signed; `SHA256SUMS.txt` covers them.

## Files

| Platform | Files |
|---|---|
| Windows | `sciencecraft-launcher-<ver>-windows-{x64,arm64}.msi`, `…-windows-{x64,arm64}-portable.zip` |
| macOS | `sciencecraft-launcher-<ver>-macos-universal.dmg` (Apple silicon and Intel) |
| Linux | `sciencecraft-launcher-<ver>-linux-{x86_64,aarch64}.{AppImage,AppImage.zsync,deb,rpm,tar.gz}` |

Keep the names: the launcher's own update relies on them.

### The launcher's own update

ScienceCraft checks its own releases with the apps' (`self_update.rs`, through craft-libs'
`craft_update`). A release reaches people once it is published and marked latest; a draft does not.

| Installed from | What happens |
|---|---|
| Linux AppImage, deb, rpm, tar.gz | Downloads, checks the SHA-256, replaces itself and restarts. deb and rpm ask for the password. |
| Windows MSI, portable zip | The same, but only when the running copy is code-signed: the new file must carry the same publisher. An unsigned copy shows the update with a Download button. |
| macOS | Shows the update with a Download button. `craft_update` accepts only ArtCraft's Apple team, so ScienceCraft leaves its installer off (`is_self_updating`). |

With "Update automatically" on, a copy that can update itself does so without asking.  The
scripts for FreeBSD, Flatpak and the web build are in `packaging/` but not part of the workflow yet.

Packaging facts the code relies on:

- The Windows MSI is **per-user** (no UAC prompt), by default into
  `%LOCALAPPDATA%\Programs\ScienceCraft\Launcher`. Double-clicked it opens a WixUI setup wizard
  (Welcome; a folder page with a "Create a desktop shortcut" box; Ready; progress; Finish with
  "Launch"), whose art `package.ps1` draws at build time; self-update runs it with `/passive`, no
  wizard. The folder and the shortcut choice are recorded under
  `HKCU\Software\OpenSourceCAD\ScienceCraft` (`InstallDir`,
  `DesktopShortcutChoice`) and reused by the next version, and `self_update.rs` reads `InstallDir`
  to know the running copy came from the MSI. Its shortcuts set AppUserModelID
  `nl.opensourcecad.sciencecraft-launcher`, which toast notifications need. `portable.txt` beside the exe switches on portable mode
  (`ScienceCraftData\` next to the exe).
- The macOS bundle is `ScienceCraft.app` (executable `Contents/MacOS/ScienceCraft`), a
  normal Dock app that can also sit in the menu bar; `LSUIElement` is not set.
- Linux: the tray uses StatusNotifierItem over D-Bus and notifications use
  `org.freedesktop.Notifications`, both in pure Rust (no GTK, appindicator or libdbus).
- Inside the Flatpak launcher (`process::in_sandbox()`), apps normally install as host Flatpaks
  and run through `flatpak-spawn --host`. When the host has no usable Flatpak — none installed,
  or `flatpak-spawn` not allowed — `linux::order_available_kinds` offers the release tarball
  instead: it is unpacked into `<data>/apps/<app>` (`bin/`, `share/`) and run with `HOME` =
  `<data>/apps/<app>/home`, so a Craft App's settings stay in the sandbox. An update swaps
  `bin/` and `share/` and keeps `home/`; removing the app takes those two folders only. Outside
  a sandbox the tarball is not on offer at all.
- `--socket=pulseaudio` in the launcher manifests is for an app running *inside* the sandbox
  (SoundCraft's ALSA reaches the runtime's PulseAudio plugin through it); it also covers the
  microphone, which SoundCraft records through.
- `build.rs` reads `SCIENCECRAFT_LAUNCHER_BUILD_SHA` / `SCIENCECRAFT_LAUNCHER_BUILD_DATE` and, on Windows,
  embeds `assets/app-icon/sciencecraft-launcher.ico`, failing the build when
  `SCIENCECRAFT_LAUNCHER_REQUIRE_WINRES=1` and it can't.

## Signed catalog at build and runtime

For an offline or reproducible build, set `SCIENCECRAFT_CATALOG_DIR` to a pinned snapshot containing
`launcher-catalog.toml`, its detached `.sig`, and the `launcher-app-icons/<id>-<sha256>.png`
files. The build verifies the signature and icon digests. The default network build uses a
verified cache under the Cargo target directory (or `SCIENCECRAFT_CATALOG_CACHE_DIR`).

The signed release catalog supplies stable release and Nightly discovery information. Automated
Nightly installation/update checks intentionally still use the GitHub Nightly verifier, which
validates the platform-specific descriptor and checksums and retains the existing scheduling
and rollback protections. A signed discovery entry alone is not permission to install a Nightly.
