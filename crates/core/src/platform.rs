//! Platforms, package formats, and choosing the right release asset.
//!
//! Every Craft App release names its files `<app>-<version>-<os>-<arch>[-portable].<ext>`, for
//! example `photoncraft-0.5.0-windows-x64.msi` or `photoncraft-0.5.0-linux-aarch64.AppImage`.
//!
//! Labels are English. The UI translates [`PackageKind::label`]; OS and architecture names are
//! shown as they are.

use serde::{Deserialize, Serialize};

use crate::release::{Asset, Release};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Os {
    Windows,
    MacOs,
    Linux,
    FreeBsd,
}

impl Os {
    pub fn label(self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::Linux => "Linux",
            Self::FreeBsd => "FreeBSD",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Arch {
    X64,
    X86,
    Arm64,
    Riscv64,
}

impl Arch {
    pub fn label(self) -> &'static str {
        match self {
            Self::X64 => "x64",
            Self::X86 => "x86",
            Self::Arm64 => "ARM64",
            Self::Riscv64 => "RISC-V",
        }
    }
}

/// A package format a release ships.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PackageKind {
    /// Windows Installer package (per user by default; an existing per-machine copy stays per-machine).
    Msi,
    /// Windows zip with the exe at the top level.
    PortableZip,
    /// macOS disk image with the `.app` bundle.
    Dmg,
    AppImage,
    Deb,
    Rpm,
    /// Arch Linux package (`.pkg.tar.zst`).
    ArchPkg,
    /// FreeBSD native package.
    FreeBsdPkg,
    Flatpak,
    /// Linux or FreeBSD tarball (`bin/<app>`, `share/…`).
    TarGz,
    /// A Windows `setup.exe` installer (Inno Setup or NSIS), run silently; the app is then found
    /// in the system's list of installed apps.
    SetupExe,
}

impl PackageKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Msi => "Installer (.msi)",
            Self::SetupExe => "Installer (.exe)",
            Self::PortableZip => "Portable (.zip)",
            Self::Dmg => "Disk image (.dmg)",
            Self::AppImage => "AppImage",
            Self::Deb => "Debian package (.deb)",
            Self::Rpm => "RPM package (.rpm)",
            Self::ArchPkg => "Arch package (.pkg.tar.zst)",
            Self::FreeBsdPkg => "FreeBSD package (.pkg)",
            Self::Flatpak => "Flatpak bundle",
            Self::TarGz => "Tarball (.tar.gz)",
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::Msi => ".msi",
            Self::SetupExe => "-setup.exe",
            Self::PortableZip => "-portable.zip",
            Self::Dmg => ".dmg",
            Self::AppImage => ".AppImage",
            Self::Deb => ".deb",
            Self::Rpm => ".rpm",
            Self::ArchPkg => ".pkg.tar.zst",
            Self::FreeBsdPkg => ".pkg",
            Self::Flatpak => ".flatpak",
            Self::TarGz => ".tar.gz",
        }
    }
}

/// Where the launcher is running (or, on the web, the visitor's machine).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
}

#[cfg(any(test, all(target_os = "macos", target_arch = "x86_64")))]
const MAX_MACOS_ARCH_PROBES: usize = 3;

#[cfg(any(test, all(target_os = "macos", target_arch = "x86_64")))]
fn macos_x86_host_arch(stdout: &[u8]) -> Option<Arch> {
    match stdout.trim_ascii() {
        b"1" => Some(Arch::Arm64),
        b"0" | b"" => Some(Arch::X64), // sysctl -i leaves an unknown key empty on Intel.
        _ => None,
    }
}

#[cfg(any(test, all(target_os = "macos", target_arch = "x86_64")))]
fn probe_macos_x86_host_arch(
    cached: &std::sync::OnceLock<Arch>,
    failed_probes: &std::sync::atomic::AtomicUsize,
    probe: impl FnOnce() -> Option<Arch>,
) -> Option<Arch> {
    use std::sync::atomic::Ordering;

    if let Some(&arch) = cached.get() {
        return Some(arch);
    }
    if failed_probes.load(Ordering::Relaxed) >= MAX_MACOS_ARCH_PROBES {
        return None;
    }
    if let Some(detected) = probe() {
        Some(*cached.get_or_init(|| detected))
    } else {
        failed_probes.fetch_add(1, Ordering::Relaxed);
        None
    }
}

impl Platform {
    /// The native update platform, including Apple silicon when running through Rosetta, or `None` when the host CPU or platform cannot be identified.
    pub fn current() -> Option<Self> {
        let os = if cfg!(target_os = "windows") {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::MacOs
        } else if cfg!(target_os = "linux") {
            Os::Linux
        } else if cfg!(target_os = "freebsd") {
            Os::FreeBsd
        } else {
            return None;
        };
        #[cfg(not(all(target_os = "macos", target_arch = "x86_64")))]
        let arch = if cfg!(target_arch = "x86_64") {
            Arch::X64
        } else if cfg!(target_arch = "x86") {
            Arch::X86
        } else if cfg!(target_arch = "aarch64") {
            Arch::Arm64
        } else if cfg!(target_arch = "riscv64") {
            Arch::Riscv64
        } else {
            return None;
        };
        // A translated Intel process on Apple silicon can install the native ARM build.
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        let arch = {
            static HOST_ARCH: std::sync::OnceLock<Arch> = std::sync::OnceLock::new();
            static FAILED_PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            probe_macos_x86_host_arch(&HOST_ARCH, &FAILED_PROBES, || {
                let output = std::process::Command::new("/usr/sbin/sysctl").args(["-in", "sysctl.proc_translated"]).output().ok()?;
                output.status.success().then(|| macos_x86_host_arch(&output.stdout)).flatten()
            })?
        };
        Some(Self { os, arch })
    }

    pub fn label(self) -> String {
        format!("{} {}", self.os.label(), self.arch.label())
    }

    /// Asset platform tokens to try, best first. Windows on ARM and 64-bit Windows can fall back
    /// to emulated builds; macOS prefers native builds and falls back to universal builds for
    /// older releases. Apple silicon can also fall back to Intel builds, but Intel Macs cannot
    /// run ARM builds.
    fn tokens(self) -> &'static [&'static str] {
        match (self.os, self.arch) {
            (Os::Windows, Arch::X64) => &["windows-x64", "windows-x86"],
            (Os::Windows, Arch::X86) => &["windows-x86"],
            (Os::Windows, Arch::Arm64) => &["windows-arm64", "windows-x64", "windows-x86"],
            (Os::MacOs, Arch::X64) => &["macos-x86_64", "macos-universal"],
            (Os::MacOs, Arch::Arm64) => &["macos-aarch64", "macos-arm64", "macos-universal", "macos-x86_64"],
            (Os::Linux, Arch::X64) => &["linux-x86_64"],
            (Os::Linux, Arch::Arm64) => &["linux-aarch64"],
            (Os::Linux, Arch::Riscv64) => &["linux-riscv64"],
            (Os::FreeBsd, Arch::X64) => &["freebsd-x86_64"],
            (Os::FreeBsd, Arch::Arm64) => &["freebsd-aarch64"],
            (Os::Windows | Os::MacOs | Os::FreeBsd, _) | (Os::Linux, Arch::X86) => &[],
        }
    }

    /// Package formats the launcher installs on this OS, in order of preference.
    pub fn default_kinds(self) -> &'static [PackageKind] {
        match self.os {
            Os::Windows => &[PackageKind::Msi, PackageKind::SetupExe, PackageKind::PortableZip],
            Os::MacOs => &[PackageKind::Dmg],
            Os::Linux => &[PackageKind::AppImage, PackageKind::TarGz],
            Os::FreeBsd => &[PackageKind::FreeBsdPkg, PackageKind::TarGz],
        }
    }

    /// Every format offered as a manual download on this OS (the web build's download menu).
    pub fn download_kinds(self) -> &'static [PackageKind] {
        match self.os {
            Os::Windows => &[PackageKind::Msi, PackageKind::SetupExe, PackageKind::PortableZip],
            Os::MacOs => &[PackageKind::Dmg],
            Os::Linux => &[PackageKind::AppImage, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz],
            Os::FreeBsd => &[PackageKind::FreeBsdPkg, PackageKind::TarGz],
        }
    }
}

/// The formats that run from any folder without the system's installer, best first: what
/// Portable apps (`BackendOptions::portable_apps`) installs. A Windows portable ZIP and a Linux
/// AppImage live wherever they are put, a USB stick included. macOS and FreeBSD have none yet.
pub fn portable_kinds(os: Os) -> &'static [PackageKind] {
    match os {
        Os::Windows => &[PackageKind::PortableZip],
        Os::Linux => &[PackageKind::AppImage],
        Os::MacOs | Os::FreeBsd => &[],
    }
}

/// What an asset name says about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetName {
    pub stem: String,
    pub version: String,
    pub token: String,
    pub kind: PackageKind,
}

impl AssetName {
    /// The architecture the asset is built for: the last part of its token (`windows-x86` → x86).
    /// `None` for a token that names none (`macos-universal`).
    pub fn arch(&self) -> Option<Arch> {
        match self.token.rsplit('-').next()? {
            "x64" | "x86_64" => Some(Arch::X64),
            "x86" => Some(Arch::X86),
            "arm64" | "aarch64" => Some(Arch::Arm64),
            "riscv64" => Some(Arch::Riscv64),
            _ => None,
        }
    }
}

/// Strips `<stem><sep>` (ASCII case-insensitively) from the start of `base`, returning the rest.
fn strip_stem_prefix<'a>(base: &'a str, stem: &str, sep: char) -> Option<&'a str> {
    if base.get(..stem.len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case(stem)) && base.as_bytes().get(stem.len()) == Some(&(sep as u8)) {
        Some(&base[stem.len() + 1..])
    } else {
        None
    }
}

/// Reads `<stem>-<version>-<os>-<arch>[-portable].<ext>` or Studio's `<Stem>_<version>_<arch>[_<locale>].<ext>`;
/// `None` for checksums, zsync files, CLI and web bundles, or anything else.
pub fn parse_asset_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    parse_craft_asset_name(name, stems).or_else(|| parse_other_asset_name(name, stems))
}

