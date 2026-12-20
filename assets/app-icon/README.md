# ScienceCraft app icon

The app icon is ScienceCraft's placeholder mark: a white pixel "S" on a teal tile
([`docs/brand/sciencecraft-mark.svg`](../../docs/brand/sciencecraft-mark.svg)). Every file here
is written by `packaging/icons.sh`; see [`docs/brand/README.md`](../../docs/brand/README.md).

## Files

- `artcraft-launcher.svg`: the mark; also the hicolor scalable icon.
- `artcraft-launcher-1024.png`: 1024 px render, with extra transparent margin for Apple's icon grid.
- `artcraft-launcher.icns`: macOS bundle icon, packed by `cargo xtask icns`.
- `artcraft-launcher.ico`: Windows icon, 16 to 256 px, packed by `cargo xtask ico`; embedded in the
  `.exe` by `apps/artcraft-launcher/build.rs` and used by the MSI.
- `hicolor/`: the Linux icon theme sizes.

The file names still say `artcraft-launcher` because the build and packaging scripts use them;
they are renamed with the rest of the internal names.
