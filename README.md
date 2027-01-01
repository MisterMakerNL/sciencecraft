<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/nl.opensourcecad.sciencecraft-launcher.png" width="128" height="128" alt="ScienceCraft logo: a white folded-ribbon S on a navy blueprint grid">
</p>

<h1 align="center">ScienceCraft</h1>

<p align="center">
  <b>One place to install, update and open open-source science and engineering apps.</b><br>
  A small native app for Windows, macOS, Linux and FreeBSD, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/MisterMakerNL/sciencecraft/releases/latest"><b>Download</b></a> ·
  <a href="https://www.opensourcecad.nl">OpenSourceCAD</a> ·
  <a href="https://discord.gg/38SwCMqPv">Discord</a>
</p>

<p align="center">
  <img src="docs/screenshots/science-apps-dark.png" width="860" alt="ScienceCraft's Science apps page: cards for Blender, CADCraft, FieldCraft, Mitcad, OpenCADStudio and SolidCraft with Open and Update buttons, group tabs above them">
</p>

> [!IMPORTANT]
> **Status: early (v0.1.9).** Get your file from the
> [latest release](https://github.com/MisterMakerNL/sciencecraft/releases/latest): the `.msi`
> installer or portable `.zip` for Windows, the `.dmg` for macOS, the `.AppImage`, `.deb` or `.rpm`
> for Linux. The builds aren't code-signed yet, so Windows may warn about an unknown publisher
> (choose **More info → Run anyway**), and macOS asks you to allow the app in **System Settings →
> Privacy & Security**. ScienceCraft
> tells you when an update is out: on Linux it updates itself, and on Windows and macOS its
> **Download** button gets the new file until the builds are signed. On FreeBSD, build from source (below).

## What it does

> [!WARNING]
> Every app comes straight from its publisher's releases on GitHub. ScienceCraft only checks that
> each download matches the file its publisher published. It does not make, review or support the
> apps and takes no responsibility for them: you install and use them at your own risk. The app
> shows this notice too, until you acknowledge it.

Every app below publishes its own builds, on GitHub (Blender on its own download server), each in its own way. ScienceCraft lists them in
one window, shows which ones you have and which version, downloads each app's **official build**
for your system from that app's own releases, checks it against its SHA-256 checksum, installs it
and tells you when an update is out. ScienceCraft never rebuilds or changes the apps.

## Screenshots

| | |
|---|---|
| ![The Visualization group: Blender, Bonsai and Bonsai Viewer](docs/screenshots/visualization.png) | ![Blender's details page: about the app, its features, version and links](docs/screenshots/blender-details.png) |
| ![The Office apps page: GridCraft, WordCraft and DeckCraft](docs/screenshots/office.png) | ![The Science apps page in the light theme](docs/screenshots/science-apps-light.png) |

The screenshots come from ScienceCraft's preview mode (`--mock-state docs/mock-state.json`), which
draws the real interface from a fixed state instead of the network.

## The apps

Every app is reviewed before it is added. Each is made by its own publisher, under its own license.

| App | What it is for | By | Windows install |
|---|---|---|---|
| [SolidCraft](https://github.com/tangency-labs/solidcraft) | Parametric 3D CAD | SolidCraft contributors | Installer (.msi) |
| [CADCraft](https://github.com/storytold/cadcraft) | Computer-aided design and drafting | ArtCraft | Installer (.msi) |
| [FieldCraft](https://github.com/tangency-labs/fieldcraft) | Structural, heat and fluid simulation | FieldCraft contributors | Portable (.zip) |
| [DWSIM](https://github.com/DanWBR/dwsim11) | Chemical process simulation | Daniel Medeiros | Portable (.zip), about 900 MB |
| [PCBCraft](https://github.com/tangency-labs/pcbcraft) | Electronics and circuit board design | Tangency Labs | Portable (.zip) |
| [CamCraft](https://github.com/NeoTech/Camcraft) | Toolpaths and G-code for CNC machines | NeoTech | Installer (.exe) |
| [CNC Craft](https://github.com/Andys-3D-World/cnc-craft) | Design, toolpaths and machine control for CNC, laser and plasma (beta) | Andys 3D World | Installer (.exe), for your account only |
| [FreazyKam](https://github.com/RickMcConney/FreazyKam2) | 2D design and toolpaths for hobby CNC | Rick McConney | From its download page, or in the browser: test versions, non-commercial licence |
| [OrcaSlicer](https://github.com/OrcaSlicer/OrcaSlicer) | 3D print slicer with built-in calibration | SoftFever | Portable (.zip) |
| [PrusaSlicer](https://github.com/prusa3d/PrusaSlicer) | 3D print slicer for filament and resin printers | Prusa Research | Portable (.zip) |
| [Mitcad](https://github.com/mitcad/Mitcad) | Parametric 3D CAD with wide file import | Mitcad | Installer (.exe) |
| [OpenCADStudio](https://github.com/HakanSeven12/OpenCADStudio) | 2D and 3D drafting with DWG and DXF | Hakan Seven | Installer (.msi) |
| [InventCraft](https://github.com/Artis-98/inventcraft) | Parametric parts and assemblies | Artis-98 | Installer (.exe) |
| [IngeTrazo](https://github.com/ingelibre/ingetrazo) | 3D modelling for architecture and engineering | IngeLibre | Installer (.exe) |
| [BIMCraft](https://github.com/IPedrax/BIMCraft) | Building models, drawings and schedules | IPedrax | Installer (.msi) |
| [ConstructCraft](https://github.com/francisreboucas/constructcraft) | Architecture, structure and building services in one model (early version) | Francis Rebouças | Portable (.zip) |
| [OpenECraft](https://github.com/nilres/OpenECraft) | Electrical schematics and control panels | OpenECraft contributors | Installer (.exe) |
| [KiCad](https://github.com/KiCad/kicad-source-mirror) | Schematics and circuit board layout | KiCad | Installer (.exe), for your account only |
| [LabCraft](https://github.com/corail-labs/labcraft) | Graphical programming for lab instruments (early version) | LabCraft contributors | Portable (.zip) |
| [KoperCAD](https://github.com/Herepiggypiggypiggy/KoperCad) | Electrical cabinet design (beta) | KoperCAD | Link to its test build (.zip); Windows only |
| [RustGIS](https://github.com/opengeos/RustGIS) | Maps and geographic data analysis | Open Geospatial Solutions | Installer (.msi) |
| [Blender](https://github.com/blender/blender) | 3D modelling, rendering and animation | Blender Foundation | Portable (.zip), from download.blender.org |
| [Meshroom](https://github.com/alicevision/Meshroom) | 3D models from photos | AliceVision | Portable (.zip), about 800 MB |
| [Avogadro](https://github.com/OpenChemistry/avogadroapp) | Building and viewing molecules in 3D | Open Chemistry | From its download page: installer needs an administrator |
| [OpenRadView](https://github.com/gyorgysh/openradview) | Viewing CT, MRI and X-ray images; not for diagnosis | gyorgy.sh | Portable (.zip) |
| [FigMOL](https://github.com/cihebiyql/figmol) | Figures of proteins and medicines | FigMOL contributors | Coming soon: it has no build to install yet |
| [FigDock](https://github.com/cihebiyql/figdock) | Molecular docking | FigDock contributors | Coming soon: it has no build to install yet |
| [SeqClone](https://github.com/cihebiyql/seqclone) | DNA and protein sequences, and cloning | SeqClone contributors | Coming soon: it has no build to install yet |
| [AssayLink](https://github.com/cihebiyql/assaylink) | Analysis of lab measurements | AssayLink contributors | Coming soon: it has no build to install yet |
| [AstroT](https://github.com/Ft2801/AstroT) | Processing photos of the night sky | Fabio Tempera | Portable (.zip), about 380 MB |
| [Ferrosky](https://github.com/acocalypso/ferrosky) | Controlling a telescope and camera | Christian Wöhrle | From its download page: test versions, installer needs an administrator |
| [Variance](https://github.com/maximedeprince/variance) | Statistics and scientific graphs (beta) | Maxime Deprince | Portable (.zip) |

FreazyKam is the exception to open source: its code is public, but its licence (PolyForm Noncommercial, with
an added permission) lets you sell what you make with it, not the program itself.

On Windows, an app's own installer (`.msi`, or a `setup.exe` made with Inno Setup or NSIS, run
silently) comes first, then its portable build. On Linux, ScienceCraft installs the apps' AppImages, `.deb` or `.rpm` packages where they publish
them. On macOS it installs only builds whose signature it can check, which for now means SolidCraft and RustGIS;
for the others it opens an installed copy and links to the releases.

ScienceCraft has four pages: **Science apps** (the table above), **Office apps**, **Business
apps** and **Tools** (smaller utilities). Science apps are grouped in tabs: Mechanical engineering
(SolidCraft, Mitcad, InventCraft, Meshroom), Simulation (FieldCraft, DWSIM),
Manufacturing (CamCraft, CNC Craft, FreazyKam, OrcaSlicer, PrusaSlicer, Mitcad),
Electrical engineering (PCBCraft, OpenECraft, KiCad, KoperCAD), Architecture (IngeTrazo, BIMCraft, ConstructCraft),
Maps and GIS (RustGIS), Chemistry (Avogadro, DWSIM), Biology (Avogadro, OpenRadView, FigMOL, FigDock, SeqClone, AssayLink), Space (AstroT, Ferrosky), Visualization
(Blender, Meshroom, OpenRadView, Variance) and General (CADCraft, OpenCADStudio, LabCraft, Variance). An app can be in more than one group.

SolidCraft, FieldCraft, PCBCraft, OpenECraft, FreazyKam, RustGIS, OpenCADStudio and Variance also run in a browser: until
they are installed, a globe button beside **Install** opens that version, and their details page and menu have **Open in browser**. Blender publishes its builds on its own download server instead of GitHub, so ScienceCraft reads
https://download.blender.org/release/ for the newest version and installs its portable `.zip`
(Blender's installer is for all users and needs an administrator), checked against the `.sha256`
file Blender publishes beside it.

KiCad's builds come from its GitHub mirror, `KiCad/kicad-source-mirror`. Its Windows installer is told to
install for your account only, so it needs no administrator, and other KiCad versions stay as they
are. On Linux it is an AppImage packed in a `.tar` (64-bit Intel only), which not every KiCad release has.

OrcaSlicer and PrusaSlicer install on Windows from their portable builds, so neither needs an
administrator. PrusaSlicer publishes no Linux build on GitHub; ScienceCraft can't install it there.

DWSIM, LabCraft, OpenRadView and Variance install on Windows only: their Linux and macOS builds are
in forms ScienceCraft can't install or check, so there it links to the releases.
Meshroom installs on Windows only too: it has no macOS build, and its Linux build is one ScienceCraft can't install.

IfcConvert (on Tools), from IfcOpenShell, is a command-line program with no window to open: its
button opens its installation page.

| Office app | What it is for | By | Windows install |
|---|---|---|---|
| [GridCraft](https://github.com/storytold/gridcraft) | Spreadsheets and data | ArtCraft | Installer (.msi) |
| [WordCraft](https://github.com/storytold/wordcraft) | Writing and document design | ArtCraft | Installer (.msi) |
| [DeckCraft](https://github.com/storytold/deckcraft) | Presentations and slide shows | ArtCraft | Installer (.msi) |
| [MailCraft](https://github.com/UCSLabs/mailcraft) | Mail, calendar and contacts (public beta) | MailCraft contributors | Installer (.msi) |
| [NoteCraft](https://github.com/AlienTechSoftware/notecraft) | Notebooks, sections and pages (early alpha) | AlienTech Software | Installer (.msi) |

| Tool | What it is for | By | Windows install |
|---|---|---|---|
| [IfcConvert](https://docs.ifcopenshell.org/ifcconvert.html) | Converts IFC models to other 3D formats (command line), from IfcOpenShell | IfcOpenShell contributors | Link to its install page |
| [Dutchman](https://github.com/dutchman-cad/dutchman) | Converts CAD designs between formats (early development) | Dutchman contributors | Installer (.msi) |

Business apps has none yet.

The list lives in [`catalog/apps.toml`](catalog/apps.toml). To add a reviewed app, add one
`[[apps]]` entry there (with its `groups`, its `section`: science, office, business or tool, a `web_app` address if it has a hosted web version, and a `download_page` if its builds aren't on GitHub) and sign the list again (see the file's header and
[`catalog/sample/README.md`](catalog/sample/README.md) for the tests' copy).

## Portable use (a USB stick)

ScienceCraft and its apps can live in one folder that you carry around, such as a USB stick,
without installing anything on the computer.

1. Build ScienceCraft (see [Build from source](#build-from-source)) and copy
   `sciencecraft-launcher.exe` from Cargo's `release` folder to a folder on the stick, for example
   `E:\ScienceCraft`.
2. Put an empty file named `portable.txt` beside it.
3. Start `sciencecraft-launcher.exe` from the stick.

ScienceCraft then keeps its settings, downloads and apps in `ScienceCraftData` beside it, and
**Settings → Storage → Portable apps** is on: apps install only from their portable builds, into
`ScienceCraftData\apps`. The stick can come back under another drive letter (`F:` instead of
`E:`): ScienceCraft records the apps relative to its own folder and still finds them.

Portable apps also works without a portable ScienceCraft: turn it on in Settings → Storage and
pick the **Installed apps** folder. It never falls back to a system installer, so an app without a
portable build isn't installed. Apps already installed keep their format.

| | Portable builds |
|---|---|
| Windows | `.zip`, `.tar.xz` or a single `.exe`: SolidCraft, FieldCraft, PCBCraft, OpenECraft, CamCraft, OrcaSlicer, PrusaSlicer, Mitcad, IngeTrazo, BIMCraft, ConstructCraft, RustGIS, InventCraft, OpenCADStudio, DWSIM, LabCraft, Variance, AstroT, Meshroom and OpenRadView |
| Linux | AppImages, from every app that publishes one |
| macOS, FreeBSD | not yet: the switch is hidden there |

Most apps still keep their own settings in your user profile (for example `%APPDATA%`), not on the
stick.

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
OpenSourceCAD says so. Each app's icon is that app's own,
downloaded from its repository when ScienceCraft runs (ATTRIBUTION.md lists each source and license);
the pictures in [`catalog/icons/`](catalog/icons/) are placeholders shown until then.
