//! Apps the person adds to their own list: any public GitHub repository that publishes builds
//! ScienceCraft can read.
//!
//! They are kept apart from the signed catalog, whose checks are unchanged: an added app never
//! replaces, renames or re-points an app of the catalog. ScienceCraft hasn't reviewed one, so it
//! only installs builds that stay in the person's own folders or bring their own installer
//! ([`CraftApp::installs`]), and never takes over a copy that something else installed.

use serde::{Deserialize, Serialize};

use crate::catalog::{AppKind, CraftApp, LAUNCHER, SECTIONS};
use crate::platform::{PackageKind, build_kind};

/// The most apps a person can add: each is one more repository to ask at every check.
pub const MAX_USER_APPS: usize = 32;

/// One added app, as it is saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserApp {
    /// GitHub `owner/name`.
    pub repo: String,
    /// What the names of its files start with, when that isn't the repository's name.
    #[serde(default)]
    pub stem: Option<String>,
    /// The page it is listed on, by [`SECTIONS`] id.
    #[serde(default)]
    pub section: String,
}

/// The `owner/name` of a GitHub repository, from its address or from `owner/name` itself.
pub fn parse_repo(text: &str) -> Option<String> {
    let text = text.trim();
    let path = ["https://", "http://"].iter().find_map(|scheme| text.strip_prefix(scheme));
    let path = match path {
        Some(rest) => rest.strip_prefix("www.").unwrap_or(rest).strip_prefix("github.com/")?,
        None => text.strip_prefix("github.com/").unwrap_or(text),
    };
    // An address may go on (`/releases`, `#readme`); plain `owner/name` may not.
    let is_address = path.len() != text.len();
    let path = if is_address { path.split(['?', '#']).next()? } else { path };
    let mut parts = path.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    if !is_address && parts.next().is_some() {
        return None;
    }
    let name = name.strip_suffix(".git").unwrap_or(name);
    let owner_ok = !owner.is_empty() && owner.len() <= 39 && owner.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    (owner_ok && valid_name(name)).then(|| format!("{owner}/{name}"))
}

/// A repository or file-name stem that is safe in a path and an address.
fn valid_name(name: &str) -> bool {
    name.len() <= 100
        && name.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// Whether `file` is a build an added app can use on some system: one the launcher installs
/// ([`CraftApp::installs`]), or a macOS disk image, which it links to.
fn is_usable(file: &str, stem: &str) -> bool {
    build_kind(file, &[stem]).is_some_and(|kind| kind == PackageKind::Dmg || installs_added(kind))
}

/// The formats an added app is installed from: those that need no system package manager. Nobody
/// reviewed the app, and a system package would run its scripts as administrator.
pub(crate) fn installs_added(kind: PackageKind) -> bool {
    matches!(kind, PackageKind::AppImage | PackageKind::PortableZip | PackageKind::SetupExe)
}

/// What the files of a release start with (`Some(None)`: the repository's own name), or `None`
/// when none of them is a build an added app can use on any system.
pub fn stem_of<'a>(name: &str, files: impl Iterator<Item = &'a str> + Clone) -> Option<Option<String>> {
    if files.clone().any(|file| is_usable(file, name)) {
        return Some(None);
    }
    let mut found: Vec<(&str, usize)> = Vec::new();
    for file in files {
        let stem = file.match_indices(['-', '_']).filter_map(|(at, _)| file.get(..at)).find(|stem| valid_name(stem) && is_usable(file, stem));
        let Some(stem) = stem else { continue };
        match found.iter_mut().find(|(known, _)| known.eq_ignore_ascii_case(stem)) {
            Some((_, count)) => *count += 1,
            None => found.push((stem, 1)),
        }
    }
    // The app itself comes for the most systems; its command-line tool or plug-in for fewer.
    found.sort_by_key(|(stem, count)| (std::cmp::Reverse(*count), stem.len()));
    found.first().map(|(stem, _)| Some((*stem).to_string()))
}

