//! The apps' own icons, downloaded from their repositories instead of shipped with the launcher.
//!
//! An app of the signed catalog names its picture at a pinned commit with its SHA-256
//! (`CraftApp::remote_icon`). An app the person added has no such pin: its icon is looked for where
//! projects commonly keep one, and only ever shown. Each is saved under `cache/remote-icons`, so it
//! is downloaded once and is there offline. Without one, the built-in picture stays.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use sciencecraft_launcher_core::CraftApp;
use sciencecraft_launcher_core::hosted_catalog::{MAX_ICON_BYTES, png_fits, valid_icon};

/// Where projects keep a PNG of their icon, most telling first.
const COMMON_PLACES: [&str; 8] = [
    "src-tauri/icons/128x128.png",
    "assets/app-icon/icon.png",
    "assets/icon.png",
    "assets/app-icon.png",
    "resources/icon.png",
    "app-icon.png",
    "icon.png",
    "assets/logo.png",
];

/// How long what was found for an added app, or that nothing was, is good for.
const ASK_AGAIN: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The icons this run has, for what draws them outside the window (the Linux menu).
static LOADED: Mutex<Option<HashMap<&'static str, Vec<u8>>>> = Mutex::new(None);

/// The app's own icon when this run has it, else the built-in one.
pub fn best(app: &CraftApp) -> Option<Vec<u8>> {
    let loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner).as_ref().and_then(|icons| icons.get(app.id).cloned());
    loaded.or_else(|| sciencecraft_launcher_core::catalog::app_icon_png(app.id).map(<[u8]>::to_vec))
}

/// The app's own icon: the saved copy, else what `get` downloads (`None` for a missing file).
pub fn load(app: &CraftApp, cache: &Path, get: impl Fn(&str, usize) -> Result<Option<Vec<u8>>, String>) -> Option<Vec<u8>> {
    let folder = cache.join("remote-icons");
    let png = match app.remote_icon {
        Some((url, sha256)) => pinned(app, &folder.join(format!("{}-{sha256}.png", app.id)), url, sha256, get),
        None if app.user_added => found(app, &folder.join(format!("added-{}.png", app.repo.replace('/', "--"))), get),
        None => None,
    }?;
    LOADED.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(app.id, png.clone());
    Some(png)
}

fn save(path: &Path, bytes: &[u8]) {
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = crate::paths::write_atomic(path, bytes);
}

fn saved(path: &Path) -> Option<Vec<u8>> {
    crate::hosted_catalog::read_capped(path, MAX_ICON_BYTES)
}

fn pinned(app: &CraftApp, path: &Path, url: &str, sha256: &str, get: impl Fn(&str, usize) -> Result<Option<Vec<u8>>, String>) -> Option<Vec<u8>> {
    if let Some(bytes) = saved(path).filter(|bytes| valid_icon(bytes, sha256)) {
        return Some(bytes);
    }
    match get(url, MAX_ICON_BYTES) {
        Ok(Some(bytes)) if valid_icon(&bytes, sha256) => {
            save(path, &bytes);
            Some(bytes)
        }
        Ok(_) => {
            log::warn!("{}'s icon at {url} is missing or doesn't match its checksum", app.id);
            None
        }
        Err(e) => {
            log::info!("{}'s icon couldn't be downloaded: {e}", app.id);
            None
        }
    }
}

/// An empty saved file says that the repository was looked through and has no icon we know of.
fn found(app: &CraftApp, path: &Path, get: impl Fn(&str, usize) -> Result<Option<Vec<u8>>, String>) -> Option<Vec<u8>> {
    let known = saved(path);
    let fresh = std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .is_ok_and(|at| SystemTime::now().duration_since(at).is_ok_and(|age| age < ASK_AGAIN));
    let known_icon = known.clone().filter(|bytes| png_fits(bytes));
    if fresh && known.is_some_and(|bytes| bytes.is_empty() || png_fits(&bytes)) {
        return known_icon;
    }
    for place in COMMON_PLACES {
        match get(&format!("https://raw.githubusercontent.com/{}/HEAD/{place}", app.repo), MAX_ICON_BYTES) {
            Ok(Some(bytes)) if png_fits(&bytes) => {
                save(path, &bytes);
                return Some(bytes);
            }
            // Not there, or not a picture we can show: the next place may have one.
            Ok(_) => {}
            Err(e) if e.contains("more than") => {}
            Err(e) => {
                log::info!("{}'s icon couldn't be looked up: {e}", app.id);
                return known_icon;
            }
        }
    }
    save(path, &[]);
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use sciencecraft_launcher_core::user_apps::{UserApp, merged};
    use std::cell::RefCell;

    fn added(name: &str) -> CraftApp {
        merged(&[], &[UserApp { repo: format!("someone/{name}"), stem: None, section: "tool".into() }])[0]
    }

    fn png() -> Vec<u8> {
        sciencecraft_launcher_core::catalog::app_icon_png("photoncraft").unwrap().to_vec()
    }

    #[test]
    fn an_added_apps_icon_is_looked_for_once_and_then_read_from_disk() {
        let dir = tempfile::tempdir().unwrap();
        let app = added("icon-one");
        let asked = RefCell::new(Vec::new());
        let get = |url: &str, _| {
            asked.borrow_mut().push(url.to_string());
            Ok(match url {
                u if u.ends_with("/HEAD/assets/icon.png") => Some(png()),
                u if u.ends_with("128x128.png") => Some(b"<html>".to_vec()),
                _ => None,
            })
        };
        assert_eq!(load(&app, dir.path(), get), Some(png()));
        assert!(asked.borrow().iter().all(|url| url.starts_with("https://raw.githubusercontent.com/someone/icon-one/")));
        assert_eq!(best(&app), Some(png()));
        assert_eq!(load(&app, dir.path(), |_, _| panic!("asked again")), Some(png()));
    }

    #[test]
    fn a_repository_without_an_icon_is_not_searched_at_every_start_but_a_failure_is_tried_again() {
        let dir = tempfile::tempdir().unwrap();
        let app = added("icon-two");
        assert_eq!(load(&app, dir.path(), |_, _| Err("offline".into())), None);
        let asked = RefCell::new(0);
        let get = |_: &str, _| {
            *asked.borrow_mut() += 1;
            Ok(None)
        };
        assert_eq!(load(&app, dir.path(), get), None);
        let first = *asked.borrow();
        assert!(first > 0);
        assert_eq!(load(&app, dir.path(), get), None);
        assert_eq!(*asked.borrow(), first);
    }

    #[test]
    fn a_catalog_icon_that_does_not_match_its_checksum_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("solidcraft").unwrap();
        assert_eq!(load(app, dir.path(), |_, _| Ok(Some(png()))), None);
        assert_eq!(best(app), sciencecraft_launcher_core::catalog::app_icon_png("solidcraft").map(<[u8]>::to_vec));
    }
}
