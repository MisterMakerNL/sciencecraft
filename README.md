<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/nl.opensourcecad.sciencecraft-launcher.png" width="128" height="128" alt="ScienceCraft logo: a white folded-ribbon S on a navy blueprint grid">
</p>

<h1 align="center">ScienceCraft</h1>

<p align="center">
  <b>One place to install, update and open open-source science and engineering apps.</b><br>
  A small native app for Windows, macOS, Linux and FreeBSD, written in Rust.
</p>

<p align="center">
  <a href="https://www.opensourcecad.nl">OpenSourceCAD</a> ·
  <a href="https://discord.gg/38SwCMqPv">Discord</a>
</p>

> [!IMPORTANT]
> **Status: early.** There are no ScienceCraft releases yet, so build it from source (below).
> Installing the apps through ScienceCraft has not been tested on a real machine yet, and
> ScienceCraft does not update itself yet.

## What it does

Every app below publishes its own builds on GitHub, each in its own way. ScienceCraft lists them in
one window, shows which ones you have and which version, downloads each app's **official build**
for your system from that app's own releases, checks it against its SHA-256 checksum, installs it
and tells you when an update is out. ScienceCraft never rebuilds or changes the apps.

## The apps

Every app is reviewed before it is added. Each is made by its own publisher, under its own license.

| App | What it is for | By | Windows install |
|---|---|---|---|
| [SolidCraft](https://github.com/tangency-labs/solidcraft) | Parametric 3D CAD | Tangency Labs | Installer (.msi) |
| [FieldCraft](https://github.com/tangency-labs/fieldcraft) | Structural, heat and fluid simulation | Tangency Labs | Portable (.zip) |
| [PCBCraft](https://github.com/tangency-labs/pcbcraft) | Electronics and circuit board design | Tangency Labs | Portable (.zip) |
| [CamCraft](https://github.com/NeoTech/Camcraft) | Toolpaths and G-code for CNC machines | NeoTech | Portable (.zip) |
| [Mitcad](https://github.com/mitcad/Mitcad) | Parametric 3D CAD with wide file import | Mitcad | Portable (.zip) |
| [OpenCADStudio](https://github.com/HakanSeven12/OpenCADStudio) | 2D and 3D drafting with DWG and DXF | Hakan Seven | Installer (.msi) |
| [cadrs](https://github.com/netrondev/cadrs) | Feature-based parametric CAD | netrondev | Portable (.zip) |
| [InventCraft](https://github.com/Artis-98/inventcraft) | Parametric parts and assemblies | Artis-98 | Link to its releases (setup.exe not supported yet) |
| [IngeTrazo](https://github.com/ingelibre/ingetrazo) | 3D modelling for architecture and engineering | IngeLibre | Link to its releases (setup.exe not supported yet) |
| [KoperCAD](https://github.com/Herepiggypiggypiggy/KoperCad) | Electrical cabinet design (beta) | KoperCAD | Link to its releases (test builds only) |

On Linux, ScienceCraft installs the apps' AppImages, `.deb` or `.rpm` packages where they publish
them. On macOS it installs only builds whose signature it can check, which for now means SolidCraft;
for the others it opens an installed copy and links to the releases.

The list lives in [`catalog/apps.toml`](catalog/apps.toml). To add a reviewed app, add one
`[[apps]]` entry there and sign the list again (see the file's header and
[`catalog/sample/README.md`](catalog/sample/README.md) for the tests' copy).

## Interface languages

English, Bosnian, Brazilian Portuguese, Czech, French, Georgian, German, Hungarian, Japanese,
Polish, Russian, Simplified Chinese, Traditional Chinese, Spanish and Ukrainian. **Auto**, the
default, follows the system language; **Settings → Language** picks one. To try a language without
changing the setting, start the app with `SCIENCECRAFT_LAUNCHER_LOCALE=de` (any of the codes above).

## Where ScienceCraft keeps its files

Its settings, downloads and log live in its own data folder: `%LOCALAPPDATA%\ScienceCraft` on
Windows, `~/Library/Application Support/ScienceCraft` on macOS and `~/.local/share/sciencecraft` on
Linux. The log is `logs/sciencecraft-launcher.log` there, with the previous two runs beside it;
`RUST_LOG` changes what it records (`debug`, `info`, …).

## Build from source

You need a recent stable Rust (1.95 or newer). On Linux, install the windowing headers first
(Debian/Ubuntu: `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev`).

```sh
git clone https://github.com/MisterMakerNL/sciencecraft
cd sciencecraft
cargo run --release -p sciencecraft-launcher   # the desktop app
cargo xtask ci                                 # format, lint, tests and the web build check
```

The web version (the catalog in a browser; it can't install anything) builds with
[trunk](https://trunk-rs.github.io/trunk/):

```sh
rustup target add wasm32-unknown-unknown
cd apps/sciencecraft-launcher-web && trunk serve
```

Packaging scripts for every platform are in [`packaging/`](packaging/); the logo and every icon
come from one picture through `cargo xtask logo` ([`docs/brand/README.md`](docs/brand/README.md)).
New contributors and AI agents: start with [`AGENTS.md`](AGENTS.md).

## Community

Questions, ideas and news: [ScienceCraft on Discord](https://discord.gg/38SwCMqPv).

## License and credits

ScienceCraft's code is under the MIT License or the Apache License 2.0, at your option
([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)). It is based on ArtCraft Launcher
by the ArtCraft team, under the same licenses; ScienceCraft is not made or endorsed by them.
[`NOTICE`](NOTICE) and [`ATTRIBUTION.md`](ATTRIBUTION.md) list the third-party material it includes.

The ScienceCraft logo is OpenSourceCAD's and is not covered by the code's license unless
OpenSourceCAD says so.
