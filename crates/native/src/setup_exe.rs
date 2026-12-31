//! Windows `setup.exe` installers (`PackageKind::SetupExe`): the apps that ship one build it with
//! Inno Setup or NSIS. The installer is told which by its own bytes, run silently with that
//! framework's switches, and the installed copy is then found in Windows' list of installed apps
//! (the `Uninstall` registry keys). Removing it runs the uninstall command that list records.
//!
//! The installer is the publisher's own program from its GitHub release, checked against the
//! release's checksum before it gets here. It may ask Windows for administrator rights itself.

use std::path::{Path, PathBuf};

use sciencecraft_launcher_core::{CraftApp, version};

/// The installer frameworks the apps use. Any other is refused: its switches are unknown, and an
/// installer that isn't told to be silent would wait for answers nobody gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framework {
    Inno,
    Nsis,
}

/// How much of an installer is read to tell its framework (both mark the start of the file).
const SCAN_BYTES: u64 = 16 << 20;

/// The framework that built an installer, from its bytes.
pub fn framework_of(bytes: &[u8]) -> Option<Framework> {
    let has = |needle: &[u8]| bytes.windows(needle.len()).any(|window| window == needle);
    if has(b"Inno Setup Setup Data") {
        Some(Framework::Inno)
    } else if has(b"NullsoftInst") || has(b"Nullsoft Install System") {
        Some(Framework::Nsis)
    } else {
        None
    }
}

/// [`framework_of`] the installer at `file`.
pub fn framework(file: &Path) -> Result<Framework, String> {
    use std::io::Read;
    let mut head = Vec::new();
    std::fs::File::open(file).and_then(|f| f.take(SCAN_BYTES).read_to_end(&mut head)).map_err(|e| e.to_string())?;
    framework_of(&head).ok_or_else(|| {
        "This installer isn't made with Inno Setup or NSIS, so ScienceCraft can't run it on its own. Download it from the app's releases instead."
            .into()
    })
}

/// The switches that install without questions, for this account only when the app's installer
/// offers that choice ([`CraftApp::per_user_setup`]). `all_users`: the copy it updates is installed
/// for all users. An NSIS installer that offers both would, run silently and not told, put a second
/// copy in the account's own folder; one that doesn't ignores the switch. Inno Setup keeps the
/// earlier copy's choice by itself.
pub fn install_args(framework: Framework, per_user: bool, all_users: bool) -> &'static [&'static str] {
    match framework {
        Framework::Nsis if all_users => &["/S", "/AllUsers"],
        Framework::Nsis if per_user => &["/S", "/currentuser"],
        Framework::Inno => &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"],
        Framework::Nsis => &["/S"],
    }
}

/// The switches that uninstall without questions.
pub fn uninstall_args(framework: Framework) -> &'static [&'static str] {
    match framework {
        Framework::Inno => &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"],
        Framework::Nsis => &["/S"],
    }
}

/// Whether an installed-apps entry named `display` is `app`: one of its names, alone or followed by
/// something that isn't a letter or digit ("InventCraft 0.6.4", not "InventCraftHelper").
pub fn names_app(display: &str, app: &CraftApp) -> bool {
    let display = display.trim();
    app.names().any(|name| {
        display.get(..name.len()).is_some_and(|start| start.eq_ignore_ascii_case(name))
            && display.get(name.len()..).is_some_and(|rest| rest.chars().next().is_none_or(|c| !c.is_alphanumeric()))
    })
}

/// Whether an installed-apps entry named `display` is a copy of `app` itself, for one the launcher
/// didn't install: one of its names alone, or with a version or a note in brackets ("MitCad 0.99.0",
/// "InventCraft version 0.6.4", "OrcaSlicer (x64)"), not another product that starts with it
/// ("KiCad Library Tools").
fn names_copy(display: &str, app: &CraftApp) -> bool {
    let display = display.trim();
    app.names().any(|name| {
        let Some((start, rest)) = display.split_at_checked(name.len()) else { return false };
        let after = rest.trim_start().to_ascii_lowercase();
        let version = after.strip_prefix("version").map_or(after.as_str(), str::trim_start);
        let version = version.strip_prefix('v').unwrap_or(version);
        start.eq_ignore_ascii_case(name)
            && (after.is_empty()
                || (rest.starts_with(char::is_whitespace) && (after.starts_with('(') || version.starts_with(|c: char| c.is_ascii_digit()))))
    })
}

/// The names the program of `app` may have, without `.exe`.
fn program_names(app: &CraftApp) -> impl Iterator<Item = &'static str> + '_ {
    app.exe_stems().chain(std::iter::once(app.name))
}