impl UserApp {
    fn owner_and_name(&self) -> Option<(&str, &str)> {
        if parse_repo(&self.repo).as_deref() != Some(self.repo.as_str()) {
            return None;
        }
        self.repo.split_once('/')
    }

    /// The app's id: its repository's name in small letters.
    pub fn id(&self) -> Option<String> {
        self.owner_and_name().map(|(_, name)| name.to_ascii_lowercase())
    }

    /// Why this app can't be added to `apps`, if it can't.
    pub fn refused_by(&self, apps: &[CraftApp]) -> Option<String> {
        let Some((_, name)) = self.owner_and_name() else { return Some(NOT_A_REPO.into()) };
        if self.stem.as_deref().is_some_and(|stem| !valid_name(stem)) {
            return Some(NOT_A_REPO.into());
        }
        let own: Vec<&str> = std::iter::once(name).chain(self.stem.as_deref()).collect();
        let taken = apps.iter().chain(std::iter::once(&LAUNCHER)).find(|app| {
            app.repo.eq_ignore_ascii_case(&self.repo)
                || app.exe_stems().chain(app.names()).any(|theirs| own.iter().any(|own| own.eq_ignore_ascii_case(theirs)))
        });
        taken.map(|app| format!("{} is already in the list.", app.name))
    }

    /// The app as the rest of the launcher knows one. Its strings are kept for the life of the
    /// process, like the catalog's: a running job may still hold them after the app is removed.
    fn to_app(&self) -> Option<CraftApp> {
        let (owner, name) = self.owner_and_name()?;
        let keep = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
        let repo = keep(self.repo.clone());
        let former_ids: &'static [&'static str] = match &self.stem {
            Some(stem) => Box::leak(vec![keep(stem.clone())].into_boxed_slice()),
            None => &[],
        };
        Some(CraftApp {
            id: keep(self.id()?),
            name: keep(name.to_string()),
            // Shown where the other apps say what they are for.
            tagline: repo,
            color: [90, 104, 122],
            ink_light: [70, 83, 100],
            ink_dark: [170, 184, 202],
            repo,
            former_ids,
            kind: AppKind::Community,
            user_added: true,
            publisher: keep(owner.to_string()),
            msi_publisher: None,
            bundle: Some(keep(format!("io.github.{owner}.{name}"))),
            // No signature to hold its macOS builds to: those are offered as a link.
            mac_team: None,
            section: SECTIONS.iter().map(|(id, _)| *id).find(|id| *id == self.section).unwrap_or("science"),
            groups: &["general"],
            ..LAUNCHER
        })
    }
}

/// What a person sees for text that names no repository.
pub const NOT_A_REPO: &str = "That isn't the address of a GitHub repository.";

