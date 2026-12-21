//! Releases read from a publisher's own download server instead of GitHub: Blender's
//! `download.blender.org/release/`, which lists one `Blender<major>.<minor>/` folder per series
//! and, in each, the builds (`blender-<version>-<os>-<arch>.<ext>`) with their sizes and one
//! `blender-<version>.sha256` with every build's checksum.
//!
//! Everything here is untrusted input, as from GitHub: names must be plain file names, sizes and
//! checksums must look like sizes and checksums, and a build without a checksum is left out, so
//! every download is still checked before it is installed.

use crate::release::{Asset, Release, valid_file_name};
use crate::version::{self, Version};

/// The only download server whose layout this module reads.
pub const BLENDER_INDEX: &str = "https://download.blender.org/release/";

/// Largest listing or checksum file read (Blender's series folders are a few kB).
pub const MAX_LISTING_BYTES: usize = 1024 * 1024;

/// One file in a folder listing: its name and size in bytes (0 when the listing says `-`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    pub size: u64,
}

/// The entries of an Apache or nginx folder listing: each `<a href="name">…</a>  date  size` line.
/// Folders keep their trailing `/`. Links that leave the folder (`../`, absolute or with a query)
/// are skipped.
pub fn listing(html: &str) -> Vec<Listed> {
    html.lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once("<a href=\"")?;
            let (href, after) = rest.split_once('"')?;
            let name = href.strip_suffix('/').unwrap_or(href);
            if !valid_file_name(name) || name == ".." {
                return None;
            }
            let size = after.rsplit_once("</a>").map_or("", |(_, tail)| tail).split_whitespace().last().and_then(|s| s.parse().ok()).unwrap_or(0);
            Some(Listed { name: href.to_string(), size })
        })
        .collect()
}

/// The newest series folder (`Blender5.3/`) in the server's top listing.
pub fn newest_series(entries: &[Listed]) -> Option<&str> {
    entries
        .iter()
        .filter_map(|e| {
            let series = e.name.strip_prefix("Blender")?.strip_suffix('/')?;
            let (major, minor) = series.split_once('.')?;
            Some(((major.parse::<u64>().ok()?, minor.parse::<u64>().ok()?), e.name.as_str()))
        })
        .max_by_key(|(key, _)| *key)
        .map(|(_, name)| name)
}

/// The newest version any build in a series folder is named for, read with the same rules as
/// GitHub release files ([`crate::platform::parse_asset_name`]).
pub fn newest_version(entries: &[Listed], stems: &[&str]) -> Option<Version> {
    entries
        .iter()
        .filter_map(|e| crate::platform::parse_asset_name(&e.name, stems))
        .filter_map(|parsed| version::parse(&parsed.version))
        .filter(|v| v.pre.is_empty())
        .max()
}

/// `<hash>  <name>` lines, as `sha256sum` writes them, with only well-formed hashes kept.
pub fn sums(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let (hash, name) = line.trim().split_once(char::is_whitespace)?;
            let name = name.trim_start().trim_start_matches('*');
            (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && valid_file_name(name))
                .then(|| (hash.to_ascii_lowercase(), name.to_string()))
        })
        .collect()
}

/// The checksum file of `version` in its series folder (`blender-5.3.1.sha256`).
pub fn sums_name(stem: &str, version: &Version) -> String {
    format!("{stem}-{version}.sha256")
}

