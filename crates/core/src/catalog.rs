//! The Craft App Suite: bundled data with a signed hosted startup snapshot.
//!
//! The list is data so a later version can fetch it from an API; [`SUITE`] is the built-in copy.
//!
//! Text here is English, the source the UI translates from: each `tagline` has a catalog row
//! keyed by the app id (`tr_ctx(app.id, app.tagline)` in `ui-egui`).

/// Who makes an app. Official apps live under [`GITHUB_OWNER`]; a community app is maintained
/// outside ArtCraft and is labelled as such wherever it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppKind {
    Official,
    Community,
}

/// One app in the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftApp {
    /// Machine name: repo, binary, package and asset stem (`photoncraft`).
    pub id: &'static str,
    /// Display name (`PhotonCraft`).
    pub name: &'static str,
    /// What it's for, in a few words (English; the UI translates it by app id).
    pub tagline: &'static str,
    /// Brand colour (sRGB), for surfaces: getartcraft.com's `--app`.
    pub color: [u8; 3],
    /// The brand colour for text on a light background (the site's light `--app-ink`).
    pub ink_light: [u8; 3],
    /// The brand colour for text on a dark background (the site's dark `--app-ink`).
    pub ink_dark: [u8; 3],
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// The repo's `owner/repo` before its owner was renamed, asked whenever `repo` has no release, so
    /// the launcher works on either side of the rename (MagnetCraft: `Sample-Care-Group` became `SampleLabs`).
    // lean: one former name; drop it once the old name stops redirecting (storytold/craft-launcher#1593).
    pub former_repo: Option<&'static str>,
    /// Older names its release assets may carry (`PetriCraft` shipped as `PrismCraft` until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (`PetriCraft`'s MSI said `PrismCraft` until 0.2.1).
    pub former_names: &'static [&'static str],
    /// The `.app` bundle stem on macOS when it differs from `name` (`ArtCraft` for `ArtCraft Studio`).
    pub mac_bundle_name: Option<&'static str>,
    pub kind: AppKind,
    /// Who publishes it, as the card's byline shows it (`ArtCraft`, `SolidCraft contributors`).
    pub publisher: &'static str,
    /// The publisher its Windows installer names, when it isn't ArtCraft's (`Learning Machines LLC`).
    pub msi_publisher: Option<&'static str>,
    /// The bundle id when it isn't `ai.storyteller.<id>` (a community app brings its own).
    pub bundle: Option<&'static str>,
    /// Older bundle ids its Flatpak shipped under (`SolidCraft` was `ai.storyteller.solidcraft`).
    pub former_bundles: &'static [&'static str],
    /// Its website, when it isn't a page on getartcraft.com (a community app has its own).
    pub site: Option<&'static str>,
    /// The Apple Developer team whose Developer ID signature its macOS build must carry. `None`
    /// while those builds carry no signature the launcher can check: it then opens a copy that's
    /// there and links to the releases, but installs nothing.
    pub mac_team: Option<&'static str>,
    /// The groups it is listed under, by [`GROUPS`] id (`mechanical`, `electrical`…). One app can be
    /// in several; an unknown id is ignored.
    pub groups: &'static [&'static str],
    /// The page it is listed on, by [`SECTIONS`] id: `science` (the default), `office`, `business`
    /// or `tool`.
    pub section: &'static str,
    /// Where it runs in a browser, when it has a hosted web version: shown as "Open in browser".
    pub web_app: Option<&'static str>,
    /// The publisher's own download page, for an app whose builds aren't GitHub release files the
    /// launcher can install (IfcConvert). While it isn't installed, its main button
    /// opens this page instead of installing.
    pub download_page: Option<&'static str>,
    /// The Windows program to start when it isn't `<id>.exe` (Dutchman's `dutchman.exe` is its
    /// command-line tool; the app is `dutchman-gui.exe`), without `.exe`.
    pub program: Option<&'static str>,
    /// A download server that lists its builds in place of GitHub releases. Only Blender's
    /// ([`crate::release_index::BLENDER_INDEX`]) is read; the builds are still checked against
    /// the checksums it publishes.
    pub release_index: Option<&'static str>,
    /// On Windows, installs only its portable build, never its installer (Blender's installer is
    /// for all users and needs an administrator).
    pub portable_only: bool,
    /// Its releases have nothing the launcher can install yet: until one does, it shows "Coming soon".
    pub coming_soon: bool,
    /// Its Windows `setup.exe` installs for this account only, told so with `/currentuser` when it
    /// offers the choice (KiCad's installs for all users unless told). That needs no administrator,
    /// so an `.msi` published beside it is never installed.
    pub per_user_setup: bool,
    /// A label its publisher ends every release tag with, which is no part of the version: CNC Craft
    /// tags `v0.7.3-beta`, and its files and program say `0.7.3`. See [`Self::tag_version`].
    pub tag_suffix: Option<&'static str>,
    /// Its Linux menu categories as a `.desktop` file writes them (`Graphics;Engineering;`), or
    /// empty when the catalog lists none.
    pub desktop_categories: &'static str,
    /// The window class its Linux build sets, when the catalog names it.
    pub startup_wm_class: Option<&'static str>,
    /// The app's own icon, which ScienceCraft shows but doesn't ship: the address of the PNG in the app's own repository at a pinned commit, and its SHA-256. It is
    /// downloaded when the launcher runs and shown only when it matches; until then, the bundled
    /// placeholder.
    pub remote_icon: Option<(&'static str, &'static str)>,
    /// The person added it to their own list ([`crate::user_apps`]); it isn't in the catalog.
    pub user_added: bool,
}

