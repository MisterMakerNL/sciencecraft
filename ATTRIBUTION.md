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
| `crates/core/assets/added-app.png` | The icon of an app the person added to the list | ScienceCraft contributors | Drawn for this repository: a window outline with a plus sign | MIT OR Apache-2.0 |
| `assets/social/linkedin.svg` | LinkedIn logo, linking to ArtCraft's company page | Fonticons, Inc. ([Font Awesome Free](https://fontawesome.com) 6.7.2) | Font Awesome Free `svgs/brands/linkedin.svg`; white fill and a square view box, see [`assets/social/README.md`](assets/social/README.md) | CC BY 4.0. The logo is a trademark of LinkedIn Corporation. |
| `assets/social/x.svg`, `youtube.svg`, `tiktok.svg`, `instagram.svg`, `discord.svg` | X, YouTube, TikTok, Instagram and Discord logos, linking to ArtCraft's accounts | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons, `fill` set to white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0. The logos are trademarks of X Corp., Google LLC, TikTok / ByteDance, Meta Platforms, Inc. and Discord Inc. |
| `assets/social/github.svg`, `assets/social/globe.svg` | GitHub logo (linking to ArtCraft's GitHub) and a globe (linking to ArtCraft's website) | [Simple Icons](https://simpleicons.org/) contributors; [Lucide](https://lucide.dev) contributors | Simple Icons `github.svg` and Lucide `globe.svg` (lucide-static 0.468.0), white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0 (GitHub logo; a trademark of GitHub, Inc.); ISC (globe) |
| `assets/ui-icons/settings.svg`, `assets/ui-icons/bell.svg` | Settings gear and announcements bell in the window header | [Lucide](https://lucide.dev) contributors (portions from Feather, Cole Bemis) | Lucide `settings.svg` and `bell.svg` (lucide-static 0.468.0), white for tinting; see [`assets/ui-icons/README.md`](assets/ui-icons/README.md) | ISC (portions MIT) |
| `assets/ui-icons/arrow-right.svg`, `assets/ui-icons/arrow-up.svg`, `assets/ui-icons/arrow-up-right.svg`, `assets/ui-icons/boxes.svg`, `assets/ui-icons/check.svg`, `assets/ui-icons/chevron-down.svg`, `assets/ui-icons/download.svg`, `assets/ui-icons/ellipsis.svg`, `assets/ui-icons/grid-3x3.svg`, `assets/ui-icons/layout-grid.svg`, `assets/ui-icons/list.svg`, `assets/ui-icons/minus.svg`, `assets/ui-icons/paintbrush.svg`, `assets/ui-icons/palette.svg`, `assets/ui-icons/plus.svg`, `assets/ui-icons/puzzle.svg`, `assets/ui-icons/refresh-cw.svg`, `assets/ui-icons/search.svg`, `assets/ui-icons/sliders.svg`, `assets/ui-icons/sliders-horizontal.svg`, `assets/ui-icons/square.svg`, `assets/ui-icons/star.svg`, `assets/ui-icons/x.svg` | Launcher interface glyphs, normalized to 1.75 px compound strokes | Lucide contributors | [Lucide 0.468.0](https://github.com/lucide-icons/lucide/tree/f12b0de177fbc2a6795e99be065887e72b237123/icons) | ISC |
| `assets/ui-icons/apple.svg`, `windows.svg`, `linux.svg`, `freebsd.svg` | Supported platforms in app details | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons 11.10.0, white for tinting; see [`assets/ui-icons/README.md`](assets/ui-icons/README.md) | CC0 1.0. Platform marks belong to their respective owners. |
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

### App icons

The launcher shows each app with that app's own icon. Those marked "not shipped" are downloaded from
the app's repository at run time, at the commit and SHA-256 in `catalog/apps.toml`; the file built in
under `catalog/icons/` is a placeholder drawn by `catalog/tools/build_catalog.py`, shown until then.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| (not shipped) | FieldCraft app icon | The FieldCraft contributors | [`tangency-labs/fieldcraft` `assets/app-icon/icon.png`](https://github.com/tangency-labs/fieldcraft/blob/785104db6e478c4f45a80d70ed2d1fcd86f327c5/assets/app-icon/icon.png) at `785104db6e47` | Apache-2.0 |
| (not shipped) | PCBCraft app icon | Tangency Labs and the PCBCraft contributors | [`tangency-labs/pcbcraft` `crates/app/assets/icon/io.tangencylabs.pcbcraft-256.png`](https://github.com/tangency-labs/pcbcraft/blob/07a2f99b871c287f34e44b1c592ef587c4dea348/crates/app/assets/icon/io.tangencylabs.pcbcraft-256.png) at `07a2f99b871c` | MIT OR Apache-2.0 |
| (not shipped) | CamCraft app icon | NeoTech and the CamCraft contributors | [`NeoTech/Camcraft` `assets/logo/icons/camcraft-256.png`](https://github.com/NeoTech/Camcraft/blob/efd1dd5727b47ffd9f96778f5647f065ab914c11/assets/logo/icons/camcraft-256.png) at `efd1dd5727b4` | Apache-2.0 |
| (not shipped) | OrcaSlicer app icon | SoftFever and the OrcaSlicer contributors | [`OrcaSlicer/OrcaSlicer` `resources/images/OrcaSlicer_192px.png`](https://github.com/OrcaSlicer/OrcaSlicer/blob/74449c731fb5ebcbb13dd950aa2016feef83a76c/resources/images/OrcaSlicer_192px.png) at `74449c731fb5` (v2.5.4) | AGPL-3.0 |
| (not shipped) | PrusaSlicer app icon | Prusa Research | [`prusa3d/PrusaSlicer` `resources/icons/PrusaSlicer_192px.png`](https://github.com/prusa3d/PrusaSlicer/blob/9d6d12461f0ac466fa3f923a266a6ba818ef464a/resources/icons/PrusaSlicer_192px.png) at `9d6d12461f0a` (v2.9.8) | AGPL-3.0 |
| (not shipped) | Mitcad app icon | The Mitcad contributors | [`mitcad/Mitcad` `app/branding/png/mitcad-256.png`](https://github.com/mitcad/Mitcad/blob/307d38eee11f0711086ad9b29c4300d4fa1c1531/app/branding/png/mitcad-256.png) at `307d38eee11f` | MIT |
| (not shipped) | InventCraft app icon | Artis-98 and the InventCraft contributors | [`Artis-98/inventcraft` `inventcraft/ui/brand/inventcraft-256.png`](https://github.com/Artis-98/inventcraft/blob/4e02f55521c8ebccb1febabbaffef6fccb7b7624/inventcraft/ui/brand/inventcraft-256.png) at `4e02f55521c8` | MIT |
| (not shipped) | IngeTrazo app icon | IngeLibre and the IngeTrazo contributors | [`ingelibre/ingetrazo` `resources/icons/ingetrazo_256.png`](https://github.com/ingelibre/ingetrazo/blob/fa8f349aab49e116ed7b456d88877bf0cb1831f7/resources/icons/ingetrazo_256.png) at `fa8f349aab49` | GPL-3.0 |
| (not shipped) | BIMCraft app icon | IPedrax and the BIMCraft contributors | [`IPedrax/BIMCraft` `assets/app-icon/bimcraft-256.png`](https://github.com/IPedrax/BIMCraft/blob/77029ecb9920936185e4aba80e11880d421b6b5c/assets/app-icon/bimcraft-256.png) at `77029ecb9920` | MIT OR Apache-2.0 |
| (not shipped) | ConstructCraft app icon | Magnific, from Flaticon | [`francisreboucas/constructcraft` `assets/icons/app-icon-256.png`](https://github.com/francisreboucas/constructcraft/blob/be32616f99ffc28aade0bc05667029f62cfa3563/assets/icons/app-icon-256.png) at `be32616f99ff` (v0.18.1) | Flaticon licence, attribution required (stated in its `assets/icons/FLATICON.txt`), not the app's GPL-3.0-or-later |
| (not shipped) | OpenCADStudio app icon | Hakan Seven and the OpenCADStudio contributors | [`HakanSeven12/OpenCADStudio` `assets/app-icon.png`](https://github.com/HakanSeven12/OpenCADStudio/blob/f55fb35dcdd048701fa4892d52912a452be31842/assets/app-icon.png) at `f55fb35dcdd0` | GPL-3.0 |
| (not shipped) | KiCad app icon | The KiCad developers | [`KiCad/kicad-source-mirror` `resources/linux/icons/hicolor/128x128/apps/kicad.png`](https://github.com/KiCad/kicad-source-mirror/blob/dbb37d93a26b6d60541c95be4c5ef2bf992c1ab3/resources/linux/icons/hicolor/128x128/apps/kicad.png) at `dbb37d93a26b` (10.0.9) | GPL-3.0-or-later |
| (not shipped) | Blender logo, shown only to mark Blender itself | Blender Foundation | [`blender/blender` `release/windows/msix/Assets/Square44x44Logo.targetsize-256.png`](https://github.com/blender/blender/blob/a51f293548adba0dda086f5771401e8d8ab66227/release/windows/msix/Assets/Square44x44Logo.targetsize-256.png) at `a51f293548ad` (v4.2.0), unchanged | Trademark of the Blender Foundation; the launcher downloads it from Blender's repository and ScienceCraft doesn't distribute it |
| (not shipped) | DWSIM app icon | Daniel Medeiros and the DWSIM contributors | [`DanWBR/dwsim11` `packaging/assets/dwsim-256.png`](https://github.com/DanWBR/dwsim11/blob/933713306e8374e68860dec32e16bcc72e1c9eae/packaging/assets/dwsim-256.png) at `933713306e83` (v11.1.0) | GPL-3.0 |
| (not shipped) | LabCraft app icon | The LabCraft authors | [`corail-labs/labcraft` `assets/brand/labcraft-256.png`](https://github.com/corail-labs/labcraft/blob/69d46374dd2021e5f0cd0198fc272a8d558272c9/assets/brand/labcraft-256.png) at `69d46374dd20` (v0.8.0) | MIT OR Apache-2.0 |
| (not shipped) | Variance app icon | Maxime Deprince | [`maximedeprince/variance` `crates/variance/assets/variance.png`](https://github.com/maximedeprince/variance/blob/543ce56234f9a636eb9c13f04a5476589c8b0480/crates/variance/assets/variance.png) at `543ce56234f9` (v0.5.0) | GPL-3.0 |
| (not shipped) | Meshroom app icon | AliceVision contributors | [`alicevision/Meshroom` `docs/logo/logo-meshroom-128.png`](https://github.com/alicevision/Meshroom/blob/200b4dba5694c5e3f73f5a6e03cd5629230ae75d/docs/logo/logo-meshroom-128.png) at `200b4dba5694` (v2026.1.0) | MPL-2.0 |
| (not shipped) | OpenRadView app icon | gyorgy.sh | [`gyorgysh/openradview` `assets/brand/app-icon.png`](https://github.com/gyorgysh/openradview/blob/faed2a3082b9c52103938c0aa0966b633272e9eb/assets/brand/app-icon.png) at `faed2a3082b9` (v1.4.0) | GPL-3.0-or-later |
| (not shipped) | Avogadro app icon | The Avogadro developers (Open Chemistry) | [`OpenChemistry/avogadroapp` `avogadro/icons/avogadro2_256.png`](https://github.com/OpenChemistry/avogadroapp/blob/77e13db9f6263cf86768169298812cb8c3674d1f/avogadro/icons/avogadro2_256.png) at `77e13db9f626` (2.1.0) | BSD-3-Clause |
| (not shipped) | Ferrosky app icon | Christian Wöhrle and the Ferrosky contributors | [`acocalypso/ferrosky` `assets/icons/png/full-color/256.png`](https://github.com/acocalypso/ferrosky/blob/3faee02bb95bd2ae68fc9542c0ee8cd2ca97fed0/assets/icons/png/full-color/256.png) at `3faee02bb95b` (v0.2.46) | MPL-2.0 |
| (not shipped) | FreazyKam app icon | Rick McConney | [`RickMcConney/FreazyKam2` `public/icons/icon-512.png`](https://github.com/RickMcConney/FreazyKam2/blob/b389806e587f19b6d226e135e06151d6d8c9a083/public/icons/icon-512.png) at `b389806e587f` (desktop-v0.3.0) | PolyForm Noncommercial 1.0.0, with an added permission |
| (not shipped) | AstroT app icon | Fabio Tempera and the AstroT contributors | [`Ft2801/AstroT` `assets/icons/app/logo_256.png`](https://github.com/Ft2801/AstroT/blob/9db487d57d16b258f4ce15dd4a00d9dd1044c336/assets/icons/app/logo_256.png) at `9db487d57d16` (v1.3.0) | GPL-3.0-or-later |
| (not shipped) | KoperCAD app icon | The KoperCAD contributors | [`Herepiggypiggypiggy/KoperCad` `assets/branding/icon-256.png`](https://github.com/Herepiggypiggypiggy/KoperCad/blob/6e8b9fa2a381f3eafaef11ff9e57aebadd7fd6d9/assets/branding/icon-256.png) at `6e8b9fa2a381` | Apache-2.0 |
| (not shipped) | OpenECraft app icon | The OpenECraft contributors | [`nilres/OpenECraft` `assets/icon.png`](https://github.com/nilres/OpenECraft/blob/2b060bb007c7b6d0f120364aa1e23dac075e4f80/assets/icon.png) at `2b060bb007c7` | MIT OR Apache-2.0 |
| (not shipped) | CADCraft app icon | ArtCraft Team and the CADCraft contributors | [`storytold/cadcraft` `assets/app-icon/cadcraft-256.png`](https://github.com/storytold/cadcraft/blob/298515c692d8e90ad93683275c3fbb76b3a4a687/assets/app-icon/cadcraft-256.png) at `298515c692d8` (v0.22.1) | Apache-2.0 |
| (not shipped) | GridCraft app icon | ArtCraft Team and the GridCraft contributors | [`storytold/gridcraft` `assets/app-icon/hicolor/256x256/apps/ai.storyteller.gridcraft.png`](https://github.com/storytold/gridcraft/blob/22f12917331d5c8c0672ff8eb594ec8b340f59c3/assets/app-icon/hicolor/256x256/apps/ai.storyteller.gridcraft.png) at `22f12917331d` | Apache-2.0 OR MIT (stated in its `assets/app-icon/LICENSE.txt`) |
| (not shipped) | WordCraft app icon | ArtCraft Team and the WordCraft contributors | [`storytold/wordcraft` `assets/app-icon/hicolor/256x256/apps/ai.storyteller.wordcraft.png`](https://github.com/storytold/wordcraft/blob/131e7c9af6254b5af4c3c2866ae90ff661c8b7a9/assets/app-icon/hicolor/256x256/apps/ai.storyteller.wordcraft.png) at `131e7c9af625` | Apache-2.0 |
| (not shipped) | DeckCraft app icon | ArtCraft Team and the DeckCraft contributors | [`storytold/deckcraft` `assets/app-icon/hicolor/256x256/apps/ai.storyteller.deckcraft.png`](https://github.com/storytold/deckcraft/blob/3551bfe16af915d8dea1f86f8ebdd1f1e09be170/assets/app-icon/hicolor/256x256/apps/ai.storyteller.deckcraft.png) at `3551bfe16af9` | Apache-2.0 |
| (not shipped) | MailCraft app icon | The MailCraft contributors | [`UCSLabs/mailcraft` `assets/app-icon/hicolor/256x256/apps/io.github.billsecond.mailcraft.png`](https://github.com/UCSLabs/mailcraft/blob/b7136c823e071d14ec82e07ce69a17a5c9c366a6/assets/app-icon/hicolor/256x256/apps/io.github.billsecond.mailcraft.png) at `b7136c823e07` (v0.18.0) | MIT OR Apache-2.0 |
| (not shipped) | NoteCraft app icon | AlienTech Software | [`AlienTechSoftware/notecraft` `assets/brand/notecraft-256.png`](https://github.com/AlienTechSoftware/notecraft/blob/54e9c1ff76c9c4844569d90e18003cf6104edfe5/assets/brand/notecraft-256.png) at `54e9c1ff76c9` (v0.0.42) | MIT OR Apache-2.0 |
| `catalog/icons/dutchman.png` | Dutchman app icon | The Dutchman contributors | [`dutchman-cad/dutchman` `crates/dutchman-gui/assets/Dutchman.icns`](https://github.com/dutchman-cad/dutchman/blob/cafd45d5065555107287819f7d5ad25ea8bdfed3/crates/dutchman-gui/assets/Dutchman.icns) at `cafd45d50655` (v0.6.2), its 256 px frame, unchanged | Apache-2.0 |
| `catalog/icons/rustgis.png` | RustGIS app icon | Open Geospatial Solutions and the RustGIS contributors | [`opengeos/RustGIS`](https://github.com/opengeos/RustGIS) draws it in code (`rustgis-cli logo`) and keeps no picture of it: this is `usr/share/icons/hicolor/128x128/apps/rustgis.png` from its [v0.12.0 AppImage](https://github.com/opengeos/RustGIS/releases/tag/v0.12.0), unchanged | Apache-2.0 |
| `catalog/icons/` (all other files) | Placeholder icons | ScienceCraft contributors | Drawn by `catalog/tools/build_catalog.py` | MIT OR Apache-2.0 |
| `catalog/icons/solidcraft.png` | SolidCraft placeholder icon | ScienceCraft contributors | Drawn by `catalog/tools/build_catalog.py` | MIT OR Apache-2.0. SolidCraft's own icon (`LicenseRef-SolidCraft-Brand`) is not shipped: the launcher downloads it from its repository at the commit and SHA-256 in `catalog/apps.toml` and shows it in place of this one |
| `assets/nightly-icons/sciencecraft-launcher.png` | ScienceCraft Pre-Release icon: the logo | OpenSourceCAD | Written by `cargo xtask logo` | OpenSourceCAD's logo, see [`docs/brand/README.md`](docs/brand/README.md) |

## Documentation and README

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/brand/` (images) | ScienceCraft logo: the source picture, the header mark and the tray icons | OpenSourceCAD | Supplied by OpenSourceCAD, cropped square; sizes and the menu-bar template written by `cargo xtask logo` | OpenSourceCAD's logo, see [`docs/brand/README.md`](docs/brand/README.md) |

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

The preview fixture in `docs/mock-state.json` started as the ArtCraft Launcher Design System v1.0 engineering handoff's `spec/mock-state.json` (ArtCraft, 2 December 2026); its apps, versions and notice are now ScienceCraft's own. The screenshots in `docs/screenshots/` are ScienceCraft's own, drawn by its preview mode from that fixture; the app icons in them are credited above.

## Tabler pin in the native glyph renderer

| Path | Title | Author | Source | Licence |
|---|---|---|---|---|
| `crates/ui-egui/src/widgets.rs`, `glyph_shapes` | Tabler outline pin, converted to native line geometry with round caps and joins | Paweł Kuna | Shared `craft-ui-contract/icons/tabler/pin.svg` at craft-libs `de994d8ddfbd4cb78a1b05d690bd86e41c680ca4`; Tabler v3.50.0, commit `6904efd245391ad396df17654738f52f6da8c40e`, `icons/outline/pin.svg` | MIT; license file beside it, [`crates/ui-egui/src/LICENSE-tabler-icons.txt`](crates/ui-egui/src/LICENSE-tabler-icons.txt), and in `NOTICE` |

## Libraries in the Linux AppImage

Copied by `packaging/linux/package.sh` from the build host's Ubuntu packages, with only their RUNPATH changed; permission notices in `NOTICE`. The other packages do not contain them.

| Library | Author | Source | License |
|---|---|---|---|
| `libxkbcommon.so.0`, `libxkbcommon-x11.so.0` | Dan Nicholson, The Open Group and the xkbcommon contributors; parts by Silicon Graphics and Digital Equipment Corporation | <https://xkbcommon.org/>, Ubuntu `libxkbcommon0` and `libxkbcommon-x11-0` | MIT/X11; the Silicon Graphics and Digital parts under their own permissive notices |
| `libxcb-xkb.so.1` | Bart Massey, Jamey Sharp and Josh Triplett | <https://xcb.freedesktop.org/>, Ubuntu `libxcb-xkb1` | MIT/X11 |
