# ScienceCraft app icon

The app icon is the ScienceCraft logo ([`docs/brand/README.md`](../../docs/brand/README.md)).
Every file here is written by `cargo xtask logo` from `docs/brand/sciencecraft-logo-source.png`.

## Files

- `sciencecraft-launcher.svg`: the logo at 512 px inside an SVG; also the hicolor scalable icon.
- `sciencecraft-launcher-1024.png`: 1024 px, for macOS.
- `sciencecraft-launcher.icns`: macOS bundle icon, packed by the same code as `cargo xtask icns`.
- `sciencecraft-launcher.ico`: Windows icon, 16 to 256 px, packed like `cargo xtask ico`; embedded
  in the `.exe` by `apps/sciencecraft-launcher/build.rs` and used by the MSI.
- `hicolor/`: the Linux icon theme sizes.