/// An uninstall command line split into its program (quoted, or up to `.exe`) and arguments.
pub fn split_command(command: &str) -> Option<(PathBuf, Vec<String>)> {
    let command = command.trim();
    let (program, rest) = if let Some(quoted) = command.strip_prefix('"') {
        let end = quoted.find('"')?;
        (&quoted[..end], &quoted[end + 1..])
    } else {
        let end = command.to_ascii_lowercase().find(".exe")? + ".exe".len();
        (&command[..end], &command[end..])
    };
    let program = PathBuf::from(program.trim());
    (program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))).then(|| (program, rest.split_whitespace().map(str::to_owned).collect()))
}

/// The program of `app` an installed-apps entry points at: `<name>.exe` in its install folder (or
/// that folder's `bin`), else the program its icon names when that is the app's or lies in the
/// install folder itself: Tauri's installers name the app's own program there, under any name.
pub fn program_in(app: &CraftApp, location: Option<&str>, icon: Option<&str>) -> Option<PathBuf> {
    let names: Vec<&str> = program_names(app).collect();
    if let Some(dir) = location.map(|l| l.trim().trim_matches('"')).filter(|l| !l.is_empty()) {
        let dir = Path::new(dir);
        for folder in [dir.to_path_buf(), dir.join("bin")] {
            if let Some(found) = names.iter().map(|n| folder.join(format!("{n}.exe"))).find(|p| p.is_file()) {
                return Some(found);
            }
        }
    }
    let icon = icon?.trim();
    let icon = icon.rsplit_once(',').filter(|(_, index)| index.trim().parse::<i32>().is_ok()).map_or(icon, |(path, _)| path);
    let icon = PathBuf::from(icon.trim().trim_matches('"'));
    let stem = icon.file_stem()?.to_str()?;
    let lower = stem.to_ascii_lowercase();
    let remover = lower.starts_with("unins") || lower.contains("setup");
    let in_folder = location
        .map(|l| l.trim().trim_matches('"'))
        .filter(|l| !l.is_empty())
        .is_some_and(|folder| !remover && icon.parent().is_some_and(|parent| parent == Path::new(folder)));
    (icon.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        && (in_folder || names.iter().any(|n| n.eq_ignore_ascii_case(stem)))
        && icon.is_file())
    .then_some(icon)
}

/// What Windows' list of installed apps says about a copy a `setup.exe` installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its name there (`DisplayName`).
    pub display: String,
    /// Whether it is in the machine's list: installed for all users.
    pub all_users: bool,
    pub program: Option<PathBuf>,
    pub version: Option<String>,
    pub uninstall: Option<String>,
    pub quiet_uninstall: Option<String>,
    /// Inno Setup names its entry `<AppId>_is1`.
    pub inno: bool,
}

/// The entry of the copy an installer of version `wanted` just made: the one that says so, else the
/// newest. Several versions of an app can be installed side by side (KiCad 9 and 10).
#[cfg_attr(not(windows), allow(dead_code))]
fn installed_entry(entries: Vec<Entry>, wanted: &str) -> Option<Entry> {
    let wanted = version::parse(wanted);
    if let Some(exact) = entries.iter().find(|entry| wanted.is_some() && version_of(entry) == wanted) {
        return Some(exact.clone());
    }
    newest(entries)
}

fn version_of(entry: &Entry) -> Option<version::Version> {
    entry.version.as_deref().and_then(version::parse)
}

/// The entry with the highest version, the account's own before the machine's.
fn newest(entries: Vec<Entry>) -> Option<Entry> {
    // `max_by` keeps the last of equals; the account's own entries come first, so go backwards.
    entries.into_iter().rev().max_by(|a, b| match (version_of(a), version_of(b)) {
        (Some(a), Some(b)) => version::compare(&a, &b),
        (a, b) => a.is_some().cmp(&b.is_some()),
    })
}

/// The copy of `app` among `entries` to show as installed when the launcher has no record of one: the
/// newest whose name and program are both the app's. An entry whose program is gone is a leftover,
/// not an installed app.
#[cfg_attr(not(windows), allow(dead_code))]
fn found_copy(app: &CraftApp, entries: Vec<Entry>) -> Option<Entry> {
    // The person named an added app themselves, and nobody checked that name: only a recorded copy is its.
    if app.user_added {
        return None;
    }
    let own_program = |entry: &Entry| {
        let stem = entry.program.as_ref().and_then(|p| p.file_stem()).and_then(|s| s.to_str());
        stem.is_some_and(|stem| program_names(app).any(|name| name.eq_ignore_ascii_case(stem)))
    };
    newest(entries.into_iter().filter(|entry| names_copy(&entry.display, app) && own_program(entry)).collect())
}