/// Whether this is the tests' build (the `sample-apps` feature): settings whose banners would move
/// every page start as already dismissed there, so a test turns them on where it checks them.
pub const SAMPLE_APPS: bool = cfg!(feature = "sample-apps");

/// Whether the Apps page offers the origin tabs (All apps, official, Community) and "Hide community
/// apps". Off in ScienceCraft, whose sections and groups sort the apps instead; the tests' build
/// keeps them, so their code stays tested.
pub const ORIGIN_TABS: bool = cfg!(feature = "sample-apps");

/// The pages the catalog is split into, in header order: (id, English name; the UI translates).
pub const SECTIONS: [(&str, &str); 4] = [("science", "Science apps"), ("office", "Office apps"), ("business", "Business apps"), ("tool", "Tools")];

/// The groups the Apps and Tools pages filter by, in tab order: (id, English name; the UI
/// translates the name). An app names its groups in `catalog/apps.toml`.
pub const GROUPS: [(&str, &str); 11] = [
    ("mechanical", "Mechanical engineering"),
    ("simulation", "Simulation"),
    ("manufacturing", "Manufacturing"),
    ("electrical", "Electrical engineering"),
    ("architecture", "Architecture"),
    ("geospatial", "Maps and GIS"),
    ("chemistry", "Chemistry"),
    ("biology", "Biology"),
    ("space", "Space"),
    ("visualization", "Visualization"),
    ("general", "General"),
];

impl CraftApp {
    /// This app has a separate Nightly destination on every host, even where installation refuses.
    /// Every official Craft App in the signed catalog uses the separate Nightly channel; community
    /// apps and the launcher itself keep the ordinary version picker.
    pub fn has_separate_nightly_channel(&self) -> bool {
        self.kind == AppKind::Official && self.id != LAUNCHER_ID
    }

    /// `ai.storyteller.<id>`: macOS bundle id, Flatpak id and Linux desktop-file id.
    pub fn bundle_id(&self) -> String {
        self.bundle.map_or_else(|| format!("ai.storyteller.{}", self.id), str::to_string)
    }

    pub fn releases_url(&self) -> String {
        if let Some(index) = self.release_index {
            return index.to_string();
        }
        format!("https://github.com/{}/releases", self.repo)
    }

    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// The app's website: its own site, or its GitHub repository when it has none.
    pub fn website(&self) -> String {
        self.site.map_or_else(|| self.repo_url(), str::to_string)
    }

