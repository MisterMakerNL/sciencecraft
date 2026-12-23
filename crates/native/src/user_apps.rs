//! The person's own additions to the app list, kept in the launcher's data folder, and the check a
//! repository passes before it is added.
//!
//! The first question goes to github.com without the person's GitHub token, so a private
//! repository looks as absent here as it does to anyone else.

use std::path::Path;

use sciencecraft_launcher_core::protocol::LatestRelease;
use sciencecraft_launcher_core::release::{Priority, Release, ReleaseQuery};
use sciencecraft_launcher_core::user_apps::{MAX_USER_APPS, NOT_A_REPO, UserApp, parse_repo, stem_of};
use serde::{Deserialize, Serialize};

const MAX_FILE_BYTES: usize = 64 << 10;

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    apps: Vec<UserApp>,
}

/// The saved apps; none when there is no file. A file that can't be read is an error, so that
/// adding an app never writes over it.
pub fn load(path: &Path) -> Result<Vec<UserApp>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let unreadable = || format!("Your own apps couldn't be read from {}.", path.display());
    let bytes = crate::hosted_catalog::read_capped(path, MAX_FILE_BYTES).ok_or_else(unreadable)?;
    serde_json::from_slice::<Saved>(&bytes).map(|saved| saved.apps).map_err(|_| unreadable())
}

pub fn save(path: &Path, apps: &[UserApp]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(&Saved { apps: apps.to_vec() }).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(path, &bytes)
}

/// Looks `text` up on GitHub: the app to add, and its latest release. `redirect` answers where
/// an address leads without following it (`None`: there is nothing there), and `latest` asks for
/// a repository's newest release.
pub fn look_up(
    text: &str,
    section: &str,
    redirect: impl Fn(&str) -> Result<Option<String>, String>,
    latest: impl Fn(&ReleaseQuery) -> LatestRelease,
) -> Result<(UserApp, Release), String> {
    let mut repo = parse_repo(text).ok_or(NOT_A_REPO)?;
    // Twice: a renamed repository first leads to the same page under its new name.
    for _ in 0..2 {
        let page = format!("https://github.com/{repo}/releases/latest");
        let target = redirect(&page)
            .map_err(|_| "GitHub couldn't be reached. Try again later.")?
            .ok_or_else(|| format!("GitHub has no public repository {repo}."))?;
        let there = target.starts_with("https://github.com/").then(|| parse_repo(&target)).flatten();
        let there = there.ok_or("GitHub couldn't be reached. Try again later.")?;
        if there == repo {
            break;
        }
        repo = there;
    }
    let query = ReleaseQuery { repo, separate_nightly: false, former_repo: None, priority: Priority::User, index: None };
    let release = match latest(&query) {
        LatestRelease::Found(release) => release,
        LatestRelease::None => return Err(format!("{} has not published a release yet.", query.repo)),
        LatestRelease::Failed(why) => return Err(why),
    };
    let name = query.repo.rsplit('/').next().unwrap_or_default();
    let stem = stem_of(name, release.assets.iter().map(|asset| asset.name.as_str()))
        .ok_or_else(|| format!("The latest release of {} has no file ScienceCraft can install.", query.repo))?;
    Ok((UserApp { repo: query.repo, stem, section: section.to_string() }, release))
}

/// `own` with `app` after them, or why it can't be added.
pub fn with(own: &[UserApp], app: UserApp, catalog: &[sciencecraft_launcher_core::CraftApp]) -> Result<Vec<UserApp>, String> {
    if let Some(why) = app.refused_by(&sciencecraft_launcher_core::user_apps::merged(catalog, own)) {
        return Err(why);
    }
    if own.len() >= MAX_USER_APPS {
        return Err("Your list is full. Remove an app you added first.".into());
    }
    Ok(own.iter().cloned().chain(std::iter::once(app)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sciencecraft_launcher_core::release::release_from_sums;

    fn release(repo: &str) -> LatestRelease {
        LatestRelease::Found(release_from_sums(repo, "v1.0.0", &[("a".repeat(64), "Tool-1.0.0-linux-x86_64.AppImage".into())]))
    }

    #[test]
    fn a_renamed_repository_is_added_under_its_new_name() {
        let redirect = |url: &str| {
            Ok(Some(if url.contains("/old/") {
                "https://github.com/new/tool-app/releases/latest".to_string()
            } else {
                "https://github.com/new/tool-app/releases/tag/v1.0.0".to_string()
            }))
        };
        let (app, _) = look_up("https://github.com/old/tool", "tool", redirect, |q| release(&q.repo)).unwrap();
        assert_eq!((app.repo.as_str(), app.stem.as_deref()), ("new/tool-app", Some("Tool")));
    }

    /// A private repository answers 404 to a request without a token; the releases, which a
    /// token could read, must then never be asked for.
    #[test]
    fn a_repository_that_is_not_public_is_refused_before_its_releases_are_read() {
        let asked = std::cell::Cell::new(false);
        let latest = |q: &ReleaseQuery| {
            asked.set(true);
            release(&q.repo)
        };
        assert!(look_up("a/private", "tool", |_| Ok(None), latest).is_err());
        assert!(look_up("a/b", "tool", |_| Ok(Some("https://sign-in.example/a/b".into())), latest).is_err());
        assert!(look_up("a/b", "tool", |_| Err("offline".into()), latest).is_err());
        assert!(!asked.get());
    }

    #[test]
    fn a_release_without_builds_is_refused() {
        let here = |_: &str| Ok(Some("https://github.com/a/b/releases/tag/v1".to_string()));
        assert!(look_up("a/b", "tool", here, |_| LatestRelease::None).is_err());
        assert!(look_up("a/b", "tool", here, |_| LatestRelease::Found(Release::default())).is_err());
    }

    #[test]
    fn a_damaged_file_is_an_error_and_not_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("own.json");
        assert_eq!(load(&path), Ok(Vec::new()));
        let app = UserApp { repo: "a/b".into(), stem: None, section: "tool".into() };
        let own = with(&[], app.clone(), &[]).unwrap();
        assert!(with(&own, app, &[]).is_err(), "added twice");
        save(&path, &own).unwrap();
        assert_eq!(load(&path), Ok(own));
        std::fs::write(&path, "{").unwrap();
        assert!(load(&path).is_err());
    }
}
