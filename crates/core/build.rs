#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey, pkcs8::DecodePublicKey};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

const PUBLIC_KEY_PEM: &str = include_str!("assets/launcher-catalog-public-key.pem");
/// The tests' key: trusted only with the `sample-apps` feature (catalog/sample/README.md).
const SAMPLE_PUBLIC_KEY_PEM: &str = include_str!("assets/sample-catalog-public-key.pem");
const MAX_CATALOG_BYTES: usize = 1 << 20;
const MAX_SIGNATURE_BYTES: usize = 128;
const MAX_ICON_BYTES: usize = 256 << 10;

#[derive(Deserialize)]
struct Manifest {
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    name: String,
    tagline: String,
    color: [u8; 3],
    ink_light: [u8; 3],
    ink_dark: [u8; 3],
    repo: String,
    former_repo: Option<String>,
    #[serde(default)]
    former_ids: Vec<String>,
    #[serde(default)]
    former_names: Vec<String>,
    kind: String,
    publisher: String,
    msi_publisher: Option<String>,
    bundle: Option<String>,
    #[serde(default)]
    former_bundles: Vec<String>,
    site: Option<String>,
    mac_team: Option<String>,
    mac_bundle_name: Option<String>,
    icon_sha256: String,
    #[serde(default)]
    groups: Vec<String>,
    section: Option<String>,
    web_app: Option<String>,
    download_page: Option<String>,
    program: Option<String>,
    release_index: Option<String>,
    #[serde(default)]
    portable_only: bool,
    #[serde(default)]
    desktop_categories: Vec<String>,
    startup_wm_class: Option<String>,
    remote_icon_url: Option<String>,
    remote_icon_sha256: Option<String>,
    details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    headline: String,
    about: String,
    platforms: String,
    #[serde(default)]
    features: Vec<Feature>,
    #[serde(default)]
    shots: Vec<Shot>,
}

#[derive(Deserialize)]
struct Feature {
    title: String,
    text: String,
}

#[derive(Deserialize)]
struct Shot {
    key: String,
    caption: String,
}

fn optional(s: &Option<String>) -> String {
    s.as_ref().map_or_else(|| "None".to_owned(), |v| format!("Some({v:?})"))
}

fn slice(items: &[String]) -> String {
    format!("&{items:?}")
}

