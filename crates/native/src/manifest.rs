//! The launcher's record of what it installed itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sciencecraft_launcher_core::PackageKind;
use serde::{Deserialize, Serialize};

/// One app the launcher installed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub version: String,
    pub kind: PackageKind,
    /// The `.app`, the exe, the AppImage, or the folder of an unpacked tarball.
    pub path: PathBuf,
    /// Unix seconds.
    pub installed_at: i64,
    /// Every file installed, for tree installs (FreeBSD), so removal takes exactly those.
    #[serde(default)]
    pub files: Vec<PathBuf>,
    /// The files are in a system prefix and removing them needs root.
    #[serde(default)]
    pub needs_root: bool,
}

/// The release behind a Windows Installer copy the launcher installed. Windows Installer keeps
/// only the numbers of a version, so `0.24.0-rc.1` reads back as `0.24.0`; this keeps the release
/// the launcher checked and installed, tied to the one registration (`package`, its product code)
/// that install made. Every package build gets a new product code, so a copy installed any other
/// way never matches it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledRelease {
    pub tag: String,
    /// The full version, pre-release label included.
    pub version: String,
    pub package: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub apps: BTreeMap<String, Record>,
    /// For copies the system's installer keeps the record of (`apps` has none for them).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub releases: BTreeMap<String, InstalledRelease>,
    /// Folders that hold an app's files and that no record stands for: the old copy a move left
    /// whole, and the folder of a copy whose update took its program away and could not put it
    /// back. No other app is moved inside one while it is there (see `relocate::keep`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kept: Vec<PathBuf>,
}

/// The first component of a path saved relative to the launcher's portable folder. Only paths that
/// start with it are rebuilt on load; other relative paths (a tarball's `bin/<app>`) stay as saved.
const PORTABLE: &str = "@portable";

impl Manifest {
    /// The records at `path`. In portable mode a path saved relative to the launcher's folder
    /// ([`crate::paths::portable_base`]) is made whole again from where the launcher runs now.
    pub fn load(path: &Path) -> Self {
        Self::load_from(path, crate::paths::portable_base().as_deref())
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.save_lasting(path).map(drop)
    }

    /// [`Self::save`], saying whether the saved file is sure to outlast a power cut.
    pub fn save_lasting(&self, path: &Path) -> Result<crate::paths::Saved, String> {
        self.save_to(path, crate::paths::portable_base().as_deref())
    }

    /// [`Self::load`] with `base` as the launcher's portable folder (`None`: not portable).
    pub(crate) fn load_from(path: &Path, base: Option<&Path>) -> Self {
        let mut manifest: Self = std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if let Some(base) = base {
            manifest.map_paths(|p| p.strip_prefix(PORTABLE).map_or_else(|_| p.to_path_buf(), |rest| base.join(rest)));
        }
        manifest
    }

    /// [`Self::save_lasting`] with `base` as the launcher's portable folder: paths inside it are
    /// saved as `@portable/<path inside it>`, every other path (another drive, Program Files) as it is.
    pub(crate) fn save_to(&self, path: &Path, base: Option<&Path>) -> Result<crate::paths::Saved, String> {
        let bytes = match base {
            Some(base) => {
                let mut relative = self.clone();
                relative.map_paths(|p| {
                    p.strip_prefix(base)
                        .ok()
                        .filter(|r| !r.as_os_str().is_empty())
                        .map_or_else(|| p.to_path_buf(), |rest| Path::new(PORTABLE).join(rest))
                });
                serde_json::to_vec_pretty(&relative)
            }
            None => serde_json::to_vec_pretty(self),
        }
        .map_err(|e| e.to_string())?;
        crate::paths::write_atomic_saved(path, &bytes)
    }

    /// Every file-system path the records hold: each copy, its files, and the kept folders.
    fn map_paths(&mut self, map: impl Fn(&Path) -> PathBuf) {
        for record in self.apps.values_mut() {
            record.path = map(&record.path);
            for file in &mut record.files {
                *file = map(file);
            }
        }
        for kept in &mut self.kept {
            *kept = map(kept);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_survives_garbage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("installed.json");
        assert_eq!(Manifest::load(&path), Manifest::default());
        let mut m = Manifest::default();
        m.apps.insert(
            "photoncraft".into(),
            Record { version: "0.5.0".into(), kind: PackageKind::AppImage, path: "/x/y".into(), installed_at: 1, files: vec![], needs_root: false },
        );
        m.releases.insert(
            "photoncraft".into(),
            InstalledRelease { tag: "v0.6.0-rc.1".into(), version: "0.6.0-rc.1".into(), package: "{00000000-0000-0000-0000-000000000001}".into() },
        );
        m.save(&path).unwrap();
        assert_eq!(Manifest::load(&path), m);
        // A record written before `releases` existed still reads.
        std::fs::write(&path, br#"{"apps":{}}"#).unwrap();
        assert_eq!(Manifest::load(&path), Manifest::default());
        std::fs::write(&path, b"{not json").unwrap();
        assert_eq!(Manifest::load(&path), Manifest::default());
    }

    /// A portable launcher's records survive its folder moving (a USB stick under another drive
    /// letter), while paths outside it and a tarball's relative files stay exactly as they were.
    #[test]
    fn portable_records_follow_the_launcher_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("installed.json");
        let (old_base, new_base) = (dir.path().join("E"), dir.path().join("F"));
        let inside = old_base.join("ScienceCraftData").join("apps").join("fieldcraft");
        let elsewhere = dir.path().join("Program Files").join("SolidCraft").join("solidcraft.exe");
        let mut m = Manifest::default();
        let record = |path: PathBuf, files: Vec<PathBuf>| Record {
            version: "0.11.0".into(),
            kind: PackageKind::PortableZip,
            path,
            installed_at: 1,
            files,
            needs_root: false,
        };
        m.apps.insert("fieldcraft".into(), record(inside.join("fieldcraft.exe"), vec![inside.join("fieldcraft.exe"), inside.join("README.md")]));
        m.apps.insert("solidcraft".into(), record(elsewhere.clone(), vec![]));
        m.apps.insert("wordcraft".into(), record(PathBuf::from("/usr/local"), vec![PathBuf::from("bin/wordcraft")]));
        m.kept.push(inside.clone());
        m.save_to(&path, Some(&old_base)).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        let raw: Manifest = serde_json::from_str(&saved).unwrap();
        assert!(raw.apps["fieldcraft"].path.starts_with(PORTABLE), "saved relative to the portable folder: {saved}");
        assert!(!raw.apps["fieldcraft"].path.starts_with(&old_base));

        let moved = Manifest::load_from(&path, Some(&new_base));
        let new_inside = new_base.join("ScienceCraftData").join("apps").join("fieldcraft");
        assert_eq!(moved.apps["fieldcraft"].path, new_inside.join("fieldcraft.exe"));
        assert_eq!(moved.apps["fieldcraft"].files, vec![new_inside.join("fieldcraft.exe"), new_inside.join("README.md")]);
        assert_eq!(moved.kept, vec![new_inside]);
        assert_eq!(moved.apps["solidcraft"].path, elsewhere, "a path outside the portable folder stays as it was");
        assert_eq!(moved.apps["wordcraft"].files, vec![PathBuf::from("bin/wordcraft")], "a tarball's relative files stay relative");

        // Not portable: everything is saved and read back as it is.
        m.save_to(&path, None).unwrap();
        assert_eq!(Manifest::load_from(&path, None), m);
    }
}
