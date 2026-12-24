//! Closing an app the person agreed to have closed, so it can be updated, moved or removed.
//!
//! The app is asked, never forced: on Windows its windows get the message their close button sends,
//! on a Mac it is asked to quit, and either can still ask about unsaved work. Linux has no such
//! request that works on every desktop, so the process gets `SIGTERM`, which most apps end on at
//! once; the question the person answers warns them to save first.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::http::Stop;
use crate::process;

/// How long an app gets to close: long enough to answer its question about unsaved work.
const CLOSE_WAIT: Duration = Duration::from_secs(120);

/// Whether [`close`] works here. Inside a Flatpak sandbox the host's processes are out of reach.
pub(crate) fn supported() -> bool {
    cfg!(any(windows, target_os = "macos", target_os = "linux")) && !process::in_sandbox()
}

/// Asks the copy of `name` at `path` (an exe, an AppImage or a `.app`) to close, and waits until
/// it has. `stop` ends the wait. An app that is not running is closed already.
pub(crate) fn close(name: &str, path: &Path, stop: &Stop) -> Result<(), String> {
    close_within(name, path, stop, CLOSE_WAIT)
}

fn close_within(name: &str, path: &Path, stop: &Stop, wait: Duration) -> Result<(), String> {
    if !process::is_running(path) {
        return Ok(());
    }
    // With nobody to ask there is no answer to wait for, only a program that may be ending already.
    let wait = if ask(path)? { wait } else { wait.min(Duration::from_secs(5)) };
    let deadline = Instant::now() + wait;
    while process::is_running(path) {
        stop.check()?;
        if Instant::now() >= deadline {
            return Err(format!("{name} didn't close. It may be asking about unsaved work. Close it yourself, then try again."));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Ok(())
}

/// Sends every process started from `path` what a click on the window's close button sends. Like its
/// counterparts for the other systems, it says whether there was a process to ask.
#[cfg(windows)]
fn ask(path: &Path) -> Result<bool, String> {
    use winsafe::{HPROCESS, HPROCESSLIST, co};

    let failed = |e: co::ERROR| format!("couldn't list the running programs ({e})");
    let mut list = HPROCESSLIST::CreateToolhelp32Snapshot(co::TH32CS::SNAPPROCESS, None).map_err(failed)?;
    // The handles are held until taskkill is done, so Windows can't give an id to another process.
    let mut found = Vec::new();
    for entry in list.iter_processes() {
        let entry = entry.map_err(failed)?;
        // Another account's process can't be opened: not ours to close.
        let Ok(running) = HPROCESS::OpenProcess(co::PROCESS::QUERY_LIMITED_INFORMATION, false, entry.th32ProcessID) else { continue };
        let Ok(image) = running.QueryFullProcessImageName(co::PROCESS_NAME::WIN32) else { continue };
        if crate::portable::same_windows_path(Path::new(&image), path) {
            found.push((entry.th32ProcessID, running));
        }
    }
    if found.is_empty() {
        return Ok(false);
    }
    let mut taskkill = process::command(process::windows_system_program(r"System32\taskkill.exe")?);
    // Without /F the windows are asked to close and nothing is ended by force.
    for (id, _) in &found {
        taskkill.args(["/PID", &id.to_string()]);
    }
    // It also fails when one of several processes has no window; whether the app closed is what counts.
    if let Err(e) = process::run_command(taskkill, "taskkill", Duration::from_secs(15)) {
        log::info!("asking {} to close: {e}", path.display());
    }
    Ok(true)
}

/// Quits the bundle at `path` the way its own Quit menu does.
#[cfg(target_os = "macos")]
fn ask(path: &Path) -> Result<bool, String> {
    use objc2_app_kit::NSRunningApplication;

    let real = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let bundle = real(path);
    let mut asked = false;
    for id in process::running_ids(path) {
        let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(id) else { continue };
        let started_from = app.bundleURL().and_then(|url| url.path()).map(|at| real(Path::new(&at.to_string())));
        if started_from.as_deref() == Some(bundle.as_path()) {
            asked |= app.terminate();
        }
    }
    Ok(asked)
}

/// Ends the processes started from `path` with `SIGTERM`.
#[cfg(target_os = "linux")]
fn ask(path: &Path) -> Result<bool, String> {
    use rustix::process::{Pid, Signal, kill_process};

    let program = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let processes = std::fs::read_dir("/proc").map_err(|e| format!("couldn't list the running programs ({e})"))?;
    // An AppImage runs its app from a folder it mounts, and keeps a process of its own to serve that
    // folder. The app's processes are asked and the folder's is not: it ends by itself once they have.
    let (mut mounted, mut direct) = (Vec::new(), Vec::new());
    for entry in processes.flatten() {
        let Some(id) = entry.file_name().to_str().and_then(|id| id.parse::<i32>().ok()) else { continue };
        // Another user's process can't be read: not ours to close.
        let Ok(exe) = std::fs::read_link(entry.path().join("exe")) else { continue };
        if exe.starts_with(&program) {
            direct.push(id);
        } else if std::fs::read(entry.path().join("environ")).is_ok_and(|environ| runs_from_appimage(&environ, &exe, path, &program)) {
            mounted.push(id);
        }
    }
    let own = i32::try_from(std::process::id()).ok();
    let mut asked = false;
    for id in if mounted.is_empty() { direct } else { mounted } {
        let Some(pid) = Pid::from_raw(id).filter(|_| Some(id) != own) else { continue };
        match kill_process(pid, Signal::TERM) {
            Ok(()) => asked = true,
            Err(e) => log::info!("asking {} to close: {e}", path.display()),
        }
    }
    Ok(asked)
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn ask(_path: &Path) -> Result<bool, String> {
    Err("Closing an app isn't supported on this system.".into())
}

/// Whether a process with this environment and program is the app inside the AppImage at `path`.
/// A program the app started inherits `APPIMAGE` too, but doesn't run from the mounted folder.
#[cfg(target_os = "linux")]
fn runs_from_appimage(environ: &[u8], exe: &Path, path: &Path, program: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;

    let value = |name: &[u8]| {
        let found = environ.split(|b| *b == 0).find_map(|entry| entry.strip_prefix(name)?.strip_prefix(b"="))?;
        Some(Path::new(std::ffi::OsStr::from_bytes(found)))
    };
    let image = value(b"APPIMAGE").is_some_and(|image| image == path || image == program);
    image && value(b"APPDIR").is_some_and(|dir| dir.is_absolute() && dir.parent().is_some() && exe.starts_with(dir))
}

#[cfg(target_os = "linux")]
#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command};

    fn start(program: &Path, configure: impl FnOnce(&mut Command)) -> Child {
        let mut command = Command::new(program);
        command.arg("600");
        configure(&mut command);
        command.spawn().unwrap()
    }

    fn sleeper(dir: &Path, name: &str) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::copy("/bin/sleep", &path).unwrap();
        path
    }

    fn ended(child: &mut Child) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if child.try_wait().unwrap().is_some() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn only_the_copy_that_was_asked_for_is_closed() {
        let dir = tempfile::tempdir().unwrap();
        let app = sleeper(dir.path(), "app");
        let other = sleeper(dir.path(), "other");
        let mut running = start(&app, |_| {});
        // Started with the app's path among its arguments, like an editor with that file open.
        let mut neighbour = start(&other, |c| {
            c.env("APPIMAGE", &app);
        });
        ask(&app).unwrap();
        assert!(ended(&mut running));
        assert!(neighbour.try_wait().unwrap().is_none(), "another program was closed");
        neighbour.kill().unwrap();
        neighbour.wait().unwrap();
        assert!(!process::is_running(&app));
        close("App", &app, &Stop::default()).unwrap();
    }

    /// A program that ignores the request is left running, and the wait ends in words.
    #[test]
    fn an_app_that_stays_open_is_not_forced() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("app");
        std::fs::copy("/bin/sh", &app).unwrap();
        let ready = dir.path().join("ready");
        let script = format!("trap '' TERM; : > '{}'; while :; do sleep 0.1; done", ready.display());
        let mut running = Command::new(&app).args(["-c", &script]).spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !ready.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        let error = close_within("App", &app, &Stop::default(), Duration::ZERO).unwrap_err();
        let still_open = running.try_wait().unwrap().is_none();
        running.kill().unwrap();
        running.wait().unwrap();
        assert!(still_open);
        assert!(error.contains("App didn't close"), "{error}");
    }

    #[test]
    fn an_appimage_ends_its_app_and_not_the_process_serving_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let mount = dir.path().join("mount");
        std::fs::create_dir(&mount).unwrap();
        let image = sleeper(dir.path(), "App.AppImage");
        let inner = sleeper(&mount, "app");
        let mut serving = start(&image, |_| {});
        let mut app = start(&inner, |c| {
            c.env("APPIMAGE", &image).env("APPDIR", &mount);
        });
        ask(&image).unwrap();
        assert!(ended(&mut app));
        assert!(serving.try_wait().unwrap().is_none());
        // With the app gone, what is left of the copy may end too.
        close("App", &image, &Stop::default()).unwrap();
        assert!(ended(&mut serving));
    }
}