fn verify_signature(bytes: &[u8], signature: &[u8], key: &VerifyingKey) -> Result<(), String> {
    if bytes.len() > MAX_CATALOG_BYTES || signature.len() > MAX_SIGNATURE_BYTES {
        return Err("catalog or signature exceeds byte limit".into());
    }
    let encoded = std::str::from_utf8(signature).map_err(|_| "signature is not UTF-8")?.trim();
    let decoded = STANDARD.decode(encoded).map_err(|_| "invalid base64 signature")?;
    let sig = Signature::from_slice(&decoded).map_err(|_| "invalid Ed25519 signature length")?;
    key.verify_strict(bytes, &sig).map_err(|_| "catalog signature does not match the pinned key".into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Whether this build is the tests' (the `sample-apps` feature), which reads catalog/sample/.
fn sample_apps() -> bool {
    env::var_os("CARGO_FEATURE_SAMPLE_APPS").is_some()
}

/// The catalog folder: `SCIENCECRAFT_CATALOG_DIR` when set, otherwise the repository's `catalog/`
/// (`catalog/sample/` for the tests' build).
fn catalog_dir() -> Result<PathBuf, Box<dyn Error>> {
    if let Ok(override_dir) = env::var("SCIENCECRAFT_CATALOG_DIR")
        && !override_dir.trim().is_empty()
    {
        return Ok(PathBuf::from(override_dir));
    }
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR missing")?);
    let catalog = manifest.join("..").join("..").join("catalog");
    Ok(if sample_apps() { catalog.join("sample") } else { catalog })
}

/// Reads with a byte limit, so a mistaken file can't blow up the build.
fn read_limited(path: &Path, max_bytes: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > max_bytes {
        return Err(format!("{} exceeds {max_bytes} bytes", path.display()).into());
    }
    Ok(bytes)
}

/// The signed catalog, checked against the pinned key before anything parses it.
fn load_verified_catalog(dir: &Path, key: &VerifyingKey) -> Result<(Vec<u8>, Vec<u8>), Box<dyn Error>> {
    let toml = read_limited(&dir.join("launcher-catalog.toml"), MAX_CATALOG_BYTES)?;
    let sig = read_limited(&dir.join("launcher-catalog.toml.sig"), MAX_SIGNATURE_BYTES)?;
    verify_signature(&toml, &sig, key).map_err(|e| format!("{e}: sign catalog/launcher-catalog.toml again with catalog/tools/build_catalog.py"))?;
    Ok((toml, sig))
}

/// An app's icon from `catalog/icons/<id>.png`, which must match the signed catalog's SHA-256.
fn load_verified_icon(dir: &Path, app: &App) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = read_limited(&dir.join("icons").join(format!("{}.png", app.id)), MAX_ICON_BYTES)?;
    if sha256_hex(&bytes) != app.icon_sha256 {
        return Err(format!("icon SHA-256 mismatch for {}: run catalog/tools/build_catalog.py again", app.id).into());
    }
    Ok(bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=assets/launcher-catalog-public-key.pem");
    println!("cargo:rerun-if-env-changed=SCIENCECRAFT_CATALOG_DIR");
    // The catalog, its signature and icons can change under an unchanged folder name.
    let dir = catalog_dir()?;
    println!("cargo:rerun-if-changed={}", dir.display());

    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);
    println!("cargo:rerun-if-changed=assets/sample-catalog-public-key.pem");
    let key = VerifyingKey::from_public_key_pem(if sample_apps() { SAMPLE_PUBLIC_KEY_PEM } else { PUBLIC_KEY_PEM })?;

    let (catalog_bytes, sig_bytes) = load_verified_catalog(&dir, &key)?;
    let catalog_text = std::str::from_utf8(&catalog_bytes)?;
    let manifest: Manifest = toml::from_str(catalog_text)?;

    fs::write(out.join("catalog.toml"), &catalog_bytes)?;
    fs::write(out.join("catalog.toml.sig"), &sig_bytes)?;

    let out_icons = out.join("app-icons");
    fs::create_dir_all(&out_icons)?;

    // Installer artwork uses the same verified catalog order, with no hard-coded app list.
    let installer_apps = manifest.apps.iter().filter(|app| app.kind == "official").map(|app| app.id.as_str()).collect::<Vec<_>>().join("\n");
    fs::write(out.join("installer-apps.txt"), installer_apps)?;
    let mut apps = format!("pub const SUITE: [CraftApp; {}] = [\n", manifest.apps.len());
    let count = manifest.apps.iter().filter(|a| a.details.is_some()).count();
    let mut details = format!("pub const DETAILS: [AppDetails; {count}] = [\n");
    let mut icons = String::from("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");

    for app in &manifest.apps {
        let kind = match app.kind.as_str() {
            "official" => "Official",
            "community" => "Community",
            _ => return Err(format!("unknown app kind for {}", app.id).into()),
        };
        let icon_bytes = load_verified_icon(&dir, app)?;
        let icon_file = format!("{}.png", app.id);
        fs::write(out_icons.join(&icon_file), &icon_bytes)?;
        writeln!(icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/{icon_file}\")),", app.id)?;

        writeln!(
            apps,
            "CraftApp {{ id: {:?}, name: {:?}, tagline: {:?}, color: {:?}, ink_light: {:?}, ink_dark: {:?}, repo: {:?}, former_repo: {}, former_ids: {}, former_names: {}, kind: AppKind::{kind}, publisher: {:?}, msi_publisher: {}, bundle: {}, former_bundles: {}, site: {}, mac_team: {}, mac_bundle_name: {}, groups: {}, section: {:?}, web_app: {}, download_page: {}, program: {}, release_index: {}, portable_only: {}, desktop_categories: {:?}, startup_wm_class: {}, remote_icon: {} }},",
            app.id,
            app.name,
            app.tagline,
            app.color,
            app.ink_light,
            app.ink_dark,
            app.repo,
            optional(&app.former_repo),
            slice(&app.former_ids),
            slice(&app.former_names),
            app.publisher,
            optional(&app.msi_publisher),
            optional(&app.bundle),
            slice(&app.former_bundles),
            optional(&app.site),
            optional(&app.mac_team),
            optional(&app.mac_bundle_name),
            slice(&app.groups),
            app.section.as_deref().unwrap_or("science"),
            optional(&app.web_app),
            optional(&app.download_page),
            optional(&app.program),
            optional(&app.release_index),
            app.portable_only,
            app.desktop_categories.iter().map(|c| format!("{c};")).collect::<String>(),
            optional(&app.startup_wm_class),
            match (&app.remote_icon_url, &app.remote_icon_sha256) {
                (Some(url), Some(sha)) => format!("Some(({url:?}, {sha:?}))"),
                _ => "None".to_string(),
            }
        )?;
        if let Some(d) = &app.details {
            write!(
                details,
                "AppDetails {{ id: {:?}, headline: {:?}, about: {:?}, platforms: {:?}, features: &[",
                app.id, d.headline, d.about, d.platforms
            )?;
            for f in &d.features {
                write!(details, "Feature {{ title: {:?}, text: {:?} }},", f.title, f.text)?;
            }
            write!(details, "], shots: &[")?;
            for s in &d.shots {
                write!(details, "Shot {{ key: {:?}, caption: {:?} }},", s.key, s.caption)?;
            }
            writeln!(details, "] }},")?;
        }
    }
    apps.push_str("];\n");
    details.push_str("];\n");
    icons.push_str("        _ => return None,\n    })\n}\n");

    fs::write(out.join("catalog.rs"), apps)?;
    fs::write(out.join("details.rs"), details)?;
    fs::write(out.join("app_icons.rs"), icons)?;
    Ok(())
}
