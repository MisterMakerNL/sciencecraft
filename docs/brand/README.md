# ScienceCraft brand

ScienceCraft's logo is a white, folded-ribbon "S" on a navy blueprint grid, with a blue and an
orange square. It was supplied by OpenSourceCAD, ScienceCraft's publisher, and is used here as
the logo for now.

- `sciencecraft-logo-source.png`: the source, cropped square (860 × 860 px) from the supplied
  picture around the circle, both squares and the guide lines.
- Everything else (`sciencecraft-mark-256.png` and `-64.png`, the macOS menu-bar template
  `sciencecraft-mark-black-44.png`, `assets/app-icon/`, the launcher's nightly icon) is written
  from it by `cargo xtask logo` (or `packaging/icons.sh`). To change the logo, replace the source
  and run it again.

The header draws the logo as it is, never tinted, with the name "ScienceCraft" in the app's heading
font beside it (`crates/ui-egui/src/brand.rs`). The accent colour is the logo's blue (#1f6fe5).

The logo is OpenSourceCAD's; it is not covered by this repository's MIT or Apache-2.0 license
unless OpenSourceCAD says so.

ScienceCraft is based on ArtCraft Launcher by the ArtCraft team. Its ArtCraft name, wordmark and
"A" mark were removed from this fork, as their terms require; none of them may be added back.
