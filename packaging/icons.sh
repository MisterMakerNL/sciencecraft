#!/usr/bin/env bash
# Regenerate every logo, app icon and tray icon from ScienceCraft's placeholder brand.
#
# docs/brand/make_placeholder_brand.py draws the SVGs and PNGs (Python 3.11+, standard library);
# the .ico and .icns are packed by `cargo xtask ico` / `cargo xtask icns`, so this runs on any OS.
# The outputs are committed, so run it only after changing the brand.
#
#   packaging/icons.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="$ROOT/assets/app-icon"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

python3 -I "$ROOT/docs/brand/make_placeholder_brand.py" "$TMP"

ICO_PNGS=()
for s in 16 20 24 32 40 48 64 128 256; do ICO_PNGS+=("$TMP/ico-$s.png"); done
(cd "$ROOT" && cargo run -q -p xtask -- ico "$DIR/sciencecraft-launcher.ico" "${ICO_PNGS[@]}")

ICNS_PNGS=()
for s in 16 32 64 128 256 512 1024; do ICNS_PNGS+=("$TMP/icns-$s.png"); done
(cd "$ROOT" && cargo run -q -p xtask -- icns "$DIR/sciencecraft-launcher.icns" "${ICNS_PNGS[@]}")

echo "icons written to $DIR"
