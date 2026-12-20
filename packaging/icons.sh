#!/usr/bin/env bash
# Regenerate every logo, app icon and tray icon from docs/brand/sciencecraft-logo-source.png.
# `cargo xtask logo` does the work (resizing, the macOS menu-bar template, .ico and .icns), so this
# runs on any OS. The outputs are committed, so run it only after changing the logo.
#
#   packaging/icons.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" && cargo run -q -p xtask -- logo
