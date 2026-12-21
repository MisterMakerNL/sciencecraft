//! Windows only: embed the app icon and version info (VERSIONINFO) into `sciencecraft-launcher.exe`.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `SCIENCECRAFT_LAUNCHER_REQUIRE_WINRES=1` (set
//! by the release packaging) turns it into an error.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/sciencecraft-launcher.ico");
    println!("cargo:rerun-if-env-changed=SCIENCECRAFT_LAUNCHER_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // The exe's own imports come only from System32 (`LOAD_LIBRARY_SEARCH_SYSTEM32`), never its
    // folder: a per-user install's folder is writable by the person's programs. Checked on
    // Windows 11 with a planted `version.dll`. It doesn't cover DLLs that system DLLs load later,
    // which is why elevated work runs in `sciencecraft-launcher-helper` instead.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    // The resource compiler runs in the build's output folder and refuses a relative path, or a
    // long one through `..` (RC2135), which left the exe without its icon: so it gets a copy there.
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/app-icon/sciencecraft-launcher.ico");
    let icon = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("sciencecraft-launcher.ico");
    if let Err(e) = std::fs::copy(&source, &icon) {
        println!("cargo:warning=couldn't copy the app icon ({e})");
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(&icon.to_string_lossy())
        .set("ProductName", "ScienceCraft")
        .set("FileDescription", "ScienceCraft")
        .set("CompanyName", "OpenSourceCAD")
        .set("LegalCopyright", "Copyright (c) the ScienceCraft authors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "sciencecraft-launcher.exe")
        .set("InternalName", "sciencecraft-launcher");
    if let Err(e) = res.compile() {
        if std::env::var_os("SCIENCECRAFT_LAUNCHER_REQUIRE_WINRES").is_some() {
            println!("cargo:warning=embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=sciencecraft-launcher.exe built without icon/version resources: {e}");
    }
}
