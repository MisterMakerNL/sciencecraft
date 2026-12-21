# The tests' catalog

The launcher's tests use well-known example apps (PhotonCraft, WordCraft, PetriCraft, MagnetCraft…)
to check releases, nightly builds, renames and install identities. ScienceCraft doesn't list
those apps, so the tests get their own catalog here:

- `extra-apps.toml`: the example apps' install identities (ids, repositories, bundle ids,
  publishers, signing teams), facts taken from the ArtCraft catalog, with sample taglines and
  pages of our own.
- `launcher-catalog.toml`, `.sig`, `icons/`: ScienceCraft's real `../apps.toml` plus
  `extra-apps.toml`, written and signed by `python -I catalog/tools/build_catalog.py --sample`.
  Run that again after changing `../apps.toml` or `extra-apps.toml`.
- `test-signing-key.pem`: the **test-only** key it is signed with. It is public on purpose and
  protects nothing.

Only the core crate's `sample-apps` feature reads this folder and trusts
`crates/core/assets/sample-catalog-public-key.pem`. The feature is turned on only through
`[dev-dependencies]`, so `cargo test` uses it while `cargo build` and every release build read
`../launcher-catalog.toml` and trust only ScienceCraft's real key.