    /// Whether the launcher installs this app from a `kind` package. An app the person added is
    /// installed only from a build that needs no system package manager: nobody reviewed it, and
    /// a system package would run its scripts as administrator.
    pub fn installs(&self, kind: crate::PackageKind) -> bool {
        if self.user_added {
            return crate::user_apps::installs_added(kind);
        }
        (kind != crate::PackageKind::Dmg || self.mac_team.is_some())
            && !(self.portable_only && matches!(kind, crate::PackageKind::Msi | crate::PackageKind::SetupExe))
            && !(self.per_user_setup && kind == crate::PackageKind::Msi)
    }

    /// The version a release tag of this app names, without its [`tag_suffix`](Self::tag_suffix).
    pub fn tag_version(&self, tag: &str) -> Option<crate::version::Version> {
        crate::version::parse(self.tag_suffix.and_then(|suffix| tag.strip_suffix(suffix)).unwrap_or(tag))
    }

    /// Whether this app runs on the given operating system.
    pub fn runs_on(&self, os: crate::Os) -> bool {
        match os {
            crate::Os::FreeBsd => self.id != "artcraft",
            _ => true,
        }
    }

    /// Bundle ids this app may be installed under, current first.
    pub fn bundle_ids(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.bundle_id()).chain(self.former_bundles.iter().map(ToString::to_string))
    }

    /// Asset stems this app's releases may use, current first.
    pub fn stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.id).chain(self.former_ids.iter().copied())
    }

    /// The names its Windows program may have, without `.exe`: [`Self::program`], then each stem.
    pub fn exe_stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.program.into_iter().chain(self.stems())
    }

    /// Display names this app's installers may have registered, current first.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.former_names.iter().copied())
    }

    /// The primary `.app` bundle stem on macOS (`ArtCraft` or `PhotonCraft`).
    pub fn mac_bundle_name(&self) -> &'static str {
        self.mac_bundle_name.unwrap_or(self.name)
    }

    /// Bundle stems a macOS `.app` may carry (`ArtCraft` and `ArtCraft Studio`), release name first.
    pub fn mac_bundle_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        let primary = self.mac_bundle_name();
        std::iter::once(primary)
            .chain(std::iter::once(self.name).filter(move |&n| n != primary))
            .chain(self.former_names.iter().copied().filter(move |&n| n != primary && n != self.name))
    }

    pub fn by_id(id: &str) -> Option<&'static CraftApp> {
        crate::hosted_catalog::apps().iter().find(|a| a.id == id)
    }
}

/// The version the release tag `tag` of `repo` names, read as the app from that repository tags its
/// releases ([`CraftApp::tag_version`]).
pub fn tag_version(repo: &str, tag: &str) -> Option<crate::version::Version> {
    match crate::hosted_catalog::apps().iter().find(|a| a.repo == repo) {
        Some(app) => app.tag_version(tag),
        None => crate::version::parse(tag),
    }
}

const fn app(
    id: &'static str,
    name: &'static str,
    tagline: &'static str,
    [color, ink_light, ink_dark]: [[u8; 3]; 3],
    repo: &'static str,
) -> CraftApp {
    CraftApp {
        id,
        name,
        tagline,
        color,
        ink_light,
        ink_dark,
        repo,
        former_repo: None,
        former_ids: &[],
        former_names: &[],
        mac_bundle_name: None,
        kind: AppKind::Official,
        publisher: "ArtCraft",
        msi_publisher: None,
        bundle: None,
        former_bundles: &[],
        site: None,
        mac_team: Some(ARTCRAFT_TEAM_ID),
        groups: &[],
        section: "science",
        web_app: None,
        download_page: None,
        program: None,
        release_index: None,
        portable_only: false,
        coming_soon: false,
        per_user_setup: false,
        tag_suffix: None,
        desktop_categories: "",
        startup_wm_class: None,
        remote_icon: None,
        user_added: false,
    }
}