/// The Craft App format alone.
fn parse_craft_asset_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    const KINDS: [PackageKind; 10] = [
        PackageKind::PortableZip,
        PackageKind::FreeBsdPkg,
        PackageKind::TarGz,
        PackageKind::Msi,
        PackageKind::Dmg,
        PackageKind::AppImage,
        PackageKind::Deb,
        PackageKind::Rpm,
        PackageKind::ArchPkg,
        PackageKind::Flatpak,
    ];
    let (kind, base) = KINDS.iter().find_map(|k| name.strip_suffix(k.suffix()).map(|b| (*k, b)))?;
    for stem in stems {
        if let Some(rest) = strip_stem_prefix(base, stem, '-') {
            // rest = <version>-<os>-<arch>; os and arch never contain '-', versions may.
            let mut parts = rest.rsplitn(3, '-');
            let (Some(arch), Some(os), Some(version)) = (parts.next(), parts.next(), parts.next()) else { continue };
            if crate::version::parse(version).is_none() || !version.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            // RustGIS names its Windows builds like the others, but for the processor: `windows-x86_64`.
            let token = other_token(os, arch).filter(|_| os == "windows").unwrap_or_else(|| format!("{os}-{arch}"));
            return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token, kind });
        }
        if let Some(rest) = strip_stem_prefix(base, stem, '_') {
            // Studio / Tauri format: <version>_<arch>[_<locale>] where <arch> may be `x86_64`.
            let Some((version, suffix)) = rest.split_once('_') else { continue };
            if crate::version::parse(version).is_none() || !version.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            let arch_token = if suffix == "x86_64" || suffix.starts_with("x86_64_") { "x86_64" } else { suffix.split('_').next().unwrap_or("") };
            let token = match (kind, arch_token) {
                (PackageKind::Dmg, "universal") => Some("macos-universal".to_string()),
                (PackageKind::Dmg, "x86_64" | "x64") => Some("macos-x86_64".to_string()),
                (PackageKind::Dmg, "aarch64" | "arm64") => Some("macos-aarch64".to_string()),
                (PackageKind::Msi | PackageKind::PortableZip, "x86_64" | "x64") => Some("windows-x64".to_string()),
                (PackageKind::Msi | PackageKind::PortableZip, "x86") => Some("windows-x86".to_string()),
                (PackageKind::Msi | PackageKind::PortableZip, "arm64" | "aarch64") => Some("windows-arm64".to_string()),
                _ => None,
            };
            if let Some(token) = token {
                return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token, kind });
            }
        }
    }
    None
}

/// The other ways community apps name their builds, read only when the Craft format doesn't match:
/// a `v` before the version (`cadrs-v0.2.12-…`), the processor before the system
/// (`…-x86_64-windows.zip`), other spellings of both (`win-x64`, `windows-x86_64`, `amd64`), a
/// plain Windows `.zip` or `-installer.msi`, and Linux packages that name only the processor
/// (`Mitcad-0.93.0-x86_64.AppImage`). Each result uses the Craft token (`windows-x64`), so
/// [`pick_asset`] ranks it like any other. Installers (`setup.exe`), CLI and web bundles and
/// unversioned copies still read as `None`.
/// A name ending in a Rust target triple for Windows (`dutchman-0.6.2-x86_64-pc-windows-msvc`),
/// read as `<version>-windows-<arch>`. So is Meshroom's complete build (`Meshroom-2026.1.0-windows-full.zip`),
/// which is 64-bit Intel; its plain `-windows.zip` lacks the part that computes, and reads as nothing.
fn without_windows_triple(base: &str) -> std::borrow::Cow<'_, str> {
    const TRIPLES: [(&str, &str); 5] = [
        ("-x86_64-pc-windows-msvc", "-windows-x64"),
        ("-x86_64-pc-windows-gnu", "-windows-x64"),
        ("-aarch64-pc-windows-msvc", "-windows-arm64"),
        ("-i686-pc-windows-msvc", "-windows-x86"),
        ("-windows-full", "-windows-x64"),
    ];
    TRIPLES.iter().find_map(|(triple, plain)| base.strip_suffix(triple).map(|head| format!("{head}{plain}").into())).unwrap_or(base.into())
}

fn parse_other_asset_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    let name = appimage_file_name(name);
    if let Some(found) = setup_exe_name(name, stems).or_else(|| tauri_asset_name(name, stems)).or_else(|| underscored_name(name, stems)) {
        return Some(found);
    }
    const KINDS: [PackageKind; 8] = [
        PackageKind::FreeBsdPkg,
        PackageKind::TarGz,
        PackageKind::Dmg,
        PackageKind::AppImage,
        PackageKind::Deb,
        PackageKind::Rpm,
        PackageKind::ArchPkg,
        PackageKind::Flatpak,
    ];
    let (kind, base) = if let Some(base) = name.strip_suffix("-installer.msi").or_else(|| name.strip_suffix(".msi")) {
        (PackageKind::Msi, base)
    } else if let Some(base) = name.strip_suffix(".zip").or_else(|| name.strip_suffix(".tar.xz")).or_else(|| name.strip_suffix("-portable.exe")) {
        // A Windows zip (or .tar.xz, as InventCraft ships, or a single `-portable.exe`, as
        // OpenCADStudio does) is the portable build; one for any other system isn't installable.
        (PackageKind::PortableZip, base)
    } else {
        KINDS.iter().find_map(|k| name.strip_suffix(k.suffix()).map(|b| (*k, b)))?
    };
    let base = without_windows_triple(base);
    for stem in stems {
        let Some(rest) = strip_stem_prefix(&base, stem, '-') else { continue };
        // <version>-<os>-<arch>, <version>-<arch>-<os>, or <version>-<arch> for a Linux-only format.
        let mut parts = rest.rsplitn(3, '-');
        let (Some(last), Some(middle)) = (parts.next(), parts.next()) else { continue };
        let (version, token) = match parts.next() {
            Some(version) => (version, other_token(middle, last).or_else(|| other_token(last, middle))),
            None if matches!(kind, PackageKind::AppImage | PackageKind::Flatpak) => (middle, other_token("linux", last)),
            None => continue,
        };
        let Some(token) = token else { continue };
        let version = version.strip_prefix('v').unwrap_or(version);
        if crate::version::parse(version).is_none() || !version.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let windows = token.starts_with("windows-");
        if matches!(kind, PackageKind::Msi | PackageKind::PortableZip) != windows
            || (kind == PackageKind::Dmg) != token.starts_with("macos-")
            || (matches!(kind, PackageKind::AppImage | PackageKind::Flatpak | PackageKind::Deb | PackageKind::Rpm | PackageKind::ArchPkg)
                && !token.starts_with("linux-"))
        {
            continue;
        }
        return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token, kind });
    }
    None
}

/// A Windows installer program, as the apps name them: `<stem>-<version>-setup.exe`,
/// `<stem>-setup-v<version>.exe`, `<stem>-<version>-<os>-<arch>[-setup].exe` (either order, `v` or
/// not). One that names no system or processor is a 64-bit Windows installer. A `-portable.exe`
/// is the portable build, not an installer; an unversioned copy reads as nothing.
fn setup_exe_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    if name.ends_with("-portable.exe") {
        return None;
    }
    let base = name.strip_suffix(".exe")?;
    for stem in stems {
        let Some(rest) = strip_stem_prefix(base, stem, '-') else { continue };
        let rest = rest.strip_suffix("-setup").unwrap_or(rest);
        let rest = rest.strip_prefix("setup-").unwrap_or(rest);
        let mut parts = rest.rsplitn(3, '-');
        let (version, token) = match (parts.next(), parts.next(), parts.next()) {
            (Some(last), Some(middle), Some(version)) => {
                let Some(token) = other_token(middle, last).or_else(|| other_token(last, middle)) else { continue };
                (version, token)
            }
            (Some(version), None, None) => (version, "windows-x64".to_string()),
            _ => continue,
        };
        let version = version.strip_prefix('v').unwrap_or(version);
        if !token.starts_with("windows-") || crate::version::parse(version).is_none() || !version.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token, kind: PackageKind::SetupExe });
    }
    None
}

/// The Windows installer and AppImage names Tauri's bundler gives: `<Stem>_<version>_<arch>-setup.exe`
/// and `<Stem>_<version>_<arch>.AppImage`. Its MSI and DMG names read as the Craft format.
fn tauri_asset_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    let (kind, os, base) = if let Some(base) = name.strip_suffix("-setup.exe") {
        (PackageKind::SetupExe, "windows", base)
    } else {
        (PackageKind::AppImage, "linux", name.strip_suffix(PackageKind::AppImage.suffix())?)
    };
    stems.iter().find_map(|stem| {
        let (version, arch) = strip_stem_prefix(base, stem, '_')?.split_once('_')?;
        let token = other_token(os, arch)?;
        (version.starts_with(|c: char| c.is_ascii_digit()) && crate::version::parse(version).is_some()).then(|| AssetName {
            stem: (*stem).to_string(),
            version: version.to_string(),
            token,
            kind,
        })
    })
}

/// OrcaSlicer's names, words between underscores with a `V` before the version:
/// `<Stem>_Windows_V<version>_<arch>_portable.zip`, `<Stem>_Mac_universal_V<version>.dmg` and
/// `<Stem>_Linux_AppImage_Ubuntu2404[_<arch>]_V<version>.AppImage`, where no processor means 64-bit
/// Intel. A name with any other word in it reads as nothing.
fn underscored_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    let (kind, os, base) = if let Some(base) = name.strip_suffix("_portable.zip") {
        (PackageKind::PortableZip, "windows", base)
    } else if let Some(base) = name.strip_suffix(PackageKind::Dmg.suffix()) {
        (PackageKind::Dmg, "mac", base)
    } else {
        (PackageKind::AppImage, "linux", name.strip_suffix(PackageKind::AppImage.suffix())?)
    };
    stems.iter().find_map(|stem| {
        let mut words = strip_stem_prefix(base, stem, '_')?.split('_');
        if !words.next()?.eq_ignore_ascii_case(os) {
            return None;
        }
        let (mut version, mut token) = (None, None);
        for word in words {
            let number = word.strip_prefix(['v', 'V']).filter(|v| v.starts_with(|c: char| c.is_ascii_digit()) && crate::version::parse(v).is_some());
            if let Some(number) = number.filter(|_| version.is_none()) {
                version = Some(number);
            } else if let Some(found) = other_token(os, word).filter(|_| token.is_none()) {
                token = Some(found);
            } else if kind != PackageKind::AppImage || !(word == "AppImage" || word.starts_with("Ubuntu")) {
                return None;
            }
        }
        let token = token.or_else(|| other_token(os, "x86_64").filter(|_| kind == PackageKind::AppImage))?;
        Some(AssetName { stem: (*stem).to_string(), version: version?.to_string(), token, kind })
    })
}

