#!/usr/bin/env bash
# Captures real, composited screenshots of the PRISM Gallery (macOS only).
# Each shot launches the bundled app over its colorful --backdrop window and
# grabs the screen region, so native Liquid Glass shows what it refracts.
# Usage: scripts/capture-gallery.sh <out-dir> "page:language:mode" ...
set -euo pipefail
OUT="$1"; shift
APP="target/debug/PRISM Gallery.app"
mkdir -p "$OUT"
for spec in "$@"; do
  IFS=: read -r page lang mode <<<"$spec"
  pkill -f "Contents/MacOS/prism-gallery" 2>/dev/null || true
  sleep 0.5
  open -n "$APP" --args --backdrop --page "$page" --language "$lang" --mode "$mode"
  sleep 4.5
  # Window is centered by the app; find its bounds through the helper if present.
  BOUNDS="${PRISM_CAPTURE_BOUNDS:-1260,125,1320,860}"
  screencapture -x -R"$BOUNDS" "$OUT/gallery-$page-$lang-$mode.png"
  echo "$OUT/gallery-$page-$lang-$mode.png"
done
pkill -f "Contents/MacOS/prism-gallery" 2>/dev/null || true