// The bundled suite, in website display order, then the approved community apps.
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// The Apple Developer team that signs every official ArtCraft Craft App (Learning Machines LLC):
/// the macOS side of the Windows publisher check. ScienceCraft's own builds are not signed by it.
pub const ARTCRAFT_TEAM_ID: &str = "DJ6XS33FX8";

/// ScienceCraft's own links: website, GitHub and Discord. `None` hides that link everywhere (the
/// catalog footer, Settings and the tray menu): ScienceCraft has none of them yet. The tests' build
/// (`sample-apps`) gives each a sample address under the reserved `.example` names, so the links'
/// behaviour stays tested.
pub const WEBSITE_URL: Option<&str> = if cfg!(feature = "sample-apps") { Some("https://sciencecraft.example") } else { None };
/// Where signed catalog icons are published: `<ICON_BASE_URL>/<id>-<sha256>.png`. Must match
/// `ICON_BASE_URL` in catalog/tools/build_catalog.py.
pub const ICON_BASE_URL: &str = "https://sciencecraft.invalid/launcher-app-icons";
/// Where Nightly icons would be published, like [`ICON_BASE_URL`].
pub const NIGHTLY_ICON_BASE_URL: &str = "https://sciencecraft.invalid/launcher-nightly-icons";
/// The GitHub account every official Craft App's repository lives under. The release feed can
/// only move an app within it; a community app installs from its own repo, pinned in [`SUITE`].
pub const GITHUB_OWNER: &str = "storytold";
/// ScienceCraft on GitHub, like [`WEBSITE_URL`].
pub const GITHUB_URL: Option<&str> = if cfg!(feature = "sample-apps") { Some("https://github.com/sciencecraft-example") } else { None };
/// ScienceCraft's social accounts: (service, URL). Shown as small icons; none yet.
pub const SOCIAL: [(&str, &str); 0] = [];

/// The ScienceCraft community on Discord.
pub const DISCORD_URL: Option<&str> = Some("https://discord.gg/38SwCMqPv");
/// Deep link into the Discord application for the same invite; `Some` exactly when [`DISCORD_URL`] is.
pub const DISCORD_APP_URL: Option<&str> = Some("discord://-/invite/38SwCMqPv");

/// Whether the launcher shows its Fonts page (a font manager for the Craft apps, fed by ArtCraft's
/// font services): its tab, its Settings category, font search results and the start-up font index
/// load. Off in ScienceCraft. The tests' build keeps it on, so that code stays tested.
pub const FONTS_PAGE: bool = cfg!(feature = "sample-apps");

/// ScienceCraft itself, described like a Craft App so it can update itself with the same
/// machinery (asset names `sciencecraft-launcher-<ver>-…`, bundle id `nl.opensourcecad.sciencecraft-launcher`,
/// `ScienceCraft.app`). Not part of [`SUITE`].
pub const LAUNCHER: CraftApp = CraftApp {
    publisher: LAUNCHER_PUBLISHER,
    msi_publisher: Some(LAUNCHER_PUBLISHER),
    bundle: Some(LAUNCHER_APP_ID),
    // Not ArtCraft's: the release feed can't move it to another repository.
    kind: AppKind::Community,
    // Its macOS builds aren't signed with a Developer ID yet.
    mac_team: None,
    ..app(
        "sciencecraft-launcher",
        "ScienceCraft",
        "Installs and updates science and engineering apps",
        [[0x0b, 0x0b, 0x0c], [0x0b, 0x0b, 0x0c], [0xf2, 0xf1, 0xee]],
        LAUNCHER_REPO,
    )
};

/// Who publishes ScienceCraft: the installers' manufacturer and vendor, and the registry key its
/// Windows installer keeps the install folder under (`Software\OpenSourceCAD\ScienceCraft`).
pub const LAUNCHER_PUBLISHER: &str = "OpenSourceCAD";