/// Whether the copy whose program is `program` is installed for all users, as `entries` say.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_for_all_users(entries: &[Entry], program: &Path) -> bool {
    entries.iter().any(|e| e.all_users && e.program.as_ref().is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(program.as_os_str())))
}

/// The entry to remove for the copy whose program is `program`. When none names that program, the
/// only entry there is; with several, none: another version the person installed must stay.
#[cfg_attr(not(windows), allow(dead_code))]
fn entry_of(entries: Vec<Entry>, program: &Path) -> Option<Entry> {
    let same = |entry: &Entry| entry.program.as_ref().is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(program.as_os_str()));
    if let Some(found) = entries.iter().find(|entry| same(entry)) {
        return Some(found.clone());
    }
    let mut entries = entries.into_iter();
    entries.next().filter(|_| entries.next().is_none())
}

/// The installed-apps entries for `app` that aren't Windows Installer (MSI) ones, from the
/// account's list, then the machine's (both views).
#[cfg(windows)]
pub fn find_all(app: &CraftApp) -> Vec<Entry> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};
    const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut found = Vec::new();
    for (hive, view) in [(HKEY_CURRENT_USER, 0), (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY), (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY)] {
        let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(UNINSTALL, KEY_READ | view) else { continue };
        for name in root.enum_keys().flatten() {
            let Ok(key) = root.open_subkey_with_flags(&name, KEY_READ | view) else { continue };
            if key.get_value::<u32, _>("WindowsInstaller").is_ok_and(|msi| msi == 1) {
                continue;
            }
            let Ok(display) = key.get_value::<String, _>("DisplayName") else { continue };
            if !names_app(&display, app) {
                continue;
            }
            let location: Option<String> = key.get_value("InstallLocation").ok();
            let icon: Option<String> = key.get_value("DisplayIcon").ok();
            found.push(Entry {
                all_users: hive == HKEY_LOCAL_MACHINE,
                program: program_in(app, location.as_deref(), icon.as_deref()),
                version: key.get_value("DisplayVersion").ok(),
                uninstall: key.get_value("UninstallString").ok(),
                quiet_uninstall: key.get_value("QuietUninstallString").ok(),
                inno: name.ends_with("_is1"),
                display,
            });
        }
    }
    found
}

/// The copy of `app` its own `setup.exe` installed outside the launcher, from Windows' list of
/// installed apps.
#[cfg(windows)]
pub fn detect(app: &CraftApp) -> Option<sciencecraft_launcher_core::Installed> {
    let entry = found_copy(app, find_all(app))?;
    let version = version_of(&entry);
    let program = entry.program?;
    Some(sciencecraft_launcher_core::Installed {
        version: version.or_else(|| crate::detect::windows::executable_version(&program)),
        source: sciencecraft_launcher_core::InstallSource::SetupExe,
        location: program.display().to_string(),
        package: None,
        externally_managed: false,
        origin: None,
        installation: None,
    })
}

/// Runs the installer of `version` at `file` silently and returns the program it installed.
/// `replaced` is the program of the copy it updates, which stays for all users when it is now.
#[cfg(windows)]
pub fn install(app: &CraftApp, file: &Path, version: &str, replaced: Option<&Path>) -> Result<PathBuf, String> {
    let framework = framework(file)?;
    let all_users = replaced.is_some_and(|program| is_for_all_users(&find_all(app), program));
    let status = std::process::Command::new(file)
        .args(install_args(framework, app.per_user_setup, all_users))
        .status()
        .map_err(|e| format!("couldn't start {}'s installer ({e})", app.name))?;
    if !status.success() && all_users {
        return Err(format!(
            "{}'s installer stopped without finishing the update. This copy is installed for all users, so updating it needs an administrator. You can also run the app's own installer from its website.",
            app.name
        ));
    }
    if !status.success() {
        return Err(format!(
            "{}'s installer stopped without installing (exit code {}).",
            app.name,
            status.code().map_or_else(|| "none".into(), |c| c.to_string())
        ));
    }
    let entry = installed_entry(find_all(app), version)
        .ok_or_else(|| format!("{}'s installer finished, but {} isn't in Windows' list of installed apps.", app.name, app.name))?;
    entry.program.ok_or_else(|| format!("{} is installed, but ScienceCraft couldn't find its program. Open it from the Start menu.", app.name))
}