/// The Craft token (`windows-x64`, `macos-aarch64`, `linux-x86_64`) for another spelling of a
/// system and processor, or `None` when `os` isn't a system or `arch` isn't a processor.
fn other_token(os: &str, arch: &str) -> Option<String> {
    let os = match os.to_ascii_lowercase().as_str() {
        "windows" | "win" | "win64" => Os::Windows,
        "macos" | "mac" | "darwin" | "osx" => Os::MacOs,
        "linux" => Os::Linux,
        "freebsd" => Os::FreeBsd,
        _ => return None,
    };
    let arch = arch.to_ascii_lowercase();
    let token = match (os, arch.as_str()) {
        (Os::Windows, "x64" | "x86_64" | "amd64") => "windows-x64",
        (Os::Windows, "x86" | "i686") => "windows-x86",
        (Os::Windows, "arm64" | "aarch64") => "windows-arm64",
        (Os::MacOs, "x64" | "x86_64" | "amd64") => "macos-x86_64",
        (Os::MacOs, "arm64" | "aarch64") => "macos-aarch64",
        (Os::MacOs, "universal") => "macos-universal",
        (Os::Linux, "x64" | "x86_64" | "amd64") => "linux-x86_64",
        (Os::Linux, "arm64" | "aarch64") => "linux-aarch64",
        (Os::Linux, "riscv64") => "linux-riscv64",
        (Os::FreeBsd, "x64" | "x86_64" | "amd64") => "freebsd-x86_64",
        (Os::FreeBsd, "arm64" | "aarch64") => "freebsd-aarch64",
        _ => return None,
    };
    Some(token.to_string())
}

/// The best asset of `release` for `platform`, trying `kinds` in order and, within a kind, the
/// platform's tokens in order (native before emulated).
pub fn pick_asset<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<(&'a Asset, PackageKind)> {
    let parsed: Vec<(&Asset, AssetName)> = release.assets.iter().filter_map(|a| parse_asset_name(&a.name, stems).map(|n| (a, n))).collect();
    for kind in kinds {
        for token in platform.tokens() {
            if let Some((asset, _)) = parsed.iter().find(|(_, n)| n.kind == *kind && n.token == *token) {
                return Some((asset, *kind));
            }
        }
    }
    // Only when nothing versioned fits: a build whose name carries no version
    // (`ingetrazo-windows.zip`), whose version is then the release's own (`bind_artifact_version`
    // still checks the release tag in its address).
    for kind in kinds {
        for token in platform.tokens() {
            if let Some(asset) = release.assets.iter().find(|a| unversioned_asset(&a.name, stems).is_some_and(|(k, t)| k == *kind && t == *token)) {
                return Some((asset, *kind));
            }
        }
    }
    // PrusaSlicer's portable `PrusaSlicer-2.9.8.zip` names no system. It is taken for the Windows
    // build only beside a Windows installer of the same version; alone it could be anything.
    if kinds.contains(&PackageKind::PortableZip) {
        return parsed.iter().filter(|(_, n)| n.kind == PackageKind::SetupExe && platform.tokens().contains(&n.token.as_str())).find_map(
            |(_, setup)| {
                let zip = format!("{}-{}.zip", setup.stem, setup.version);
                release.assets.iter().find(|a| a.name.eq_ignore_ascii_case(&zip)).map(|a| (a, PackageKind::PortableZip))
            },
        );
    }
    None
}

/// The name of the AppImage a download holds: KiCad packs its AppImage in a plain `.tar`
/// (`kicad-10.0.9-x86_64.AppImage.tar`), which installs as the AppImage inside. Any other name is
/// returned as it is.
pub fn appimage_file_name(name: &str) -> &str {
    name.strip_suffix(".tar").filter(|inner| inner.ends_with(PackageKind::AppImage.suffix())).unwrap_or(name)
}

/// The format of the build `name` is, for an app whose files start with one of `stems`.
pub fn build_kind(name: &str, stems: &[&str]) -> Option<PackageKind> {
    parse_asset_name(name, stems).map(|asset| asset.kind).or_else(|| unversioned_asset(name, stems).map(|(kind, _)| kind))
}