/// The release of `version` in the series folder at `folder_url` (ending in `/`): every listed
/// build of that version that has a size and a checksum. Its tag is `v<version>`.
pub fn release(folder_url: &str, version: &Version, entries: &[Listed], sums: &[(String, String)], stems: &[&str]) -> Release {
    let assets = entries
        .iter()
        .filter(|e| e.size > 0)
        .filter(|e| crate::platform::parse_asset_name(&e.name, stems).is_some_and(|p| version::parse(&p.version).as_ref() == Some(version)))
        .filter_map(|e| {
            let (hash, _) = sums.iter().find(|(_, name)| *name == e.name)?;
            Some(Asset { name: e.name.clone(), size: e.size, url: format!("{folder_url}{}", e.name), sha256: Some(hash.clone()) })
        })
        .collect();
    Release {
        tag: format!("v{version}"),
        version: Some(version.clone()),
        name: format!("{version}"),
        published_at: None,
        html_url: folder_url.to_string(),
        notes: String::new(),
        prerelease: false,
        assets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{Arch, Os, Platform, pick_asset};

    const TOP: &str = r#"<html><body><h1>Index of /release/</h1><hr><pre><a href="../">../</a>
<a href="Blender4.5/">Blender4.5/</a>                                        10-Dec-2026 09:00                   -
<a href="Blender5.10/">Blender5.10/</a>                                      01-Jan-2026 09:00                   -
<a href="Blender5.3/">Blender5.3/</a>                                        15-Dec-2026 08:50                   -
<a href="BlenderBenchmark2.0/">BlenderBenchmark2.0/</a>                      01-Jan-2020 09:00                   -
<a href="https://elsewhere.example/Blender9.9/">x</a>
</pre></body></html>"#;

    const SERIES: &str = r#"<pre><a href="../">../</a>
<a href="blender-5.3.0-windows-x64.msi">blender-5.3.0-windows-x64.msi</a>                      01-Dec-2026 10:07           383000000
<a href="blender-5.3.0-windows-x64.zip">blender-5.3.0-windows-x64.zip</a>                      01-Dec-2026 10:07           425000000
<a href="blender-5.3.1-linux-x64.tar.xz">blender-5.3.1-linux-x64.tar.xz</a>                     08-Dec-2026 10:06           405880728
<a href="blender-5.3.1-macos-arm64.dmg">blender-5.3.1-macos-arm64.dmg</a>                      08-Dec-2026 10:04           359925342
<a href="blender-5.3.1-windows-x64.msi">blender-5.3.1-windows-x64.msi</a>                      08-Dec-2026 10:07           383569920
<a href="blender-5.3.1-windows-x64.msix">blender-5.3.1-windows-x64.msix</a>                     08-Dec-2026 10:03           443511146
<a href="blender-5.3.1-windows-x64.zip">blender-5.3.1-windows-x64.zip</a>                      08-Dec-2026 10:09           425321584
<a href="blender-5.3.1-windows-arm64.zip">blender-5.3.1-windows-arm64.zip</a>                    08-Dec-2026 10:10           302497994
<a href="blender-5.3.1.sha256">blender-5.3.1.sha256</a>                               08-Dec-2026 10:01                 777
</pre>"#;

    const SUMS: &str = "7fee8f729b655c758097c70800d0e9c582f7308b6c619647d1cf0bfbe423e8b0  blender-5.3.1-windows-x64.msi
7545c1e6e505297e8ba63d2cd6939daeba6c90c91946a8f6b7ef741e334b8005  blender-5.3.1-windows-x64.zip
06033f8b57a87dc29cd93ad0046cb9b8aabfdcc7f03414bf31d652670da7288f  blender-5.3.1-macos-arm64.dmg
not-a-hash  blender-5.3.1-windows-arm64.zip
";

    #[test]
    fn the_newest_series_is_read_as_numbers_not_text() {
        assert_eq!(newest_series(&listing(TOP)), Some("Blender5.10/"));
    }

    #[test]
    fn the_newest_stable_build_of_a_series_becomes_a_checked_release() {
        let entries = listing(SERIES);
        let version = newest_version(&entries, &["blender"]).unwrap();
        assert_eq!(version.to_string(), "5.3.1");
        let folder = format!("{BLENDER_INDEX}Blender5.3/");
        let r = release(&folder, &version, &entries, &sums(SUMS), &["blender"]);
        let names: Vec<&str> = r.assets.iter().map(|a| a.name.as_str()).collect();
        // Only this version's builds that have a checksum: not 5.3.0, not the unchecked arm64 zip.
        assert_eq!(names, ["blender-5.3.1-macos-arm64.dmg", "blender-5.3.1-windows-x64.msi", "blender-5.3.1-windows-x64.zip"]);
        let zip = r.assets.iter().find(|a| a.name.ends_with(".zip")).unwrap();
        assert!(zip.url.starts_with(&folder) && zip.size > 0 && zip.sha256.is_some());
        let win = Platform { os: Os::Windows, arch: Arch::X64 };
        let picked = pick_asset(&r, &["blender"], win, &[crate::PackageKind::PortableZip]).map(|(a, _)| a.name.as_str());
        assert_eq!(picked, Some("blender-5.3.1-windows-x64.zip"));
    }

    #[test]
    fn links_that_leave_the_folder_are_not_files() {
        let names: Vec<String> = listing(
            r#"<a href="../">../</a>
<a href="/etc/passwd">x</a>  1
<a href="a/../../b.zip">x</a>  1
<a href="ok.zip?x=1">x</a>  1"#,
        )
        .into_iter()
        .map(|l| l.name)
        .collect();
        assert!(names.is_empty(), "{names:?}");
    }
}