/// ScienceCraft's app ID: macOS bundle id, Flatpak id and Linux desktop-file id
/// (www.opensourcecad.nl reversed). Packaging and the icon file names use it too.
pub const LAUNCHER_APP_ID: &str = "nl.opensourcecad.sciencecraft-launcher";

/// The launcher's own repo, checked so it can say when a newer launcher is out.
pub const LAUNCHER_REPO: &str = "MisterMakerNL/sciencecraft";
/// The launcher's own asset stem.
pub const LAUNCHER_ID: &str = "sciencecraft-launcher";

include!(concat!(env!("OUT_DIR"), "/app_icons.rs"));

/// A Craft App's 128 px icon (PNG), fetched from the signed hosted catalog (or build-time cache):
/// the UI draws it, and the Linux install puts it in the desktop menu.
pub fn app_icon_png(id: &str) -> Option<&'static [u8]> {
    if let Some(icon) = crate::hosted_catalog::icon(id) {
        return Some(icon);
    }
    bundled_app_icon_png(id).or_else(|| CraftApp::by_id(id).filter(|app| app.user_added).map(|_| ADDED_APP_ICON))
}

/// What an app the person added shows: ScienceCraft has no picture of it.
const ADDED_APP_ICON: &[u8] = include_bytes!("../assets/added-app.png");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_its_icon() {
        for app in &SUITE {
            let png = app_icon_png(app.id).unwrap_or_else(|| panic!("no icon for {}", app.id));
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{} icon isn't a PNG", app.id);
        }
        assert!(app_icon_png("notacraft").is_none());
    }

    /// Every catalog entry must have a distinct lookup key, and none claims to be ours.
    #[test]
    fn suite_has_unique_ids() {
        assert!(!SUITE.is_empty());
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            assert_eq!(a.name.to_lowercase().replace(' ', "-"), a.id);
            match a.kind {
                AppKind::Official => assert_eq!(a.repo, format!("storytold/{}", a.id)),
                AppKind::Community => assert!(!a.repo.starts_with("storytold/"), "{} is community", a.id),
            }
        }
    }

    /// Community apps keep the ordinary version picker; only official Craft Apps get Nightly.
    #[test]
    fn separate_nightly_channel_follows_official_apps_only() {
        for app in &SUITE {
            assert_eq!(app.has_separate_nightly_channel(), app.kind == AppKind::Official, "{}", app.id);
        }
        assert!(!CraftApp::by_id("solidcraft").unwrap().has_separate_nightly_channel());
        assert!(!LAUNCHER.has_separate_nightly_channel());
    }

    #[test]
    fn solidcraft_keeps_its_own_install_identities() {
        let sc = CraftApp::by_id("solidcraft").unwrap();
        assert_eq!(sc.kind, AppKind::Community);
        assert_eq!(sc.repo, "tangency-labs/solidcraft");
        assert_eq!(sc.bundle_id(), "io.tangencylabs.solidcraft");
        assert_eq!(sc.bundle_ids().collect::<Vec<_>>(), ["io.tangencylabs.solidcraft", "ai.storyteller.solidcraft", "ai.storyteller.solvecraft"]);
        assert_eq!(sc.website(), "https://solidcraft.io");
        assert!(sc.installs(crate::PackageKind::Dmg) && sc.installs(crate::PackageKind::Msi) && sc.installs(crate::PackageKind::Flatpak));
    }

    /// An app whose Mac builds carry no signature we can check opens an installed copy but
    /// installs none; it still installs on Windows and Linux.
    #[test]
    fn apps_without_a_mac_team_are_not_installed_on_mac() {
        let app = CraftApp::by_id("mitcad").unwrap();
        assert!(app.mac_team.is_none());
        assert!(!app.installs(crate::PackageKind::Dmg));
        assert!(app.installs(crate::PackageKind::PortableZip) && app.installs(crate::PackageKind::AppImage));
    }

    /// CNC Craft ends every tag with `-beta`, which its files and program leave out. Only that label
    /// is dropped, and only for the app whose catalog entry names it.
    #[test]
    fn a_label_on_every_tag_is_not_part_of_the_version() {
        let cnc = CraftApp::by_id("cnc-craft").unwrap();
        let version = |v: &str| crate::version::parse(v);
        assert_eq!(cnc.tag_version("v0.7.3-beta"), version("0.7.3"));
        assert_eq!(cnc.tag_version("v0.8.0"), version("0.8.0"), "the day the label is dropped");
        assert_eq!(cnc.tag_version("v0.8.0-rc.1"), version("0.8.0-rc.1"));
        assert_eq!(tag_version(cnc.repo, "v0.7.3-beta"), version("0.7.3"));
        assert_eq!(tag_version("NeoTech/Camcraft", "v0.7.3-beta"), version("0.7.3-beta"));
    }

    /// The apps' own icons, SolidCraft's under its brand licence among them, are fetched from their
    /// own repository at a pinned commit and checked, never shipped. The icon built in is the
    /// placeholder.
    #[test]
    fn icons_from_a_repository_are_pinned_and_not_shipped() {
        assert!(CraftApp::by_id("solidcraft").unwrap().remote_icon.is_some());
        for app in &SUITE {
            let Some((url, sha)) = app.remote_icon else { continue };
            let path = url.strip_prefix(&format!("https://raw.githubusercontent.com/{}/", app.repo)).unwrap_or_else(|| panic!("{url}"));
            let commit = path.split('/').next().unwrap();
            assert!(commit.len() == 40 && commit.bytes().all(|c| c.is_ascii_hexdigit()), "pinned to a commit: {url}");
            assert!(sha.len() == 64 && sha.bytes().all(|c| c.is_ascii_hexdigit()));
            let bundled = crate::sha256_hex(app_icon_png(app.id).unwrap());
            assert_ne!(bundled, sha, "{}'s own icon must not be built in", app.id);
        }
    }

    /// CamCraft's program is camcraft-ui.exe, so its portable zip is found under that name too.
    #[test]
    fn camcraft_also_answers_to_its_program_name() {
        let cam = CraftApp::by_id("camcraft").unwrap();
        assert!(cam.stems().any(|s| s == "camcraft") && cam.stems().any(|s| s == "camcraft-ui"));
    }

    /// An app without a website of its own links to its repository, never to a site we don't run.
    #[test]
    fn website_falls_back_to_the_repository() {
        let app = CraftApp::by_id("opencadstudio").unwrap();
        assert!(app.site.is_none());
        assert_eq!(app.website(), app.repo_url());
        for app in &SUITE {
            assert!(app.website().starts_with("https://"), "{}", app.id);
        }
    }

    /// Apps can specify custom macOS bundle names and platform support.
    #[test]
    fn mac_bundle_names_and_platform_support() {
        let solid = CraftApp::by_id("solidcraft").unwrap();
        assert_eq!(solid.mac_bundle_names().next(), Some(solid.mac_bundle_name()));
        for os in [crate::Os::FreeBsd, crate::Os::Linux, crate::Os::MacOs, crate::Os::Windows] {
            assert!(solid.runs_on(os));
        }

        let custom = CraftApp {
            former_names: &["ArtCraft"],
            mac_bundle_name: Some("ArtCraft"),
            ..app(
                "artcraft",
                "ArtCraft Studio",
                "AI image and video creation",
                [[47, 123, 245], [26, 91, 196], [127, 176, 255]],
                "storytold/artcraft",
            )
        };
        assert_eq!(custom.mac_bundle_name(), "ArtCraft");
        assert_eq!(custom.mac_bundle_names().collect::<Vec<_>>(), ["ArtCraft", "ArtCraft Studio"]);
        assert!(!custom.runs_on(crate::Os::FreeBsd));
        assert!(custom.runs_on(crate::Os::Windows));
    }
}