/// The format and Craft token of a build named without a version: `<stem>-<os>-<arch>.<ext>`,
/// or `<stem>-windows.<ext>` for a Windows build that names no processor (taken as 64-bit Intel,
/// what such builds are). Also a Windows `.exe` that names only its version and processor
/// (`kicad-10.0.9-x86_64.exe`): it may be an installer or the bare program, so any clearer name wins.
/// Only for [`pick_asset`]'s last resort; [`parse_asset_name`] reads none.
fn unversioned_asset(name: &str, stems: &[&str]) -> Option<(PackageKind, String)> {
    if let Some(base) = name.strip_suffix(".exe") {
        let (version, arch) = stems.iter().find_map(|stem| strip_stem_prefix(base, stem, '-'))?.rsplit_once('-')?;
        let version = version.strip_prefix('v').unwrap_or(version);
        let versioned = version.starts_with(|c: char| c.is_ascii_digit()) && crate::version::parse(version).is_some();
        return other_token("windows", arch).filter(|_| versioned).map(|token| (PackageKind::SetupExe, token));
    }
    let (kind, base) = if let Some(base) = name.strip_suffix(".zip").or_else(|| name.strip_suffix(".tar.xz")) {
        (PackageKind::PortableZip, base)
    } else if let Some(base) = name.strip_suffix(".msi") {
        (PackageKind::Msi, base)
    } else {
        [PackageKind::Dmg, PackageKind::AppImage].iter().find_map(|k| name.strip_suffix(k.suffix()).map(|b| (*k, b)))?
    };
    let rest = stems.iter().find_map(|stem| strip_stem_prefix(base, stem, '-'))?;
    let token = match rest.split_once('-') {
        Some((os, arch)) => other_token(os, arch).or_else(|| other_token(arch, os))?,
        None => other_token(rest, "x64").filter(|t| t.starts_with("windows-"))?,
    };
    let fits = match kind {
        PackageKind::PortableZip | PackageKind::Msi => token.starts_with("windows-"),
        PackageKind::Dmg => token.starts_with("macos-"),
        _ => token.starts_with("linux-"),
    };
    fits.then_some((kind, token))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(names: &[&str]) -> Release {
        Release {
            assets: names.iter().map(|n| Asset { name: (*n).into(), size: 1, url: format!("https://x/{n}"), sha256: None }).collect(),
            ..Release::default()
        }
    }

    const PHOTO: &[&str] = &[
        "photoncraft-0.5.0-freebsd-x86_64.tar.gz",
        "photoncraft-0.5.0-linux-aarch64.AppImage",
        "photoncraft-0.5.0-linux-aarch64.AppImage.zsync",
        "photoncraft-0.5.0-linux-aarch64.deb",
        "photoncraft-0.5.0-linux-riscv64.tar.gz",
        "photoncraft-0.5.0-linux-x86_64.AppImage",
        "photoncraft-0.5.0-linux-x86_64.tar.gz",
        "photoncraft-0.5.0-macos-universal.dmg",
        "photoncraft-0.5.0-windows-x64-portable.zip",
        "photoncraft-0.5.0-windows-x64.msi",
        "photoncraft-0.5.0-windows-x86.msi",
        "photoncraft-cli-0.5.0-macos-universal.zip",
        "photoncraft-web-0.5.0.zip",
        "SHA256SUMS.txt",
    ];

    #[test]
    fn macos_x86_probe_distinguishes_intel_translation_and_unknown_output() {
        assert_eq!(macos_x86_host_arch(b"1\n"), Some(Arch::Arm64));
        assert_eq!(macos_x86_host_arch(b"0\n"), Some(Arch::X64));
        assert_eq!(macos_x86_host_arch(b""), Some(Arch::X64));
        assert_eq!(macos_x86_host_arch(b"unavailable"), None);
    }

    #[test]
    fn macos_x86_probe_bounds_failed_retries_and_caches_success() {
        use std::sync::OnceLock;
        use std::sync::atomic::AtomicUsize;

        // Stops spawning the probe after MAX_MACOS_ARCH_PROBES consecutive failures.
        let cached = OnceLock::new();
        let failed = AtomicUsize::new(0);
        let mut calls = 0;
        for _ in 0..6 {
            assert_eq!(
                probe_macos_x86_host_arch(&cached, &failed, || {
                    calls += 1;
                    None
                }),
                None
            );
        }
        assert_eq!(calls, MAX_MACOS_ARCH_PROBES);

        // Recovers from transient failures within the budget and caches the answer.
        let cached = OnceLock::new();
        let failed = AtomicUsize::new(0);
        let mut calls = 0;
        assert_eq!(
            probe_macos_x86_host_arch(&cached, &failed, || {
                calls += 1;
                None
            }),
            None
        );
        assert_eq!(
            probe_macos_x86_host_arch(&cached, &failed, || {
                calls += 1;
                Some(Arch::Arm64)
            }),
            Some(Arch::Arm64)
        );
        assert_eq!(
            probe_macos_x86_host_arch(&cached, &failed, || {
                calls += 1;
                Some(Arch::X64)
            }),
            Some(Arch::Arm64)
        );
        assert_eq!(calls, 2);
    }

    #[test]
    fn macos_prefers_native_builds_over_universal_and_keeps_fallback() {
        // PhotonCraft v0.9.0's GitHub metadata ships only a universal DMG; both macOS arches fall back to it.
        let mut r =
            crate::release::parse_github_release(include_str!("../tests/fixtures/photoncraft-release.json"), "storytold/photoncraft").unwrap();
        for arch in [Arch::X64, Arch::Arm64] {
            let (asset, kind) = pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).unwrap();
            assert_eq!(asset.name, "photoncraft-0.9.0-macos-universal.dmg");
            assert_eq!(kind, PackageKind::Dmg);
        }

        // Bridge release: native per-arch DMGs outrank universal even when universal is listed first.
        r.assets.extend(release(&["photoncraft-0.9.0-macos-aarch64.dmg", "photoncraft-0.9.0-macos-x86_64.dmg"]).assets);
        for (arch, expected) in [(Arch::Arm64, "photoncraft-0.9.0-macos-aarch64.dmg"), (Arch::X64, "photoncraft-0.9.0-macos-x86_64.dmg")] {
            let (asset, kind) = pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).unwrap();
            assert_eq!(asset.name, expected);
            assert_eq!(kind, PackageKind::Dmg);
        }

        // Per-arch only suite release (post-universal) with the aarch64 spelling, plus CLI zips and checksums.
        let split_suite = release(&[
            "photoncraft-0.10.0-macos-aarch64.dmg",
            "photoncraft-0.10.0-macos-x86_64.dmg",
            "photoncraft-cli-0.10.0-macos-aarch64.zip",
            "photoncraft-cli-0.10.0-macos-x86_64.zip",
            "SHA256SUMS.txt",
        ]);
        for (arch, expected) in [(Arch::Arm64, "photoncraft-0.10.0-macos-aarch64.dmg"), (Arch::X64, "photoncraft-0.10.0-macos-x86_64.dmg")] {
            let (asset, kind) = pick_asset(&split_suite, &["photoncraft"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).unwrap();
            assert_eq!(asset.name, expected);
            assert_eq!(kind, PackageKind::Dmg);
        }

        // Launcher's own per-arch DMGs.
        let launcher_bridge = release(&[
            "sciencecraft-launcher-0.21.0-macos-universal.dmg",
            "sciencecraft-launcher-0.21.0-macos-aarch64.dmg",
            "sciencecraft-launcher-0.21.0-macos-x86_64.dmg",
            "SHA256SUMS.txt",
        ]);
        for (arch, expected) in
            [(Arch::Arm64, "sciencecraft-launcher-0.21.0-macos-aarch64.dmg"), (Arch::X64, "sciencecraft-launcher-0.21.0-macos-x86_64.dmg")]
        {
            let (asset, kind) =
                pick_asset(&launcher_bridge, &["sciencecraft-launcher"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).unwrap();
            assert_eq!(asset.name, expected);
            assert_eq!(kind, PackageKind::Dmg);
        }

        // Legacy macos-arm64 token also outranks universal on Apple Silicon while Intel falls back to universal.
        let arm64_bridge = release(&["photoncraft-0.9.0-macos-universal.dmg", "photoncraft-0.9.0-macos-arm64.dmg"]);
        assert_eq!(
            pick_asset(&arm64_bridge, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg])
                .map(|(a, _)| a.name.as_str()),
            Some("photoncraft-0.9.0-macos-arm64.dmg")
        );
        assert_eq!(
            pick_asset(&arm64_bridge, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::X64 }, &[PackageKind::Dmg])
                .map(|(a, _)| a.name.as_str()),
            Some("photoncraft-0.9.0-macos-universal.dmg")
        );

        // Pin Apple Silicon precedence: aarch64 > arm64 > universal > x86_64.
        let arm_spelling = release(&["photoncraft-0.9.0-macos-arm64.dmg", "photoncraft-0.9.0-macos-aarch64.dmg"]);
        assert_eq!(
            pick_asset(&arm_spelling, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg])
                .map(|(a, _)| a.name.as_str()),
            Some("photoncraft-0.9.0-macos-aarch64.dmg")
        );
        let universal_over_intel = release(&["photoncraft-0.9.0-macos-x86_64.dmg", "photoncraft-0.9.0-macos-universal.dmg"]);
        assert_eq!(
            pick_asset(&universal_over_intel, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg])
                .map(|(a, _)| a.name.as_str()),
            Some("photoncraft-0.9.0-macos-universal.dmg")
        );
        assert_eq!(
            pick_asset(&universal_over_intel, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::X64 }, &[PackageKind::Dmg])
                .map(|(a, _)| a.name.as_str()),
            Some("photoncraft-0.9.0-macos-x86_64.dmg")
        );

        // macOS platform labels distinguish Apple Silicon from Intel.
        assert_eq!(Platform { os: Os::MacOs, arch: Arch::Arm64 }.label(), "macOS ARM64");
        assert_eq!(Platform { os: Os::MacOs, arch: Arch::X64 }.label(), "macOS x64");
    }

    #[test]
    fn artcraft_studio_prefers_per_arch_macos_dmgs_and_refuses_arm_on_intel() {
        let pick = |names: &[&str], arch| {
            let r = release(names);
            pick_asset(&r, &["artcraft"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).map(|(a, _)| a.name.clone())
        };

        // Bridge release with universal first: native per-arch DMGs win.
        let bridge = &["ArtCraft_0.43.0_universal.dmg", "ArtCraft_0.43.0_aarch64.dmg", "ArtCraft_0.43.0_x64.dmg"];
        assert_eq!(pick(bridge, Arch::Arm64).as_deref(), Some("ArtCraft_0.43.0_aarch64.dmg"));
        assert_eq!(pick(bridge, Arch::X64).as_deref(), Some("ArtCraft_0.43.0_x64.dmg"));

        // Per-arch only Studio release (post-universal).
        let split = &["ArtCraft_0.43.0_aarch64.dmg", "ArtCraft_0.43.0_x64.dmg"];
        assert_eq!(pick(split, Arch::Arm64).as_deref(), Some("ArtCraft_0.43.0_aarch64.dmg"));
        assert_eq!(pick(split, Arch::X64).as_deref(), Some("ArtCraft_0.43.0_x64.dmg"));

        // Intel never selects an aarch64-only Studio DMG.
        assert_eq!(pick(&["ArtCraft_0.43.0_aarch64.dmg"], Arch::X64), None);
        assert_eq!(pick(&["ArtCraft_0.43.0_aarch64.dmg"], Arch::Arm64).as_deref(), Some("ArtCraft_0.43.0_aarch64.dmg"));
    }

    #[test]
    fn thermocraft_selects_published_desktop_assets() {
        let release =
            crate::release::parse_github_release(include_str!("../tests/fixtures/thermocraft-release.json"), "storytold/thermocraft").unwrap();
        for (os, kind, expected) in [
            (Os::Windows, PackageKind::Msi, "thermocraft-0.1.0-windows-x64.msi"),
            (Os::MacOs, PackageKind::Dmg, "thermocraft-0.1.0-macos-universal.dmg"),
            (Os::Linux, PackageKind::Flatpak, "thermocraft-0.1.0-linux-x86_64.flatpak"),
        ] {
            let platform = Platform { os, arch: Arch::X64 };
            let (asset, selected) = pick_asset(&release, &["thermocraft"], platform, &[kind]).unwrap();
            assert_eq!(asset.name, expected);
            assert_eq!(selected, kind);
        }
    }

    /// ArtCraft Studio's release fixture resolves the right asset across macOS, Windows, and Linux.
    #[test]
    fn artcraft_studio_selects_published_desktop_assets() {
        let release = crate::release::parse_github_release(include_str!("../tests/fixtures/artcraft-release.json"), "storytold/artcraft").unwrap();
        assert_eq!(release.version, Some(crate::version::Version::new(0, 41, 1)));
        for (os, arch, kind, expected) in [
            (Os::Windows, Arch::X64, PackageKind::Msi, "ArtCraft_0.41.1_x64_en-US.msi"),
            (Os::MacOs, Arch::Arm64, PackageKind::Dmg, "ArtCraft_0.41.1_universal.dmg"),
            (Os::MacOs, Arch::X64, PackageKind::Dmg, "ArtCraft_0.41.1_universal.dmg"),
            (Os::Linux, Arch::X64, PackageKind::AppImage, "artcraft-0.41.1-linux-x86_64.AppImage"),
            (Os::Linux, Arch::X64, PackageKind::Flatpak, "artcraft-0.41.1-linux-x86_64.flatpak"),
            (Os::Linux, Arch::X64, PackageKind::TarGz, "artcraft-0.41.1-linux-x86_64.tar.gz"),
            (Os::Linux, Arch::Arm64, PackageKind::TarGz, "artcraft-0.41.1-linux-aarch64.tar.gz"),
        ] {
            let platform = Platform { os, arch };
            let (asset, selected) = pick_asset(&release, &["artcraft"], platform, &[kind]).unwrap();
            assert_eq!(asset.name, expected);
            assert_eq!(selected, kind);
        }
    }

    #[test]
    fn freebsd_prefers_a_native_package_only_for_its_processor() {
        let assets = release(&["photo-1.0.0-freebsd-x86_64.tar.gz", "photo-1.0.0-freebsd-aarch64.tar.gz", "photo-1.0.0-freebsd-aarch64.pkg"]);
        for (arch, expected) in [(Arch::Arm64, PackageKind::FreeBsdPkg), (Arch::X64, PackageKind::TarGz)] {
            let platform = Platform { os: Os::FreeBsd, arch };
            for kinds in [platform.default_kinds(), platform.download_kinds()] {
                assert_eq!(pick_asset(&assets, &["photo"], platform, kinds).map(|(_, kind)| kind), Some(expected));
            }
        }
    }

    #[test]
    fn freebsd_picks_the_tarball_for_the_processor() {
        // SpectrumCraft v0.10.0's GitHub metadata, trimmed to its FreeBSD tarballs.
        let r =
            crate::release::parse_github_release(include_str!("../tests/fixtures/spectrumcraft-release.json"), "storytold/spectrumcraft").unwrap();
        let pick = |arch| {
            let platform = Platform { os: Os::FreeBsd, arch };
            pick_asset(&r, &["spectrumcraft"], platform, platform.default_kinds()).map(|(a, k)| (a.name.as_str(), k))
        };
        assert_eq!(pick(Arch::X64), Some(("spectrumcraft-0.10.0-freebsd-x86_64.tar.gz", PackageKind::TarGz)));
        assert_eq!(pick(Arch::Arm64), Some(("spectrumcraft-0.10.0-freebsd-aarch64.tar.gz", PackageKind::TarGz)));
        for arch in [Arch::X86, Arch::Riscv64] {
            assert_eq!(pick(arch), None);
        }
        // An x86_64 machine never takes the ARM tarball, nor an ARM machine the x86_64 one.
        let only_arm = release(&["spectrumcraft-0.10.0-freebsd-aarch64.tar.gz"]);
        assert_eq!(pick_asset(&only_arm, &["spectrumcraft"], Platform { os: Os::FreeBsd, arch: Arch::X64 }, &[PackageKind::TarGz]), None);
        let only_x64 = release(&["spectrumcraft-0.10.0-freebsd-x86_64.tar.gz"]);
        assert_eq!(pick_asset(&only_x64, &["spectrumcraft"], Platform { os: Os::FreeBsd, arch: Arch::Arm64 }, &[PackageKind::TarGz]), None);
    }

    #[test]
    fn macos_split_builds_match_the_processor() {
        let r = release(&["photoncraft-0.5.0-macos-arm64.dmg", "photoncraft-0.5.0-macos-x86_64.dmg"]);
        let pick = |arch| pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).map(|(a, _)| a.name.as_str());
        assert_eq!(pick(Arch::X64), Some("photoncraft-0.5.0-macos-x86_64.dmg"));
        assert_eq!(pick(Arch::Arm64), Some("photoncraft-0.5.0-macos-arm64.dmg"));
    }

    #[test]
    fn intel_macos_never_selects_an_arm_only_build() {
        for token in ["macos-aarch64", "macos-arm64"] {
            let name = format!("photoncraft-0.5.0-{token}.dmg");
            let r = release(&[&name]);
            assert_eq!(pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::X64 }, &[PackageKind::Dmg]), None);
            assert_eq!(
                pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg]).map(|(a, _)| a.name.as_str()),
                Some(name.as_str())
            );
        }
    }

    #[test]
    fn apple_silicon_keeps_the_intel_fallback() {
        let r = release(&["photoncraft-0.5.0-macos-x86_64.dmg"]);
        assert_eq!(
            pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg]).map(|(a, _)| a.name.as_str()),
            Some("photoncraft-0.5.0-macos-x86_64.dmg")
        );
        for arch in [Arch::X86, Arch::Riscv64] {
            assert_eq!(pick_asset(&r, &["photoncraft"], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]), None);
        }
    }

    #[test]
    fn asset_names_carry_their_architecture() {
        let arch = |name: &str| parse_asset_name(name, &["photoncraft"]).unwrap().arch();
        assert_eq!(arch("photoncraft-0.5.0-windows-x64.msi"), Some(Arch::X64));
        assert_eq!(arch("photoncraft-0.5.0-windows-x86.msi"), Some(Arch::X86));
        assert_eq!(arch("photoncraft-0.5.0-linux-aarch64.tar.gz"), Some(Arch::Arm64));
        assert_eq!(arch("photoncraft-0.5.0-macos-universal.dmg"), None);
    }

    #[test]
    fn reads_asset_names() {
        let n = parse_asset_name("photoncraft-0.2.0-rc.1-windows-arm64-portable.zip", &["photoncraft"]).unwrap();
        assert_eq!((n.version.as_str(), n.token.as_str(), n.kind), ("0.2.0-rc.1", "windows-arm64", PackageKind::PortableZip));
        let n = parse_asset_name("prismcraft-0.2.1-linux-x86_64.tar.gz", &["petricraft", "prismcraft"]).unwrap();
        assert_eq!((n.stem.as_str(), n.kind), ("prismcraft", PackageKind::TarGz));
        for other in [
            "photoncraft-cli-0.5.0-macos-universal.zip",
            "photoncraft-web-0.5.0.zip",
            "SHA256SUMS.txt",
            "photoncraft-0.5.0-linux-x86_64.AppImage.zsync",
        ] {
            assert_eq!(parse_asset_name(other, &["photoncraft"]), None, "{other}");
        }
        // FitCraft also ships its collaboration server; that tarball is not the app.
        assert_eq!(parse_asset_name("fitcraft-server-0.5.1-linux-x86_64.tar.gz", &["fitcraft"]), None);
        assert!(parse_asset_name("fitcraft-0.5.1-linux-x86_64.tar.gz", &["fitcraft"]).is_some());
    }

    /// Studio's underscore-form MSI and DMG names parse cleanly, including `x86_64` and non-ASCII prefixes.
    #[test]
    fn reads_artcraft_studio_asset_names() {
        let dmg = parse_asset_name("ArtCraft_0.41.1_universal.dmg", &["artcraft"]).unwrap();
        assert_eq!((dmg.version.as_str(), dmg.token.as_str(), dmg.kind), ("0.41.1", "macos-universal", PackageKind::Dmg));

        let x86_64_dmg = parse_asset_name("ArtCraft_0.41.1_x86_64.dmg", &["artcraft"]).unwrap();
        assert_eq!((x86_64_dmg.version.as_str(), x86_64_dmg.token.as_str(), x86_64_dmg.kind), ("0.41.1", "macos-x86_64", PackageKind::Dmg));

        let aarch64_dmg = parse_asset_name("ArtCraft_0.43.0_aarch64.dmg", &["artcraft"]).unwrap();
        assert_eq!((aarch64_dmg.version.as_str(), aarch64_dmg.token.as_str(), aarch64_dmg.kind), ("0.43.0", "macos-aarch64", PackageKind::Dmg));

        let x64_dmg = parse_asset_name("ArtCraft_0.43.0_x64.dmg", &["artcraft"]).unwrap();
        assert_eq!((x64_dmg.version.as_str(), x64_dmg.token.as_str(), x64_dmg.kind), ("0.43.0", "macos-x86_64", PackageKind::Dmg));

        let msi = parse_asset_name("ArtCraft_0.41.1_x64_en-US.msi", &["artcraft"]).unwrap();
        assert_eq!((msi.version.as_str(), msi.token.as_str(), msi.kind), ("0.41.1", "windows-x64", PackageKind::Msi));

        let x86_64_msi = parse_asset_name("ArtCraft_0.41.1_x86_64.msi", &["artcraft"]).unwrap();
        assert_eq!((x86_64_msi.version.as_str(), x86_64_msi.token.as_str(), x86_64_msi.kind), ("0.41.1", "windows-x64", PackageKind::Msi));

        assert_eq!(parse_asset_name("artcrafé_0.41.1_x64.msi", &["artcraft"]), None);
    }

    #[test]
    fn picks_the_native_build_first_and_falls_back_to_emulation() {
        let r = release(PHOTO);
        let pick = |os, arch, kinds: &[PackageKind]| pick_asset(&r, &["photoncraft"], Platform { os, arch }, kinds).map(|(a, _)| a.name.clone());
        assert_eq!(pick(Os::MacOs, Arch::Arm64, &[PackageKind::Dmg]).as_deref(), Some("photoncraft-0.5.0-macos-universal.dmg"));
        assert_eq!(pick(Os::Windows, Arch::X64, &[PackageKind::Msi]).as_deref(), Some("photoncraft-0.5.0-windows-x64.msi"));
        // No arm64 MSI in this release: Windows on ARM runs the x64 build.
        assert_eq!(pick(Os::Windows, Arch::Arm64, &[PackageKind::Msi]).as_deref(), Some("photoncraft-0.5.0-windows-x64.msi"));
        assert_eq!(pick(Os::Linux, Arch::Arm64, &[PackageKind::AppImage]).as_deref(), Some("photoncraft-0.5.0-linux-aarch64.AppImage"));
        assert_eq!(pick(Os::Linux, Arch::Arm64, &[PackageKind::TarGz]), None);
        assert_eq!(pick(Os::Linux, Arch::Riscv64, &[PackageKind::TarGz]).as_deref(), Some("photoncraft-0.5.0-linux-riscv64.tar.gz"));
        assert_eq!(pick(Os::FreeBsd, Arch::X64, &[PackageKind::TarGz]).as_deref(), Some("photoncraft-0.5.0-freebsd-x86_64.tar.gz"));
        // Preference order across kinds.
        assert_eq!(
            pick(Os::Windows, Arch::X64, &[PackageKind::PortableZip, PackageKind::Msi]).as_deref(),
            Some("photoncraft-0.5.0-windows-x64-portable.zip")
        );
        assert_eq!(pick(Os::Windows, Arch::X86, &[PackageKind::PortableZip, PackageKind::Msi]).as_deref(), Some("photoncraft-0.5.0-windows-x86.msi"));

        let p_riscv = Platform { os: Os::Linux, arch: Arch::Riscv64 };
        assert_eq!(
            pick_asset(&r, &["photoncraft"], p_riscv, p_riscv.default_kinds()).map(|(a, _)| a.name.clone()).as_deref(),
            Some("photoncraft-0.5.0-linux-riscv64.tar.gz")
        );
        assert_eq!(
            pick_asset(&r, &["photoncraft"], p_riscv, p_riscv.download_kinds()).map(|(a, _)| a.name.clone()).as_deref(),
            Some("photoncraft-0.5.0-linux-riscv64.tar.gz")
        );
        let r_riscv_deb =
            release(&["photoncraft-0.5.0-linux-riscv64.tar.gz", "photoncraft-0.5.0-linux-riscv64.deb", "photoncraft-0.5.0-linux-riscv64.rpm"]);
        assert_eq!(
            pick_asset(&r_riscv_deb, &["photoncraft"], p_riscv, p_riscv.download_kinds()).map(|(a, _)| a.name.clone()).as_deref(),
            Some("photoncraft-0.5.0-linux-riscv64.deb")
        );
    }

    #[test]
    fn strictly_matches_architecture_for_all_linux_package_formats() {
        let multi_arch_release = release(&[
            "photoncraft-0.5.0-linux-aarch64.AppImage",
            "photoncraft-0.5.0-linux-x86_64.AppImage",
            "photoncraft-0.5.0-linux-aarch64.deb",
            "photoncraft-0.5.0-linux-x86_64.deb",
            "photoncraft-0.5.0-linux-aarch64.rpm",
            "photoncraft-0.5.0-linux-x86_64.rpm",
            "photoncraft-0.5.0-linux-aarch64.pkg.tar.zst",
            "photoncraft-0.5.0-linux-x86_64.pkg.tar.zst",
            "photoncraft-0.5.0-linux-aarch64.flatpak",
            "photoncraft-0.5.0-linux-x86_64.flatpak",
            "photoncraft-0.5.0-linux-aarch64.tar.gz",
            "photoncraft-0.5.0-linux-x86_64.tar.gz",
        ]);

        let p_x64 = Platform { os: Os::Linux, arch: Arch::X64 };
        let p_arm64 = Platform { os: Os::Linux, arch: Arch::Arm64 };

        for kind in [PackageKind::AppImage, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz] {
            let pick_x64 = pick_asset(&multi_arch_release, &["photoncraft"], p_x64, &[kind]).map(|(a, _)| a.name.clone());
            assert!(pick_x64.as_deref().unwrap().contains("linux-x86_64"), "Expected x86_64 asset for {kind:?}, got {pick_x64:?}");

            let pick_arm64 = pick_asset(&multi_arch_release, &["photoncraft"], p_arm64, &[kind]).map(|(a, _)| a.name.clone());
            assert!(pick_arm64.as_deref().unwrap().contains("linux-aarch64"), "Expected aarch64 asset for {kind:?}, got {pick_arm64:?}");
        }

        // On x86_64 Linux, an aarch64-only asset must NEVER match or fall back
        let arm_only_release = release(&[
            "photoncraft-0.5.0-linux-aarch64.AppImage",
            "photoncraft-0.5.0-linux-aarch64.deb",
            "photoncraft-0.5.0-linux-aarch64.rpm",
            "photoncraft-0.5.0-linux-aarch64.pkg.tar.zst",
            "photoncraft-0.5.0-linux-aarch64.flatpak",
            "photoncraft-0.5.0-linux-aarch64.tar.gz",
        ]);
        for kind in [PackageKind::AppImage, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz] {
            assert_eq!(
                pick_asset(&arm_only_release, &["photoncraft"], p_x64, &[kind]),
                None,
                "x86_64 must never match an aarch64 asset for {kind:?}"
            );
        }
    }
    /// Real file lists from community apps' releases, which name their builds in other ways.
    const OTHER_NAMES: &[(&str, &[&str])] = &[
        (
            "camcraft",
            &[
                "camcraft-0.32.0-1-x86_64.pkg.tar.zst",
                "camcraft-0.32.0-linux-x86_64.AppImage",
                "camcraft-0.32.0-macos-arm64.dmg",
                "camcraft-0.32.0-win-x64-setup.exe",
                "camcraft-0.32.0-win-x64.zip",
                "SHA256SUMS.txt",
            ],
        ),
        (
            "cadrs",
            &[
                "cadrs-aarch64-macos.dmg",
                "cadrs-v0.2.12-aarch64-macos.dmg",
                "cadrs-v0.2.12-web.tar.gz",
                "cadrs-v0.2.12-x86_64-linux.tar.gz",
                "cadrs-v0.2.12-x86_64-windows-setup.exe",
                "cadrs-v0.2.12-x86_64-windows.zip",
                "cadrs-v0.2.12-x86_64.AppImage",
                "cadrs-x86_64-windows.zip",
                "cadrs-x86_64.AppImage",
            ],
        ),
        (
            "opencadstudio",
            &[
                "OpenCADStudio-v2026.51-linux-x86_64.AppImage",
                "OpenCADStudio-v2026.51-linux-x86_64.AppImage.zsync",
                "OpenCADStudio-v2026.51-macos-arm64.dmg",
                "OpenCADStudio-v2026.51-web.zip",
                "OpenCADStudio-v2026.51-windows-arm64-installer.msi",
                "OpenCADStudio-v2026.51-windows-x86_64-installer.msi",
                "OpenCADStudio-v2026.51-windows-x86_64-portable.exe",
            ],
        ),
        (
            "mitcad",
            &[
                "Mitcad-0.93.0-macos-arm64.dmg",
                "mitcad-0.93.0-windows-x64.exe",
                "mitcad-0.93.0-windows-x64.zip",
                "Mitcad-0.93.0-x86_64.AppImage",
                "mitcad-browser-2026.1218.733-windows-x64.zip",
            ],
        ),
        (
            "fieldcraft",
            &[
                "fieldcraft-0.11.0-macos-aarch64.dmg",
                "fieldcraft-0.11.0-windows-x64.zip",
                "fieldcraft-cli-0.11.0-macos-aarch64.zip",
                "fieldcraft-windows-x64.zip",
            ],
        ),
        (
            "dutchman",
            &[
                "dutchman-0.6.2-aarch64-apple-darwin.tar.gz",
                "dutchman-0.6.2-macos-universal.dmg",
                "dutchman-0.6.2-x86_64-pc-windows-msvc.msi",
                "dutchman-0.6.2-x86_64-pc-windows-msvc.zip",
                "dutchman-0.6.2-x86_64.AppImage",
                "dutchman-0.6.2.zip",
                "dutchman-plugin-0.6.2.zip",
                "dutchman-x86_64-pc-windows-msvc.msi",
            ],
        ),
    ];

    fn pick(stem: &str, platform: Platform) -> Option<&'static str> {
        let names = OTHER_NAMES.iter().find(|(s, _)| *s == stem).map(|(_, n)| *n)?;
        let r = release(names);
        let picked = pick_asset(&r, &[stem], platform, platform.default_kinds())?.0.name.clone();
        names.iter().copied().find(|n| *n == picked)
    }

    #[test]
    fn other_naming_styles_pick_the_versioned_build_for_each_system() {
        let win = Platform { os: Os::Windows, arch: Arch::X64 };
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        // On Windows an installer comes before a portable zip (default_kinds).
        assert_eq!(pick("camcraft", win), Some("camcraft-0.32.0-win-x64-setup.exe"));
        assert_eq!(pick("camcraft", mac), Some("camcraft-0.32.0-macos-arm64.dmg"));
        assert_eq!(pick("camcraft", linux), Some("camcraft-0.32.0-linux-x86_64.AppImage"));
        assert_eq!(pick("cadrs", win), Some("cadrs-v0.2.12-x86_64-windows-setup.exe"));
        assert_eq!(pick("cadrs", mac), Some("cadrs-v0.2.12-aarch64-macos.dmg"));
        assert_eq!(pick("cadrs", linux), Some("cadrs-v0.2.12-x86_64.AppImage"));
        assert_eq!(pick("opencadstudio", win), Some("OpenCADStudio-v2026.51-windows-x86_64-installer.msi"));
        assert_eq!(
            pick("opencadstudio", Platform { os: Os::Windows, arch: Arch::Arm64 }),
            Some("OpenCADStudio-v2026.51-windows-arm64-installer.msi")
        );
        assert_eq!(pick("mitcad", win), Some("mitcad-0.93.0-windows-x64.exe"));
        // A single portable program counts as the portable build: with only portable formats asked for.
        let ocs = OTHER_NAMES.iter().find(|(s, _)| *s == "opencadstudio").unwrap().1;
        let ocs = release(ocs);
        let portable = pick_asset(&ocs, &["opencadstudio"], win, &[PackageKind::PortableZip]).map(|(a, _)| a.name.as_str());
        assert_eq!(portable, Some("OpenCADStudio-v2026.51-windows-x86_64-portable.exe"));
        assert_eq!(pick("mitcad", linux), Some("Mitcad-0.93.0-x86_64.AppImage"));
        assert_eq!(pick("fieldcraft", win), Some("fieldcraft-0.11.0-windows-x64.zip"));
        // A Rust target triple names the Windows build.
        assert_eq!(pick("dutchman", win), Some("dutchman-0.6.2-x86_64-pc-windows-msvc.msi"));
        assert_eq!(pick("dutchman", mac), Some("dutchman-0.6.2-macos-universal.dmg"));
        assert_eq!(pick("dutchman", linux), Some("dutchman-0.6.2-x86_64.AppImage"));
        let dutch = release(OTHER_NAMES.iter().find(|(s, _)| *s == "dutchman").unwrap().1);
        let portable = pick_asset(&dutch, &["dutchman"], win, &[PackageKind::PortableZip]).map(|(a, _)| a.name.as_str());
        assert_eq!(portable, Some("dutchman-0.6.2-x86_64-pc-windows-msvc.zip"));
    }

    #[test]
    fn other_naming_styles_still_skip_bundles_and_unversioned_copies() {
        for name in [
            "cadrs-v0.2.12-web.tar.gz",
            "cadrs-x86_64-windows.zip",
            "cadrs-x86_64.AppImage",
            "OpenCADStudio-v2026.51-web.zip",
            "mitcad-browser-2026.1218.733-windows-x64.zip",
            "fieldcraft-cli-0.11.0-macos-aarch64.zip",
            "fieldcraft-windows-x64.zip",
            // A zip is only the portable build on Windows.
            "inventcraft-0.6.3-macos-arm64.zip",
        ] {
            let stem = name.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
            assert_eq!(parse_asset_name(name, &[stem.as_str()]), None, "{name}");
        }
    }

    #[test]
    fn other_naming_styles_read_the_version_without_its_v() {
        let parsed = parse_asset_name("cadrs-v0.2.12-x86_64-windows.zip", &["cadrs"]).unwrap();
        assert_eq!((parsed.version.as_str(), parsed.token.as_str(), parsed.kind), ("0.2.12", "windows-x64", PackageKind::PortableZip));
        assert_eq!(parsed.arch(), Some(Arch::X64));
    }

    #[test]
    fn kicads_installers_and_packed_appimage_are_picked() {
        let kicad =
            release(&["kicad-10.0.9-arm64.exe", "kicad-10.0.9-x86_64.AppImage.tar", "kicad-10.0.9-x86_64.exe", "kicad-unified-universal-10.0.9.dmg"]);
        let pick = |os, arch| {
            let platform = Platform { os, arch };
            pick_asset(&kicad, &["kicad"], platform, platform.default_kinds()).map(|(asset, kind)| (asset.name.as_str(), kind))
        };
        assert_eq!(pick(Os::Windows, Arch::X64), Some(("kicad-10.0.9-x86_64.exe", PackageKind::SetupExe)));
        assert_eq!(pick(Os::Windows, Arch::Arm64), Some(("kicad-10.0.9-arm64.exe", PackageKind::SetupExe)));
        assert_eq!(pick(Os::Linux, Arch::X64), Some(("kicad-10.0.9-x86_64.AppImage.tar", PackageKind::AppImage)));
        assert_eq!(pick(Os::Linux, Arch::Arm64), None);

        // Such an .exe may be the bare program: a build that says what it is comes first.
        let both = release(&["cadrs-1.2.0-x64.exe", "cadrs-1.2.0-windows-x64.zip"]);
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        assert_eq!(pick_asset(&both, &["cadrs"], windows, windows.default_kinds()).map(|(_, kind)| kind), Some(PackageKind::PortableZip));
        assert_eq!(build_kind("kicad-x86_64.exe", &["kicad"]), None, "no version");
    }

    /// The slicers' release files, as OrcaSlicer 2.5.4 and PrusaSlicer 2.9.8 name them.
    #[test]
    fn the_slicers_builds_are_picked() {
        let pick = |release: &Release, id: &str, os, arch| {
            let app = crate::CraftApp::by_id(id).unwrap();
            let platform = Platform { os, arch };
            let kinds: Vec<PackageKind> = platform.default_kinds().iter().copied().filter(|k| app.installs(*k)).collect();
            pick_asset(release, &app.stems().collect::<Vec<_>>(), platform, &kinds).map(|(asset, _)| asset.name.clone())
        };
        let orca = release(&[
            "Debug_PDB_V2.5.4_for_developers_only.7z",
            "OrcaSlicer-Linux-flatpak_V2.5.4_x86_64.flatpak",
            "OrcaSlicer_Linux_AppImage_Ubuntu2404_aarch64_V2.5.4.AppImage",
            "OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.4.AppImage",
            "OrcaSlicer_Mac_universal_V2.5.4.dmg",
            "OrcaSlicer_Windows_Installer_V2.5.4_x64.exe",
            "OrcaSlicer_Windows_V2.5.4_arm64_portable.zip",
            "OrcaSlicer_Windows_V2.5.4_x64_portable.zip",
        ]);
        let of_orca = |os, arch| pick(&orca, "orcaslicer", os, arch);
        assert_eq!(of_orca(Os::Windows, Arch::X64).as_deref(), Some("OrcaSlicer_Windows_V2.5.4_x64_portable.zip"));
        assert_eq!(of_orca(Os::Windows, Arch::Arm64).as_deref(), Some("OrcaSlicer_Windows_V2.5.4_arm64_portable.zip"));
        assert_eq!(of_orca(Os::Linux, Arch::X64).as_deref(), Some("OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.4.AppImage"));
        assert_eq!(of_orca(Os::Linux, Arch::Arm64).as_deref(), Some("OrcaSlicer_Linux_AppImage_Ubuntu2404_aarch64_V2.5.4.AppImage"));
        let version = |name| parse_asset_name(name, &["orcaslicer"]).map(|n| n.version);
        assert_eq!(version("OrcaSlicer_Windows_V2.5.4_x64_portable.zip").as_deref(), Some("2.5.4"), "bound to the release's version");
        assert_eq!(version("OrcaSlicer_Windows_Symbols_V2.5.4_x64_portable.zip"), None, "an unknown word");

        let prusa = release(&["PrusaSlicer-2.9.8-setup.exe", "PrusaSlicer-2.9.8.dmg", "PrusaSlicer-2.9.8.zip"]);
        assert_eq!(pick(&prusa, "prusaslicer", Os::Windows, Arch::X64).as_deref(), Some("PrusaSlicer-2.9.8.zip"));
        assert_eq!(pick(&prusa, "prusaslicer", Os::Linux, Arch::X64), None);
        for others in [&["PrusaSlicer-2.9.8.zip"][..], &["PrusaSlicer-2.9.8-setup.exe", "PrusaSlicer-2.9.7.zip"]] {
            assert_eq!(pick(&release(others), "prusaslicer", Os::Windows, Arch::X64), None, "{others:?}");
        }
    }

    /// The release files of DWSIM, LabCraft, Variance and AstroT, as they were on 29 December 2026.
    #[test]
    fn the_science_apps_builds_are_picked() {
        let pick = |id: &str, names: &[&str], os, arch| {
            let app = crate::CraftApp::by_id(id).unwrap();
            let platform = Platform { os, arch };
            let kinds: Vec<PackageKind> = platform.default_kinds().iter().copied().filter(|k| app.installs(*k)).collect();
            pick_asset(&release(names), &app.stems().collect::<Vec<_>>(), platform, &kinds).map(|(asset, kind)| (asset.name.clone(), kind))
        };
        let some = |name: &str, kind| Some((name.to_string(), kind));

        let dwsim = [
            "DWSIM-11.1.0-arm64.dmg",
            "dwsim-11.1.0-linux-x64.tar.gz",
            "DWSIM-11.1.0-win-arm64-setup.exe",
            "dwsim-11.1.0-win-arm64.zip",
            "DWSIM-11.1.0-win-x64-setup.exe",
            "dwsim-11.1.0-win-x64.zip",
            "dwsim-mcp_11.1.0_amd64.deb",
            "dwsim_11.1.0_amd64.deb",
        ];
        assert_eq!(pick("dwsim", &dwsim, Os::Windows, Arch::X64), some(dwsim[5], PackageKind::PortableZip));
        assert_eq!(pick("dwsim", &dwsim, Os::Windows, Arch::Arm64), some(dwsim[3], PackageKind::PortableZip));
        assert_eq!(pick("dwsim", &dwsim, Os::MacOs, Arch::Arm64), None);

        let labcraft = [
            "labcraft-0.8.0-linux-x64.tar.gz",
            "labcraft-0.8.0-windows-x64.msi",
            "labcraft-0.8.0-windows-x64.zip",
            "labcraft-web-0.8.0.zip",
            "labcraft-windows-x64.msi",
        ];
        assert_eq!(pick("labcraft", &labcraft, Os::Windows, Arch::X64), some(labcraft[2], PackageKind::PortableZip));

        // Variance's .exe is the bare program: running it as an installer would only open it.
        let variance =
            ["Variance-0.5.0-linux-x64.tar.gz", "Variance-0.5.0-macos-arm64.dmg", "Variance-0.5.0-windows-x64.exe", "Variance-0.5.0-windows-x64.zip"];
        assert_eq!(pick("variance", &variance, Os::Windows, Arch::X64), some(variance[3], PackageKind::PortableZip));
        assert_eq!(pick("variance", &variance, Os::MacOs, Arch::Arm64), None);

        let openradview = [
            "OpenRadView-1.4.0-macos-arm64-standard.dmg",
            "OpenRadView-1.4.0-macos-arm64-standard.zip",
            "OpenRadView-1.4.0-source-faed2a3082b9.tar.gz",
            "OpenRadView-1.4.0-windows-x64-setup.exe",
            "OpenRadView-1.4.0-x86_64-pc-windows-msvc.zip",
            "OpenRadView-1.4.0-x86_64-unknown-linux-gnu.tar.gz",
            "openradview_1.4.0_amd64.deb",
        ];
        assert_eq!(pick("openradview", &openradview, Os::Windows, Arch::X64), some(openradview[4], PackageKind::PortableZip));
        assert_eq!(pick("openradview", &openradview, Os::MacOs, Arch::Arm64), None);
        assert_eq!(pick("openradview", &openradview, Os::Linux, Arch::X64), None);

        // AstroT's .msi is for all users, so the portable build is taken although the .msi comes first.
        let astrot = [
            "AstroT-1.3.0-aarch64.AppImage",
            "AstroT-1.3.0-linux-arm64.deb",
            "AstroT-1.3.0-linux-x86_64.deb",
            "AstroT-1.3.0-macos-arm64-portable.zip",
            "AstroT-1.3.0-macos-arm64.dmg",
            "AstroT-1.3.0-windows-arm64-portable.zip",
            "AstroT-1.3.0-windows-arm64.msi",
            "AstroT-1.3.0-windows-x86_64-portable.zip",
            "AstroT-1.3.0-windows-x86_64.msi",
            "AstroT-1.3.0-x86_64.AppImage",
        ];
        assert_eq!(pick("astrot", &astrot, Os::Windows, Arch::X64), some(astrot[7], PackageKind::PortableZip));
        assert_eq!(pick("astrot", &astrot, Os::Windows, Arch::Arm64), some(astrot[5], PackageKind::PortableZip));
        assert_eq!(pick("astrot", &astrot, Os::Linux, Arch::X64), some(astrot[9], PackageKind::AppImage));
        assert_eq!(pick("astrot", &astrot, Os::MacOs, Arch::Arm64), None);
    }

    /// ConstructCraft v0.18.1's release files. Its .msi is for all users, so the portable build is taken,
    /// and the copies without a version are passed over.
    #[test]
    fn constructcrafts_builds_are_picked() {
        let app = crate::CraftApp::by_id("constructcraft").unwrap();
        let files = release(&[
            "constructcraft-aarch64-apple-darwin.dmg",
            "constructcraft-aarch64.AppImage",
            "constructcraft-v0.18.1-aarch64-apple-darwin.dmg",
            "constructcraft-v0.18.1-aarch64-apple-darwin.tar.gz",
            "constructcraft-v0.18.1-aarch64-unknown-linux-gnu.tar.gz",
            "constructcraft-v0.18.1-aarch64.AppImage",
            "constructcraft-v0.18.1-x86_64-apple-darwin.dmg",
            "constructcraft-v0.18.1-x86_64-apple-darwin.tar.gz",
            "constructcraft-v0.18.1-x86_64-pc-windows-msvc.zip",
            "constructcraft-v0.18.1-x86_64-unknown-linux-gnu.tar.gz",
            "constructcraft-v0.18.1-x86_64.AppImage",
            "constructcraft-v0.18.1-x86_64.msi",
            "constructcraft-v0.18.1-x86_64.msixupload",
            "constructcraft-x86_64-apple-darwin.dmg",
            "constructcraft-x86_64.AppImage",
            "constructcraft-x86_64.msi",
            "constructcraft_0.18.1_amd64.deb",
            "constructcraft_0.18.1_arm64.deb",
            "constructcraft_amd64.deb",
            "constructcraft_arm64.deb",
            "SHA256SUMS.txt",
        ]);
        let pick = |os, arch| {
            let platform = Platform { os, arch };
            let kinds: Vec<PackageKind> = platform.default_kinds().iter().copied().filter(|k| app.installs(*k)).collect();
            pick_asset(&files, &app.stems().collect::<Vec<_>>(), platform, &kinds).map(|(asset, kind)| (asset.name.as_str(), kind))
        };
        let zip = Some(("constructcraft-v0.18.1-x86_64-pc-windows-msvc.zip", PackageKind::PortableZip));
        assert_eq!(pick(Os::Windows, Arch::X64), zip);
        assert_eq!(pick(Os::Linux, Arch::X64), Some(("constructcraft-v0.18.1-x86_64.AppImage", PackageKind::AppImage)));
        assert_eq!(pick(Os::Linux, Arch::Arm64), Some(("constructcraft-v0.18.1-aarch64.AppImage", PackageKind::AppImage)));
    }

    /// CNC Craft v0.7.3-beta's release files. Its setup.exe is for this account and its .msi for all
    /// users, so the setup.exe is taken, though an .msi otherwise comes first.
    #[test]
    fn cnc_crafts_per_user_installer_and_appimage_are_picked() {
        let app = crate::CraftApp::by_id("cnc-craft").unwrap();
        let files = release(&[
            "CNC.Craft-0.7.3-1.x86_64.rpm",
            "CNC.Craft-0.7.3-1.x86_64.rpm.sig",
            "CNC.Craft_0.7.3_aarch64.app.tar.gz",
            "CNC.Craft_0.7.3_aarch64.dmg",
            "CNC.Craft_0.7.3_amd64.AppImage",
            "CNC.Craft_0.7.3_amd64.AppImage.sig",
            "CNC.Craft_0.7.3_amd64.deb",
            "CNC.Craft_0.7.3_x64-setup.exe",
            "CNC.Craft_0.7.3_x64-setup.exe.sig",
            "CNC.Craft_0.7.3_x64.app.tar.gz",
            "CNC.Craft_0.7.3_x64.dmg",
            "CNC.Craft_0.7.3_x64_en-US.msi",
            "CNC.Craft_0.7.3_x64_en-US.msi.sig",
            "latest.json",
        ]);
        let pick = |os, arch| {
            let platform = Platform { os, arch };
            let kinds: Vec<PackageKind> = platform.default_kinds().iter().copied().filter(|k| app.installs(*k)).collect();
            pick_asset(&files, &app.stems().collect::<Vec<_>>(), platform, &kinds).map(|(asset, kind)| (asset.name.as_str(), kind))
        };
        assert_eq!(pick(Os::Windows, Arch::X64), Some(("CNC.Craft_0.7.3_x64-setup.exe", PackageKind::SetupExe)));
        assert_eq!(pick(Os::Linux, Arch::X64), Some(("CNC.Craft_0.7.3_amd64.AppImage", PackageKind::AppImage)));
        assert_eq!(pick(Os::MacOs, Arch::Arm64), None);
    }

    /// RustGIS publishes its command line tool, agent bundles, Python wheels and phone apps beside the app.
    #[test]
    fn only_rustgis_itself_is_picked_from_its_mixed_release() {
        let gis = release(&[
            "rustgis-0.12.0-1.x86_64.rpm",
            "RustGIS-0.12.0-android-arm64.apk",
            "rustgis-0.12.0-cp312-abi3-win_amd64.whl",
            "RustGIS-0.12.0-linux-x86_64.AppImage",
            "RustGIS-0.12.0-macos-aarch64.dmg",
            "RustGIS-0.12.0-macos-x86_64.dmg",
            "RustGIS-0.12.0-web.zip",
            "RustGIS-0.12.0-windows-aarch64-setup.exe",
            "RustGIS-0.12.0-windows-aarch64.msi",
            "RustGIS-0.12.0-windows-x86_64-portable.zip",
            "RustGIS-0.12.0-windows-x86_64-setup.exe",
            "RustGIS-0.12.0-windows-x86_64.msi",
            "rustgis-0.12.0.tar.gz",
            "rustgis-cli-0.12.0-macos-aarch64.tar.gz",
            "rustgis-mcp-0.12.0-windows-x86_64.mcpb",
            "rustgis_0.12.0_amd64.deb",
        ]);
        let pick =
            |os, arch, kinds: &[PackageKind]| pick_asset(&gis, &["rustgis"], Platform { os, arch }, kinds).map(|(asset, _)| asset.name.clone());
        let default = |os, arch| pick(os, arch, Platform { os, arch }.default_kinds());
        assert_eq!(default(Os::Windows, Arch::X64).as_deref(), Some("RustGIS-0.12.0-windows-x86_64.msi"));
        assert_eq!(default(Os::Windows, Arch::Arm64).as_deref(), Some("RustGIS-0.12.0-windows-aarch64.msi"));
        assert_eq!(pick(Os::Windows, Arch::X64, &[PackageKind::PortableZip]).as_deref(), Some("RustGIS-0.12.0-windows-x86_64-portable.zip"));
        assert_eq!(default(Os::MacOs, Arch::Arm64).as_deref(), Some("RustGIS-0.12.0-macos-aarch64.dmg"));
        assert_eq!(default(Os::MacOs, Arch::X64).as_deref(), Some("RustGIS-0.12.0-macos-x86_64.dmg"));
        assert_eq!(pick(Os::Linux, Arch::X64, &[PackageKind::AppImage]).as_deref(), Some("RustGIS-0.12.0-linux-x86_64.AppImage"));
    }

    #[test]
    fn unversioned_and_tar_xz_windows_builds_are_picked_when_nothing_else_fits() {
        let win = Platform { os: Os::Windows, arch: Arch::X64 };
        let kinds = [PackageKind::PortableZip];
        let inge = release(&[
            "IngeTrazo-0.6.6-x86_64.AppImage",
            "IngeTrazo-0.6.6-macos-arm64.dmg",
            "IngeTrazo-ejemplos.zip",
            "ingetrazo-setup-v0.6.6.exe",
            "ingetrazo-windows.zip",
        ]);
        assert_eq!(pick_asset(&inge, &["ingetrazo"], win, &kinds).map(|(a, _)| a.name.as_str()), Some("ingetrazo-windows.zip"));
        let invent = release(&["InventCraft-0.6.4-setup.exe", "InventCraft-0.6.4-windows-x64.tar.xz", "InventCraft-0.6.4-x86_64.AppImage"]);
        assert_eq!(pick_asset(&invent, &["inventcraft"], win, &kinds).map(|(a, _)| a.name.as_str()), Some("InventCraft-0.6.4-windows-x64.tar.xz"));
        // A versioned build always wins over an unversioned copy of it.
        let both = release(&["fieldcraft-windows-x64.zip", "fieldcraft-0.11.0-windows-x64.zip"]);
        assert_eq!(pick_asset(&both, &["fieldcraft"], win, &kinds).map(|(a, _)| a.name.as_str()), Some("fieldcraft-0.11.0-windows-x64.zip"));
        // Unversioned names never read as versioned, so the install-time version check is unchanged.
        assert_eq!(parse_asset_name("ingetrazo-windows.zip", &["ingetrazo"]), None);
        // Examples, other systems' zips and installers stay out.
        assert_eq!(pick_asset(&release(&["IngeTrazo-ejemplos.zip"]), &["ingetrazo"], win, &kinds), None);
        assert_eq!(unversioned_asset("cadrs-x86_64-macos.zip", &["cadrs"]), None);
    }

    /// Meshroom publishes a complete build and one without AliceVision: only the complete one is
    /// installed, also when it is missing from a release or listed last.
    #[test]
    fn only_meshrooms_complete_windows_build_is_picked() {
        let names = [
            "Meshroom-2026.1.0-linux-full.tar.gz",
            "Meshroom-2026.1.0-linux.tar.gz",
            "Meshroom-2026.1.0-windows.zip",
            "Meshroom-2026.1.0-windows-full.zip",
        ];
        let pick = |names: &[&str], os, arch| {
            let platform = Platform { os, arch };
            pick_asset(&release(names), &["meshroom"], platform, platform.default_kinds()).map(|(a, kind)| (a.name.clone(), kind))
        };
        assert_eq!(pick(&names, Os::Windows, Arch::X64), Some((names[3].to_string(), PackageKind::PortableZip)));
        assert_eq!(pick(&names[..3], Os::Windows, Arch::X64), None);
        assert_eq!(pick(&names, Os::Linux, Arch::X64), None);
        assert_eq!(parse_asset_name(names[3], &["meshroom"]).map(|n| n.version), Some("2026.1.0".to_string()));
    }

    /// The apps' real `setup.exe` names read as Windows installers, with their versions; a
    /// portable program, an unversioned copy and a CLI do not.
    #[test]
    fn setup_exe_installers_are_read_with_their_versions() {
        let read = |name: &str, stem: &str| parse_asset_name(name, &[stem]).map(|n| (n.kind, n.version, n.token));
        let setup = |version: &str| Some((PackageKind::SetupExe, version.to_string(), "windows-x64".to_string()));
        assert_eq!(read("InventCraft-0.6.4-setup.exe", "inventcraft"), setup("0.6.4"));
        assert_eq!(read("ingetrazo-setup-v0.6.6.exe", "ingetrazo"), setup("0.6.6"));
        assert_eq!(read("camcraft-0.32.0-win-x64-setup.exe", "camcraft"), setup("0.32.0"));
        assert_eq!(read("cadrs-v0.2.12-x86_64-windows-setup.exe", "cadrs"), setup("0.2.12"));
        assert_eq!(read("mitcad-0.93.0-windows-x64.exe", "mitcad"), setup("0.93.0"));
        assert_eq!(read("cadrs-x86_64-windows-setup.exe", "cadrs"), None, "unversioned copy");
        assert_eq!(read("PureCutCNC_0.7.1_x64-setup.exe", "purecutcnc"), setup("0.7.1"));
        assert_eq!(read("canvas-demo.exe", "kopercad"), None);
        assert_ne!(read("OpenCADStudio-v2026.52-windows-x86_64-portable.exe", "opencadstudio").map(|r| r.0), Some(PackageKind::SetupExe));
        // On Windows an installer is preferred to a portable zip, after an MSI.
        let win = Platform { os: Os::Windows, arch: Arch::X64 };
        let both = release(&["camcraft-0.32.0-win-x64-setup.exe", "camcraft-0.32.0-win-x64.zip"]);
        assert_eq!(
            pick_asset(&both, &["camcraft"], win, win.default_kinds()).map(|(a, _)| a.name.as_str()),
            Some("camcraft-0.32.0-win-x64-setup.exe")
        );
    }
}
