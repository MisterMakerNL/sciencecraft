# Attribution

Every non-code asset in this repository, with its author, source and license. ArtCraft
Launcher's own code and original assets are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)). When you add an asset, add a row here
in the same change; third-party assets must be permissively licensed and keep their license file
next to them.

## Bundled in the app

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icon/` (all files) | ScienceCraft app icon: the ScienceCraft logo | OpenSourceCAD | Written by `cargo xtask logo` from `docs/brand/sciencecraft-logo-source.png` | OpenSourceCAD's logo, see [`docs/brand/README.md`](docs/brand/README.md) |
| `packaging/macos/dmg/README.md` | Notes on the plain DMG window | ArtCraft Launcher contributors | Original work; the ArtCraft background was removed | MIT OR Apache-2.0 |
| `assets/social/linkedin.svg` | LinkedIn logo, linking to ArtCraft's company page | Fonticons, Inc. ([Font Awesome Free](https://fontawesome.com) 6.7.2) | Font Awesome Free `svgs/brands/linkedin.svg`; white fill and a square view box, see [`assets/social/README.md`](assets/social/README.md) | CC BY 4.0. The logo is a trademark of LinkedIn Corporation. |
| `assets/social/x.svg`, `youtube.svg`, `tiktok.svg`, `instagram.svg`, `discord.svg` | X, YouTube, TikTok, Instagram and Discord logos, linking to ArtCraft's accounts | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons, `fill` set to white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0. The logos are trademarks of X Corp., Google LLC, TikTok / ByteDance, Meta Platforms, Inc. and Discord Inc. |
| `assets/social/github.svg`, `assets/social/globe.svg` | GitHub logo (linking to ArtCraft's GitHub) and a globe (linking to ArtCraft's website) | [Simple Icons](https://simpleicons.org/) contributors; [Lucide](https://lucide.dev) contributors | Simple Icons `github.svg` and Lucide `globe.svg` (lucide-static 0.468.0), white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0 (GitHub logo; a trademark of GitHub, Inc.); ISC (globe) |
| `assets/ui-icons/settings.svg`, `assets/ui-icons/bell.svg` | Settings gear and announcements bell in the window header | [Lucide](https://lucide.dev) contributors (portions from Feather, Cole Bemis) | Lucide `settings.svg` and `bell.svg` (lucide-static 0.468.0), white for tinting; see [`assets/ui-icons/README.md`](assets/ui-icons/README.md) | ISC (portions MIT) |
| `assets/ui-icons/arrow-right.svg`, `assets/ui-icons/arrow-up.svg`, `assets/ui-icons/arrow-up-right.svg`, `assets/ui-icons/boxes.svg`, `assets/ui-icons/check.svg`, `assets/ui-icons/chevron-down.svg`, `assets/ui-icons/download.svg`, `assets/ui-icons/ellipsis.svg`, `assets/ui-icons/grid-3x3.svg`, `assets/ui-icons/layout-grid.svg`, `assets/ui-icons/list.svg`, `assets/ui-icons/minus.svg`, `assets/ui-icons/paintbrush.svg`, `assets/ui-icons/palette.svg`, `assets/ui-icons/plus.svg`, `assets/ui-icons/puzzle.svg`, `assets/ui-icons/refresh-cw.svg`, `assets/ui-icons/search.svg`, `assets/ui-icons/sliders.svg`, `assets/ui-icons/sliders-horizontal.svg`, `assets/ui-icons/square.svg`, `assets/ui-icons/star.svg`, `assets/ui-icons/x.svg` | Launcher interface glyphs, normalized to 1.75 px compound strokes | Lucide contributors | [Lucide 0.468.0](https://github.com/lucide-icons/lucide/tree/f12b0de177fbc2a6795e99be065887e72b237123/icons) | ISC |
| `assets/ui-icons/apple.svg`, `windows.svg`, `linux.svg`, `freebsd.svg` | Supported platforms in app details | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons 11.10.0, white for tinting; see [`assets/ui-icons/README.md`](assets/ui-icons/README.md) | CC0 1.0. Platform marks belong to their respective owners. |
| `docs/screenshots/artcraft-launcher-design-grid-dark.png`, `artcraft-launcher-design-list-light.png` | Design mock-ups of ArtCraft Launcher (dark grid and light list views), used in the README | ArtCraft Team | Golden renders `01_home_medium_dark.png` and `04_home_list_light.png` from the ArtCraft Launcher Design System v1.0, exported from FigCraft | MIT OR Apache-2.0 for the mock-up itself; the ArtCraft logo in it stays an ArtCraft trademark ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)) and the app icons in it keep their own licenses (above) |
| (not bundled) the pictures on each app's details page | Screenshots of the Craft Apps, fetched when a page is opened and kept in the launcher's cache folder | The apps' contributors | [storytold/craft-launcher-assets](https://github.com/storytold/craft-launcher-assets), pinned to a tag (`SCREENSHOTS_REV` in `crates/core/src/details.rs`); each picture's source and license are listed in that repository's `ATTRIBUTION.md` | Each app's own license for the interface (MIT OR Apache-2.0); the work shown in them is public domain or made in the app, as that file says |
| `assets/fonts/Figtree-Variable.ttf` | Figtree variable (launcher interface) | The Figtree Project Authors | [Google Fonts at 979fa3c](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/figtree) | SIL OFL 1.1, [licence](assets/fonts/OFL-Figtree.txt) |
| `docs/preview-fonts/inter.ttf` | Inter, ASCII specimen for the mock catalog | The Inter Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/inter) | [SIL OFL 1.1](docs/preview-fonts/inter-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/montserrat.ttf` | Montserrat, ASCII specimen for the mock catalog | The Montserrat.Git Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/montserrat) | [SIL OFL 1.1](docs/preview-fonts/montserrat-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/merriweather.ttf` | Merriweather, ASCII specimen for the mock catalog | The Merriweather Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/merriweather) | [SIL OFL 1.1](docs/preview-fonts/merriweather-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/jetbrainsmono.ttf` | JetBrains Mono, ASCII specimen for the mock catalog | The JetBrains Mono Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/jetbrainsmono) | [SIL OFL 1.1](docs/preview-fonts/jetbrainsmono-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/dmsans.ttf` | DM Sans, ASCII specimen for the mock catalog | The DM Sans Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/dmsans) | [SIL OFL 1.1](docs/preview-fonts/dmsans-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/playfairdisplay.ttf` | Playfair Display, ASCII specimen for the mock catalog | The Playfair Display Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/playfairdisplay) | [SIL OFL 1.1](docs/preview-fonts/playfairdisplay-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/lato.ttf` | Lato, ASCII specimen for the mock catalog | tyPoland Lukasz Dziedzic | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/lato) | [SIL OFL 1.1](docs/preview-fonts/lato-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/sourceserif4.ttf` | Source Serif 4, ASCII specimen for the mock catalog | The Source Serif 4 Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/sourceserif4) | [SIL OFL 1.1](docs/preview-fonts/sourceserif4-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/nunitosans.ttf` | Nunito Sans, ASCII specimen for the mock catalog | The Nunito Sans Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/nunitosans) | [SIL OFL 1.1](docs/preview-fonts/nunitosans-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/poppins.ttf` | Poppins, ASCII specimen for the mock catalog | The Poppins Project Authors | [Upstream font](https://github.com/google/fonts/tree/979fa3c1cbe8271f2e435dc57a78d35e46944159/ofl/poppins) | [SIL OFL 1.1](docs/preview-fonts/poppins-OFL.txt), subset and internal family renamed |
| `docs/preview-fonts/liberationmono.ttf` | Liberation Mono, ASCII specimen for the mock catalog | Google Corporation and Red Hat, Inc. | [Upstream font](https://github.com/liberationfonts/liberation-fonts) | [SIL OFL 1.1](docs/preview-fonts/liberationmono-OFL.txt), subset and internal family renamed |
| `assets/fonts/Inter-Variable.ttf` | Inter 4.001, variable (body text) | The Inter Project Authors (Rasmus Andersson) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/inter> (`Inter[opsz,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) |
| `assets/fonts/Archivo-Variable.ttf` | Archivo 2.001, variable (headings and app names) | The Archivo Project Authors (Omnibus-Type) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/archivo> (`Archivo[wdth,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Archivo.txt`](assets/fonts/OFL-Archivo.txt) |
| `assets/fonts/GeistMono-Variable.ttf` | Geist Mono 1.701, variable (labels and buttons) | The Geist Project Authors (Vercel) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/geistmono> (`GeistMono[wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-GeistMono.txt`](assets/fonts/OFL-GeistMono.txt) |
| (dependency) `epaint_default_fonts/fonts/NotoEmoji-Regular.ttf` | Noto Emoji Regular, monochrome emoji fallback for arbitrary release-note, feed and alert text | The Noto Project Authors (Google) | Bundled transitively by `egui 0.37`'s `monochrome_emoji_fonts` feature from `epaint_default_fonts`; <https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts> | SIL OFL 1.1, `epaint_default_fonts/fonts/OFL.txt`; see also the dependency `README` and egui `README.md` |
| (dependency) `epaint_default_fonts/fonts/emoji-icon-font.ttf` | emoji-icon-font, monochrome symbol/emoji fallback | John Slegers | Bundled transitively by `egui 0.37`'s `monochrome_emoji_fonts` feature from `epaint_default_fonts`; <https://github.com/jslegers/emoji-icon-font> | MIT, Copyright (c) 2014 John Slegers, `epaint_default_fonts/fonts/emoji-icon-font-mit-license.txt` |
| (dependency) `epaint_default_fonts/fonts/egui-icons.ttf` | egui-icons, five-glyph subset of emoji-icon-font | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts); included by default_fonts independently of monochrome_emoji_fonts | MIT, Copyright (c) 2014 John Slegers; full upstream text in `NOTICE` |
| (dependency) `epaint_default_fonts/fonts/Ubuntu-Light.ttf` | Ubuntu Light, default font fallback | Canonical Ltd. | [Pinned egui source](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | Ubuntu Font Licence 1.0; full upstream text and copyright in `NOTICE` |
| (dependency) `epaint_default_fonts/fonts/Hack-Regular.ttf` | Hack Regular, default monospace fallback | Source Foundry Authors; Bitstream Inc.; DejaVu contributors | [Pinned egui source](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | MIT and Bitstream Vera License; DejaVu work public domain; full upstream notices in `NOTICE` |

### Craft App Suite icons

The launcher shows each Craft app with that app's own icon. They are copied unmodified from each
app's repository; their designs belong to the ArtCraft Team and each app's contributors and are
licensed like those apps. Refresh them from the source path, never redraw them.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/nightly-icons/sciencecraft-launcher.png` | ScienceCraft Pre-Release icon: the logo | OpenSourceCAD | Written by `cargo xtask logo` | OpenSourceCAD's logo, see [`docs/brand/README.md`](docs/brand/README.md) |

## Documentation and README

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/brand/` (images) | ScienceCraft logo: the source picture, the header mark and the tray icons | OpenSourceCAD | Supplied by OpenSourceCAD, cropped square; sizes and the menu-bar template written by `cargo xtask logo` | OpenSourceCAD's logo, see [`docs/brand/README.md`](docs/brand/README.md) |
| README app icons (linked, not copied) | Each Craft app's 64 px icon | ArtCraft Team and each app's contributors | `raw.githubusercontent.com/storytold/<app>/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.<app>.png` | MIT OR Apache-2.0 (each app's license) |

## Hosted catalog verification

| Path                                                 | Title                                     | Author        | Source                                               | License           |
| ---------------------------------------------------- | ----------------------------------------- | ------------- | ---------------------------------------------------- | ----------------- |
| `crates/core/assets/launcher-catalog-public-key.pem` | Launcher catalog Ed25519 verification key | ArtCraft Team | Maintainer-supplied website catalog signing keypair  | MIT OR Apache-2.0 |
| `crates/core/catalog.toml`                           | Bundled launcher catalog                  | ArtCraft Team | `storytold/artcraft-services` PR #205                | MIT OR Apache-2.0 |
| `crates/core/tests/fixtures/hosted-catalog.toml.sig` | Detached catalog signature test fixture   | ArtCraft Team | Signature of the bundled catalog with its pinned key | MIT OR Apache-2.0 |

## Linux release signing key

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `crates/native/assets/linux-release-signing-key.asc` | ArtCraft Linux Release Signing Key (public part only; primary 2B76741B414AAD6CD33E631213A005C0B9D7C3ED) | ArtCraft Team | Handed over by Infra, who hold the key, on 2026-11-23; independently the `GPGKey` of getartcraft.com's artcraft-oci.flatpakrepo (the copy published with PhotoCraft releases is vouched for only by its own signature) | MIT OR Apache-2.0 |
| `crates/native/tests/fixtures/linux-release-signed/SHA256SUMS.txt`, `SHA256SUMS.txt.asc` | Real signed release file and its detached signature, test fixture | ArtCraft Team and PhotoCraft contributors | Exact `SHA256SUMS.txt` and `SHA256SUMS.txt.asc` of the PhotoCraft v0.23.1 release, signed by the key above in the stable release workflow | MIT OR Apache-2.0 (PhotoCraft's license) |

## External native signing test fixture (not bundled)

| Manifest | Title | Author | Source and version | License and acquisition |
|---|---|---|---|---|
| `crates/native/tests/fixtures/windows-signed-reference.json` | Signed `pwsh.exe` read-only native-verification reference | Microsoft Corporation | Official PowerShell v7.7.0 `PowerShell-7.7.0-win-x64.zip`, exact URL/archive and root-entry hashes in the manifest | MIT, upstream versioned `LICENSE.txt`; provision externally from the original release, hash before extraction, keep upstream notices alongside it. No binary is vendored, executed, bundled or installed by the test. |

## Reviewed Nightly supply table (not bundled)

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `crates/native/tests/fixtures/nightly-apps.json` | Nightly app registry table (`craft-nightly-registry/v1`): each app's targets, asset patterns, isolation identities and entrypoints | ArtCraft Team | [`storytold/craft-common-actions`](https://github.com/storytold/craft-common-actions) `nightly-apps.json` at commit `2b4eb3d9` (registry win/mac targets), copied verbatim (`crates/native/src/nightly_profile.rs` holds the hand-reviewed copy that actually admits downloads) | MIT OR Apache-2.0 |

## Native filesystem dependency

| Dependency | Author | Source and version | License |
|---|---|---|---|
| `rustix` | The rustix project developers | <https://github.com/bytecodealliance/rustix>, 1.1.5 (already locked; now directly used for Nightly held-directory operations) | MIT, selected from upstream's offered license alternatives; permission notice in `NOTICE` |

The design review fixture in `docs/mock-state.json` comes from the ArtCraft Launcher Design System v1.0 engineering handoff, `spec/mock-state.json` (ArtCraft, 2 December 2026).

## Tabler pin in the native glyph renderer

| Path | Title | Author | Source | Licence |
|---|---|---|---|---|
| `crates/ui-egui/src/widgets.rs`, `glyph_shapes` | Tabler outline pin, converted to native line geometry with round caps and joins | Paweł Kuna | Shared `craft-ui-contract/icons/tabler/pin.svg` at craft-libs `de994d8ddfbd4cb78a1b05d690bd86e41c680ca4`; Tabler v3.50.0, commit `6904efd245391ad396df17654738f52f6da8c40e`, `icons/outline/pin.svg` | MIT; license file beside it, [`crates/ui-egui/src/LICENSE-tabler-icons.txt`](crates/ui-egui/src/LICENSE-tabler-icons.txt), and in `NOTICE` |