/// `apps` with the person's own after them. One that the catalog has come to list, or that clashes
/// with an earlier one, is left out.
pub fn merged(apps: &[CraftApp], added: &[UserApp]) -> Vec<CraftApp> {
    let mut all = apps.to_vec();
    for app in added.iter().take(MAX_USER_APPS) {
        if app.refused_by(&all).is_none()
            && let Some(app) = app.to_app()
        {
            all.push(app);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PackageKind;
    use crate::catalog::SUITE;

    fn added(repo: &str) -> UserApp {
        UserApp { repo: repo.into(), stem: None, section: "tool".into() }
    }

    #[test]
    fn a_repository_is_read_from_its_address_or_its_name() {
        for text in [
            "https://github.com/Some-One/My.App",
            " github.com/Some-One/My.App/ ",
            "https://www.github.com/Some-One/My.App.git",
            "https://github.com/Some-One/My.App/releases/tag/v1?x=1#files",
            "Some-One/My.App",
        ] {
            assert_eq!(parse_repo(text).as_deref(), Some("Some-One/My.App"), "{text}");
        }
        for text in [
            "",
            "MyApp",
            "a/b/c",
            "https://gitlab.com/a/b",
            "https://github.com.evil.example/a/b",
            "https://github.com/a",
            "a/..",
            "../a",
            "a/b c",
            "a/b\\c",
            "a/.git",
            "a@b/c",
            "a/b%2fc",
        ] {
            assert_eq!(parse_repo(text), None, "{text}");
        }
    }

    #[test]
    fn the_file_names_say_what_the_builds_are_called() {
        let stem = |files: &[&str]| stem_of("my-app", files.iter().copied());
        assert_eq!(stem(&["my-app-1.0.0-linux-x86_64.AppImage"]), Some(None));
        let other = ["Tool-cli-1.0.0-linux-x86_64.AppImage", "Tool-1.0.0-linux-x86_64.AppImage", "Tool-1.0.0-windows-x64-portable.zip"];
        assert_eq!(stem(&other), Some(Some("Tool".into())));
        assert_eq!(stem(&["notes.txt", "SHA256SUMS.txt", "source.tar.gz"]), None);
        assert_eq!(stem(&[]), None);
        assert_eq!(stem(&["my-app-1.0.0-windows-x64.msi", "my-app-1.0.0-linux-x86_64.deb"]), None, "added, but never installable");
    }

    /// PureCutCNC's release, named by Tauri's bundler.
    #[test]
    fn an_added_app_packaged_by_tauri_installs_on_windows_and_linux() {
        let names = [
            "PureCutCNC_0.7.1_amd64.AppImage",
            "PureCutCNC_0.7.1_amd64.deb",
            "PureCutCNC_0.7.1_universal.dmg",
            "PureCutCNC_0.7.1_x64-setup.exe",
            "PureCutCNC_0.7.1_x64_en-US.msi",
        ];
        assert_eq!(stem_of("purecutcnc", names.into_iter()), Some(None));
        let release = crate::release::Release {
            assets: names.iter().map(|name| crate::release::Asset { name: (*name).into(), ..Default::default() }).collect(),
            ..Default::default()
        };
        let all = merged(&[], &[added("PureCutCNC/purecutcnc")]);
        let stems: Vec<&str> = all[0].stems().collect();
        let pick = |os| {
            let platform = crate::Platform { os, arch: crate::Arch::X64 };
            let kinds: Vec<_> = platform.default_kinds().iter().copied().filter(|kind| all[0].installs(*kind)).collect();
            crate::platform::pick_asset(&release, &stems, platform, &kinds).map(|(asset, _)| asset.name.as_str())
        };
        assert_eq!(pick(crate::Os::Windows), Some("PureCutCNC_0.7.1_x64-setup.exe"));
        assert_eq!(pick(crate::Os::Linux), Some("PureCutCNC_0.7.1_amd64.AppImage"));
    }

    #[test]
    fn an_added_app_never_takes_the_place_of_another() {
        let pinned = SUITE[0];
        let elsewhere = added(&format!("someone/{}", pinned.id.to_uppercase()));
        assert!(elsewhere.refused_by(&SUITE).is_some());
        let disguised = UserApp { stem: Some(pinned.id.into()), ..added("someone/new-app") };
        assert!(disguised.refused_by(&SUITE).is_some());
        assert!(added("someone/sciencecraft-launcher").refused_by(&SUITE).is_some());

        let all = merged(&SUITE, &[elsewhere, disguised, added("someone/new-app"), added("other/New-App"), added("../x")]);
        assert_eq!(all[..SUITE.len()], SUITE);
        assert_eq!(all[SUITE.len()..].iter().map(|a| a.repo).collect::<Vec<_>>(), ["someone/new-app"]);
    }

    #[test]
    fn an_added_app_installs_nothing_as_administrator_or_unsigned_on_macos() {
        let all = merged(&[], &[added("someone/new-app")]);
        let app = &all[0];
        assert!(app.user_added && app.kind == AppKind::Community && app.section == "tool");
        for kind in [PackageKind::AppImage, PackageKind::PortableZip, PackageKind::SetupExe] {
            assert!(app.installs(kind), "{kind:?}");
        }
        for kind in
            [PackageKind::Msi, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz, PackageKind::Dmg]
        {
            assert!(!app.installs(kind), "{kind:?}");
        }
    }
}
