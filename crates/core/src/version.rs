//! Versions: release tags (`v0.5.0`), installed versions from many sources, and ordering.

use std::cmp::Ordering;

pub use semver::Version;

/// Reads a version from a tag or an installed-version string.
///
/// Accepts `v0.5.0`, `0.5.0`, PrusaSlicer's `version_2.9.8`, `0.2.0-rc.1`, Debian's `0.2.0~rc.1-1`, and the two-part `0.5`
/// some platforms report. Build metadata is kept but never affects ordering.
pub fn parse(text: &str) -> Option<Version> {
    let t = text.trim();
    let t = t.strip_prefix("artcraft-v").or_else(|| t.strip_prefix("version_")).unwrap_or(t);
    let t = t.strip_prefix(['v', 'V']).unwrap_or(t);
    if t.is_empty() || t.len() > 64 {
        return None;
    }
    // Debian/RPM spell pre-releases with `~` and append a package revision after `-`.
    let debianish = t.contains('~');
    let t = if debianish { t.split_once('-').map_or(t, |(v, _)| v).replace('~', "-") } else { t.to_string() };
    if let Ok(v) = Version::parse(&t) {
        return Some(v);
    }
    // `0.5` → `0.5.0`, and `2027.01` or `2027.01.1` → `2027.1.0`, `2027.1.1`: SemVer allows no
    // leading zero, but a project that numbers by month (MeshLab) writes one.
    let (core, rest) = match t.find(['-', '+']) {
        Some(i) => t.split_at(i),
        None => (t.as_str(), ""),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if !parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let numbers = parts.iter().map(|p| p.parse::<u64>().ok()).collect::<Option<Vec<_>>>()?;
    let (major, minor, patch) = match numbers.as_slice() {
        [major, minor] => (major, minor, &0),
        [major, minor, patch] => (major, minor, patch),
        _ => return None,
    };
    Version::parse(&format!("{major}.{minor}.{patch}{rest}")).ok()
}

/// Reads a version as a system package manager reports it, dropping what the packaging adds:
/// an epoch (`1:`), the package revision (`-1`, `-2.fc40`), Debian's `~` pre-release spelling, and
/// a VCS snapshot suffix (`0.3.0.r47.g47f9306` from an AUR `-git` package, read as `0.3.0`).
pub fn parse_package(text: &str) -> Option<Version> {
    let t = text.trim();
    // Epoch.
    let t = match t.split_once(':') {
        Some((epoch, rest)) if !epoch.is_empty() && epoch.bytes().all(|b| b.is_ascii_digit()) => rest,
        _ => t,
    };
    // Package revision: whatever follows the last '-' when the part before it is a version.
    let t = match t.rsplit_once('-') {
        Some((upstream, rev)) if !rev.is_empty() && rev.starts_with(|c: char| c.is_ascii_digit()) && upstream.contains('.') => upstream,
        _ => t,
    };
    let t = t.replace('~', "-");
    if let Some(v) = parse(&t) {
        return Some(v);
    }
    // VCS snapshots and other suffixes: the leading X.Y.Z.
    let core: String = t.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let parts: Vec<&str> = core.split('.').filter(|p| !p.is_empty()).take(3).collect();
    match parts.as_slice() {
        [a, b, c] => Version::parse(&format!("{a}.{b}.{c}")).ok(),
        [a, b] => Version::parse(&format!("{a}.{b}.0")).ok(),
        // Text around the version, as in `--version` output (`PhotonCraft 0.5.0 (abc, 2026)`):
        // the first `X.Y.Z` run anywhere.
        _ => first_xyz(&t),
    }
}

/// The first `major.minor.patch` run anywhere in `text`.
fn first_xyz(text: &str) -> Option<Version> {
    let bytes = text.as_bytes();
    for start in 0..bytes.len() {
        if !bytes.get(start).is_some_and(u8::is_ascii_digit) || (start > 0 && bytes.get(start - 1).is_some_and(u8::is_ascii_digit)) {
            continue;
        }
        let Some((major, i)) = digits(text, start) else { continue };
        if bytes.get(i) != Some(&b'.') {
            continue;
        }
        let Some((minor, j)) = digits(text, i + 1) else { continue };
        if bytes.get(j) != Some(&b'.') {
            continue;
        }
        let Some((patch, _)) = digits(text, j + 1) else { continue };
        return Some(Version::new(major, minor, patch));
    }
    None
}

/// Whether the version a program stamps on itself (its Windows `ProductVersion`) says it is
/// `wanted`: the same version, or, from a program that stamps only `major.minor` (Blender's
/// `5.3`), a stable release of that series (`5.3.1`). A .NET program adds the commit it was built
/// from (DWSIM's `11.1.0+9337133…`), which a release named without one can't confirm or deny.
pub fn stamped_matches(stamped: &str, wanted: &Version) -> bool {
    let stamped = stamped.trim();
    if parse(stamped).is_some_and(|v| v == *wanted || (wanted.build.is_empty() && compare(&v, wanted) == Ordering::Equal)) {
        return true;
    }
    let mut parts = stamped.split('.');
    let (Some(major), Some(minor), None) = (parts.next(), parts.next(), parts.next()) else { return false };
    let number = |p: &str| (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse::<u64>().ok()).flatten();
    wanted.pre.is_empty() && number(major) == Some(wanted.major) && number(minor) == Some(wanted.minor)
}

/// Whether the program unpacked from the portable build `file` of `app` may be installed as version
/// `wanted`, by the version it stamps on itself: [`stamped_matches`], also with the app's name in
/// front (`PrusaSlicer-2.9.8`). Some programs stamp none (FieldCraft, PCBCraft, OrcaSlicer): then the
/// checked download's own name must give that version. A stamp of another version is never accepted.
pub fn stamp_accepted(app: &crate::CraftApp, file: &str, stamped: Option<&str>, wanted: &Version) -> bool {
    match stamped.map(str::trim).filter(|s| !s.is_empty()) {
        Some(stamped) => {
            let bare = stamped.strip_prefix(app.name).and_then(|rest| rest.strip_prefix('-')).unwrap_or(stamped);
            stamped_matches(bare, wanted)
        }
        None => {
            let stems: Vec<&str> = app.stems().collect();
            crate::platform::parse_asset_name(file, &stems).is_some_and(|name| parse(&name.version).as_ref() == Some(wanted))
        }
    }
}

/// A run of ASCII digits from `from`, as a number and the index just past it.
fn digits(text: &str, from: usize) -> Option<(u64, usize)> {
    let bytes = text.as_bytes();
    let mut end = from;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    if end == from {
        return None;
    }
    text.get(from..end)?.parse().ok().map(|n| (n, end))
}

/// A version that's a plain `X.Y.Z` with no pre-release suffix.
pub fn is_stable(v: &Version) -> bool {
    v.pre.is_empty()
}

/// Orders by precedence, ignoring build metadata.
pub fn compare(a: &Version, b: &Version) -> Ordering {
    a.cmp_precedence(b)
}

/// True when `latest` is newer than `installed`.
pub fn is_newer(latest: &Version, installed: &Version) -> bool {
    compare(latest, installed) == Ordering::Greater
}

/// Platforms that only record `X.Y.Z` (the MSI `ProductVersion`, `CFBundleShortVersionString`)
/// drop a pre-release suffix. A numeric-only installed version therefore counts as current when it
/// matches a pre-release's numbers, rather than nagging forever.
pub fn is_update(latest: &Version, installed: &Version) -> bool {
    if installed.pre.is_empty()
        && !latest.pre.is_empty()
        && (latest.major, latest.minor, latest.patch) == (installed.major, installed.minor, installed.patch)
    {
        return false;
    }
    is_newer(latest, installed)
}

#[cfg(test)]
mod stamped_tests {
    use super::*;

    /// Blender stamps `5.3` on every 5.3.x build; a full stamp must still be the exact version.
    #[test]
    fn a_series_stamp_matches_its_releases_and_a_full_stamp_only_itself() {
        let v531 = parse("5.3.1").unwrap();
        assert!(stamped_matches("5.3", &v531));
        assert!(stamped_matches("5.3.1", &v531));
        assert!(!stamped_matches("5.3.0", &v531), "a full stamp of another patch");
        assert!(!stamped_matches("5.2", &v531), "another series");
        assert!(!stamped_matches("5", &v531));
        assert!(!stamped_matches("5.3", &parse("5.3.1-rc.1").unwrap()), "a pre-release needs its full stamp");
    }

    /// DWSIM 11.1.0 stamps its commit after the version; a release that names a build still needs that build.
    #[test]
    fn a_commit_after_the_stamped_version_does_not_matter_unless_the_release_names_one() {
        let stamp = "11.1.0+933713306e8374e68860dec32e16bcc72e1c9eae";
        assert!(stamped_matches(stamp, &parse("v11.1.0").unwrap()));
        assert!(!stamped_matches(stamp, &parse("v11.1.1").unwrap()));
        assert!(!stamped_matches(stamp, &parse("v11.1.0-rc.1").unwrap()));
        assert!(!stamped_matches("1.2.3+build.b", &parse("1.2.3+build.a").unwrap()));
        assert!(!stamped_matches("1.2.3", &parse("1.2.3+build.a").unwrap()));
    }

    /// FieldCraft, PCBCraft and OrcaSlicer stamp no version on their programs: the download's name
    /// decides then. PrusaSlicer stamps its name before the version. Another version never passes.
    #[test]
    fn a_program_without_a_stamp_goes_by_its_downloads_name() {
        let accepted = |id, file, stamped, wanted| stamp_accepted(crate::CraftApp::by_id(id).unwrap(), file, stamped, &parse(wanted).unwrap());
        for (id, file, version) in [
            ("fieldcraft", "fieldcraft-0.11.0-windows-x64.zip", "0.11.0"),
            ("pcbcraft", "pcbcraft-0.3.0-windows-x64.zip", "0.3.0"),
            ("orcaslicer", "OrcaSlicer_Windows_V2.5.4_x64_portable.zip", "2.5.4"),
        ] {
            assert!(accepted(id, file, None, version) && accepted(id, file, Some(""), version), "{id}");
            assert!(!accepted(id, file, None, "9.9.9"), "{id}: the name gives another version");
            assert!(!accepted(id, file, Some("9.9.9"), version), "{id}: the program states another version");
        }
        assert!(!accepted("fieldcraft", "fieldcraft-windows-x64.zip", None, "0.11.0"), "nothing states a version");
        let prusa = "PrusaSlicer-2.9.8.zip";
        assert!(accepted("prusaslicer", prusa, Some("PrusaSlicer-2.9.8"), "version_2.9.8"));
        assert!(!accepted("prusaslicer", prusa, Some("PrusaSlicer-2.9.7"), "version_2.9.8"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        parse(s).unwrap()
    }

    #[test]
    fn reads_tags_and_platform_spellings() {
        assert_eq!(v("v0.5.0"), Version::new(0, 5, 0));
        assert_eq!(v("artcraft-v0.42.0"), Version::new(0, 42, 0));
        assert_eq!(v(" 1.2.3\n"), Version::new(1, 2, 3));
        assert_eq!(v("0.5"), Version::new(0, 5, 0));
        assert_eq!(v("0.2.0~rc.1-1").to_string(), "0.2.0-rc.1");
        assert_eq!(v("0.2.0-rc.1").to_string(), "0.2.0-rc.1");
        // MeshLab numbers its releases by month; January to September start with a zero.
        assert_eq!(v("2026.12.1"), Version::new(2026, 12, 1));
        assert_eq!(v("2027.01"), Version::new(2027, 1, 0));
        assert_eq!(v("2027.01.1"), Version::new(2027, 1, 1));
        assert!(is_newer(&v("2027.01"), &v("2026.12.1")));
        for bad in ["", "v", "latest", "1", "1.x.0", "0.5.", "1.2.3.4", "content-11.0", "molecule-db-v1", &"9".repeat(80)] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn reads_package_manager_versions() {
        let p = |s: &str| parse_package(s).map(|v| v.to_string());
        // dpkg and pacman add a package revision; it is not a pre-release.
        assert_eq!(p("0.5.0-1").as_deref(), Some("0.5.0"));
        assert_eq!(p("0.5.0-12").as_deref(), Some("0.5.0"));
        assert_eq!(p("1:0.5.0-1").as_deref(), Some("0.5.0"));
        assert_eq!(p("0.2.0~rc.1-1").as_deref(), Some("0.2.0-rc.1"));
        assert_eq!(p("0.5.0-2.fc40").as_deref(), Some("0.5.0"));
        // AUR -git packages: the release the snapshot follows.
        assert_eq!(p("0.3.0.r47.g47f9306-1").as_deref(), Some("0.3.0"));
        // Plain versions (rpm %{VERSION}, Flatpak) pass through.
        assert_eq!(p("0.4.0").as_deref(), Some("0.4.0"));
        assert_eq!(p("0.5").as_deref(), Some("0.5.0"));
        // A version inside text, as `--version` prints it.
        assert_eq!(p("PhotonCraft 0.5.0 (abc, 2026)").as_deref(), Some("0.5.0"));
        assert_eq!(p("junk"), None);
        assert_eq!(p("garbage"), None);
        // The bug this guards: 0.5.0-1 used to read as a pre-release, so an installed .deb of the
        // latest release always looked out of date.
        assert!(!is_update(&v("0.5.0"), &parse_package("0.5.0-1").unwrap()));
    }

    #[test]
    fn orders_versions_and_spots_updates() {
        assert!(is_newer(&v("0.10.0"), &v("0.9.9")));
        assert!(is_newer(&v("0.2.0"), &v("0.2.0-rc.5")));
        assert!(!is_newer(&v("0.2.0+abc"), &v("0.2.0")));
        assert!(is_update(&v("0.5.0"), &v("0.4.1")));
        assert!(!is_update(&v("0.5.0"), &v("0.5.0")));
        assert!(!is_update(&v("0.5.0"), &v("0.6.0")));
        // An MSI that recorded 0.3.0 for 0.3.0-rc.2 is not out of date against 0.3.0-rc.2.
        assert!(!is_update(&v("0.3.0-rc.2"), &v("0.3.0")));
        assert!(is_stable(&v("1.0.0")) && !is_stable(&v("1.0.0-beta.1")));
    }
}
