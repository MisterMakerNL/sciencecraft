//! A downloaded Windows Installer package, held from its last check until `msiexec` is done with it.
//!
//! A download is checked against its release checksum as it arrives, but it then waits in the
//! person's own downloads folder, which their programs can change. `msiexec` asks for permission
//! itself for an all-users install, so a package swapped after that check would run with
//! administrator rights. So the launcher opens the package so nobody can change, move or delete it
//! (Windows Installer only needs to read it: checked with a real install on Windows 11), hashes it
//! again, checks an all-users package's publisher, and keeps it open until `msiexec` exits.

#![cfg_attr(not(windows), allow(dead_code))]

use std::path::Path;

use sciencecraft_launcher_core::catalog::{AppKind, CraftApp};

use super::elevated::{hash_through, open_unchangeable};

/// A package nobody can change, move or delete while this is alive.
#[derive(Debug)]
pub(super) struct Held(#[allow(dead_code)] std::fs::File);

/// Holds `file` and checks it still has its release checksum.
pub(super) fn hold(file: &Path, sha256: &str) -> Result<Held, String> {
    let shown = file.display();
    let mut held = open_unchangeable(file).map_err(|e| format!("couldn't read {shown} ({e})"))?;
    let digest = hash_through(&mut held, None).map_err(|e| format!("couldn't read {shown} ({e})"))?;
    if !digest.eq_ignore_ascii_case(sha256.trim()) {
        return Err(format!("{shown} changed after it was downloaded, so it wasn't installed. Try again."));
    }
    Ok(Held(held))
}

/// Whether an install of `app` from `file` must carry this program's publisher: an all-users install
/// of an official app. A community app is signed by its own developer, so its checksum is the check.
fn needs_publisher(app: &CraftApp, all_users: bool) -> bool {
    all_users && app.kind == AppKind::Official
}

/// Who signs ArtCraft's Windows packages, as the certificate's name and organisation. The same
/// identity as `nightly_trust::WINDOWS_PUBLISHER`; read from the 0.20 to 0.22 releases of CADCraft,
/// GridCraft, WordCraft and DeckCraft too.
const ARTCRAFT: &str = "Learning Machines Inc";
/// Who issues their certificates (Trusted Signing). The issuing CA rotates, its organisation doesn't.
const ISSUER: &str = "Microsoft Corporation";

/// Whether a verified signature is ArtCraft's: its certificate's name and organisation, and the
/// organisation that issued it.
fn is_artcrafts(name: Option<&str>, organization: Option<&str>, issuer: Option<&str>) -> bool {
    name == Some(ARTCRAFT) && organization == Some(ARTCRAFT) && issuer == Some(ISSUER)
}

/// Checks `file`'s publisher when [`needs_publisher`] says so: it must be signed by ArtCraft, who
/// makes the official apps. Never compared with ScienceCraft's own signature: ScienceCraft has
/// another publisher, so its own (or none, as now) says nothing about an ArtCraft package.
#[cfg(windows)]
pub(super) fn check_publisher(app: &CraftApp, file: &Path, all_users: bool) -> Result<(), String> {
    if !needs_publisher(app, all_users) {
        return Ok(());
    }
    let shown = file.display();
    // Windows checks the signature and its chain to a trusted root first.
    let signature = verifysign::verify_file(file).map_err(|e| format!("{shown} isn't signed ({e}), so it wasn't installed"))?;
    let (subject, issuer) = (signature.subject_name(), signature.issuer_name());
    if !is_artcrafts(subject.common_name.as_deref(), subject.organization.as_deref(), issuer.organization.as_deref()) {
        return Err(format!("{shown} isn't signed by ArtCraft, who makes {}, so it wasn't installed", app.name));
    }
    // Here, unelevated, and not in the helper: the check may fetch revocation lists.
    super::revocation::check(file)
}

#[cfg(test)]
#[path = "held_tests.rs"]
mod tests;
