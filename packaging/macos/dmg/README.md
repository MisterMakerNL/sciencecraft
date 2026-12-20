# macOS DMG window

The DMG opens as a plain Finder window with `ScienceCraft.app` and an `Applications` link.

ArtCraft Launcher's DMG had a custom background and layout (`background.tiff`,
`dmg-layout.DS_Store`), but its background showed the ArtCraft mark, which this fork may not use,
so those files were removed. A ScienceCraft background can come back here later: a 660 × 400 pt
background (1x and 2x in one TIFF) and a Finder `.DS_Store` naming it, copied into the image by
`packaging/macos/package.sh`.

## The volume name has no version

The mounted volume is called `ScienceCraft`, not `ScienceCraft <version>`, so a future Finder
layout can find its background through an alias that includes the volume name. The DMG file name
(`sciencecraft-launcher-<version>-macos-<arch>.dmg`) still carries the version.
