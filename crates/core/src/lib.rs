//! ScienceCraft core: everything that is pure data and logic.
//!
//! No I/O lives here, so the desktop shell, the web build and the tests share it unchanged:
//! the Craft App Suite catalog, version handling, GitHub release parsing, choosing the right
//! download for a platform, and turning "what's installed" plus "what's released" into a status.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod ai_connections;
pub mod args;
pub mod catalog;
pub mod details;
pub mod distro;
pub mod download_counts;
pub mod extensions;
pub mod feed;
pub mod hosted_catalog;
pub mod mcp_config;
pub mod nightly;
pub mod notices;
pub mod picture;
pub mod platform;
pub mod protocol;
pub mod release;
pub mod release_index;
pub mod rollback;
pub mod status;
pub mod time;
pub mod user_apps;
pub mod version;

pub use catalog::{CraftApp, SUITE};
pub use platform::{Arch, Os, PackageKind, Platform};
pub use release::{Asset, Release};
pub use status::{AppStatus, InstallSource, Installed, Latest};

/// The SHA-256 of `bytes` as 64 lowercase hex digits, the form release checksums use.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    sha2::Sha256::digest(bytes).iter().fold(String::with_capacity(64), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

#[cfg(test)]
mod tests {
    /// The published SHA-256 test vector for "abc", and a digest whose first byte needs its leading zero.
    #[test]
    fn sha256_hex_is_lowercase_and_zero_padded() {
        assert_eq!(super::sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(super::sha256_hex(b"39"), "0b918943df0962bc7a1824c0555a389347b4febdc7cf9d1254406d80ce44e3f9");
    }
}