/// Removes the copy a `setup.exe` installed whose program is `program`, with the uninstall command Windows recorded for it,
/// and waits (up to a minute) until it has left the list of installed apps.
#[cfg(windows)]
pub fn uninstall(app: &CraftApp, program: &Path) -> Result<(), String> {
    let entry = entry_of(find_all(app), program).ok_or_else(|| format!("{} isn't in Windows' list of installed apps any more.", app.name))?;
    let (command, silent): (&str, &[&str]) = match (&entry.quiet_uninstall, &entry.uninstall) {
        (Some(quiet), _) => (quiet, &[]),
        (None, Some(plain)) => (plain, uninstall_args(if entry.inno { Framework::Inno } else { Framework::Nsis })),
        (None, None) => return Err(format!("Windows has no uninstall command for {}. Remove it in Settings > Apps.", app.name)),
    };
    let (program, mut args) = split_command(command).ok_or_else(|| format!("couldn't read {}'s uninstall command", app.name))?;
    args.extend(silent.iter().map(|s| (*s).to_owned()));
    std::process::Command::new(&program).args(&args).status().map_err(|e| format!("couldn't start {}'s uninstaller ({e})", app.name))?;
    // Both frameworks' uninstallers can hand over to a copy of themselves and return early.
    for _ in 0..120 {
        // By its uninstall command: the entry can outlast the program's own file.
        if !find_all(app).iter().any(|left| left.uninstall == entry.uninstall) {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    Err(format!("{}'s uninstaller ran, but {} is still in Windows' list of installed apps.", app.name, app.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str) -> &'static CraftApp {
        CraftApp::by_id(id).unwrap()
    }

    #[test]
    fn the_framework_is_told_by_the_installers_bytes() {
        let mut inno = vec![0u8; 4096];
        inno.extend_from_slice(b"Inno Setup Setup Data (6.7.0)");
        assert_eq!(framework_of(&inno), Some(Framework::Inno));
        assert_eq!(framework_of(b"MZ....NullsoftInst...."), Some(Framework::Nsis));
        assert_eq!(framework_of(b"MZ an unknown installer"), None);
    }

    #[test]
    fn a_side_by_side_version_is_neither_opened_nor_removed() {
        let entry = |version: &str| Entry {
            display: format!("KiCad {version}"),
            all_users: false,
            program: Some(PathBuf::from(format!("KiCad/{version}/bin/kicad.exe"))),
            version: Some(version.into()),
            uninstall: None,
            quiet_uninstall: None,
            inno: false,
        };
        let (nine, ten) = (entry("9.0.9"), entry("10.0.9"));
        let both = || vec![nine.clone(), ten.clone()];
        assert_eq!(installed_entry(both(), "9.0.9"), Some(nine.clone()));
        assert_eq!(installed_entry(both(), "10.0.9"), Some(ten.clone()));
        assert_eq!(installed_entry(both(), "unknown"), Some(ten.clone()), "the newest");
        assert_eq!(entry_of(both(), Path::new("kicad/9.0.9/BIN/kicad.exe")), Some(nine.clone()));
        assert_eq!(entry_of(both(), Path::new("elsewhere/kicad.exe")), None, "never a guess between two");
        assert_eq!(entry_of(vec![ten.clone()], Path::new("elsewhere/kicad.exe")), Some(ten));
    }

    #[test]
    fn an_entry_names_the_app_only_by_one_of_its_names() {
        let invent = app("inventcraft");
        assert!(names_app("InventCraft", invent));
        assert!(names_app("InventCraft 0.6.4", invent));
        assert!(names_app("inventcraft version 0.6.4", invent));
        assert!(!names_app("InventCraftHelper", invent));
        assert!(!names_app("Invent", invent));
    }

    fn listed(display: &str, program: &str, version: &str, all_users: bool) -> Entry {
        Entry {
            display: display.into(),
            all_users,
            program: Some(PathBuf::from(program)),
            version: Some(version.into()),
            uninstall: None,
            quiet_uninstall: None,
            inno: false,
        }
    }

    /// The names and programs the apps' own installers register (issue #4: a Mitcad installed
    /// from its website was not shown).
    #[test]
    fn a_copy_installed_outside_the_launcher_is_found() {
        for (id, display, program) in [
            ("mitcad", "MitCad 0.99.0", "Programs/Mitcad/bin/mitcad.exe"),
            ("inventcraft", "InventCraft 0.6.4", "Programs/InventCraft/InventCraft.exe"),
            ("ingetrazo", "IngeTrazo version 0.6.4", "IngeTrazo/IngeTrazo.exe"),
            ("camcraft", "CamCraft 0.32.0", "Programs/CamCraft/camcraft-ui.exe"),
            ("rustgis", "RustGIS", "Programs/RustGIS/rustgis.exe"),
        ] {
            let entry = listed(display, program, "0.6.4", false);
            assert_eq!(found_copy(app(id), vec![entry.clone()]), Some(entry), "{id}");
        }
    }

    #[test]
    fn another_product_or_a_leftover_entry_is_not_the_app() {
        let kicad = app("kicad");
        let found = |display: &str, program: &str| found_copy(kicad, vec![listed(display, program, "1.0", false)]).is_some();
        assert!(found("KiCad 10.0.9", "KiCad/10.0/bin/kicad.exe"));
        assert!(found("KiCad (x64)", "KiCad/10.0/bin/kicad.exe"));
        assert!(!found("KiCad Library Tools", "KiCad/10.0/bin/kicad.exe"));
        assert!(!found("KiCad-Viewer 2", "KiCad/10.0/bin/kicad.exe"));
        assert!(!found("KiCad 10.0.9", "Elsewhere/viewer.exe"));
        let gone = Entry { program: None, ..listed("KiCad 10.0.9", "", "10.0.9", false) };
        assert_eq!(found_copy(kicad, vec![gone]), None);
        let added = CraftApp { user_added: true, ..*kicad };
        assert_eq!(found_copy(&added, vec![listed("KiCad 10.0.9", "kicad.exe", "10.0.9", false)]), None);
    }

    #[test]
    fn the_newest_copy_is_shown_and_an_update_keeps_who_it_is_for() {
        let mine = listed("MitCad 0.98.0", "mine/mitcad.exe", "0.98.0", false);
        let everyones = listed("MitCad 0.99.0", "all/mitcad.exe", "0.99.0", true);
        let both = [mine, everyones.clone()];
        assert_eq!(found_copy(app("mitcad"), both.to_vec()), Some(everyones));
        assert!(is_for_all_users(&both, Path::new("ALL/mitcad.exe")));
        assert!(!is_for_all_users(&both, Path::new("mine/mitcad.exe")));
        assert_eq!(install_args(Framework::Nsis, false, true), ["/S", "/AllUsers"]);
        assert_eq!(install_args(Framework::Nsis, true, true), ["/S", "/AllUsers"]);
        assert_eq!(install_args(Framework::Nsis, true, false), ["/S", "/currentuser"]);
        assert_eq!(install_args(Framework::Nsis, false, false), ["/S"]);
    }

    #[test]
    fn uninstall_commands_split_into_program_and_arguments() {
        let (program, args) = split_command(r#""C:\Program Files\IngeTrazo\unins000.exe" /LOG"#).unwrap();
        assert_eq!(program, PathBuf::from(r"C:\Program Files\IngeTrazo\unins000.exe"));
        assert_eq!(args, ["/LOG"]);
        let (program, args) = split_command(r"C:\Users\a\AppData\Local\Mitcad\uninstall.exe").unwrap();
        assert_eq!(program, PathBuf::from(r"C:\Users\a\AppData\Local\Mitcad\uninstall.exe"));
        assert!(args.is_empty());
        assert_eq!(split_command("msiexec"), None);
    }

    #[test]
    fn the_program_is_found_in_the_install_folder_or_its_bin() {
        let dir = tempfile::tempdir().unwrap();
        let location = dir.path().join("Mitcad");
        std::fs::create_dir_all(location.join("bin")).unwrap();
        std::fs::write(location.join("bin").join("mitcad.exe"), b"MZ").unwrap();
        let found = program_in(app("mitcad"), Some(location.to_str().unwrap()), None);
        assert_eq!(found, Some(location.join("bin").join("mitcad.exe")));
        // CamCraft's program is camcraft-ui.exe (one of its names), named by the entry's icon.
        let cam = dir.path().join("camcraft-ui.exe");
        std::fs::write(&cam, b"MZ").unwrap();
        let icon = format!("{},0", cam.display());
        assert_eq!(program_in(app("camcraft"), None, Some(&icon)), Some(cam));
        assert_eq!(program_in(app("camcraft"), None, Some(r"C:\Windows\notepad.exe")), None, "another program");
        // A program under another name counts only in the install folder, and never the remover.
        for (name, found) in [("app.exe", true), ("uninstall.exe", false)] {
            let program = dir.path().join(name);
            std::fs::write(&program, b"MZ").unwrap();
            let (here, icon) = (format!("\"{}\"", dir.path().display()), format!("\"{}\"", program.display()));
            assert_eq!(program_in(app("mitcad"), Some(&here), Some(&icon)), found.then_some(program), "{name}");
            assert_eq!(program_in(app("mitcad"), Some(r"C:\Elsewhere"), Some(&icon)), None, "{name}");
        }
    }
}
