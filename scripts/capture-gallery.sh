#!/usr/bin/env bash
# Captures the real PRISM Gallery, composited by the system (macOS only), so
# native Liquid Glass shows what it refracts. Run it on every version and
# compare the pictures with the system's own apps: the test suites render
# offscreen and cannot show glass.
#
#   scripts/capture-gallery.sh <out-dir> [page:language:mode[:scroll]] ...
#
# With no captures named it takes the review set: the pages that show the
# most chrome and content, in Liquid Glass, light and dark.
#
# Each capture launches its own Gallery over the colourful --backdrop window
# and photographs that window alone, by id: nothing else on the screen is in
# the picture, and no other running Gallery is touched. Needs the Screen
# Recording permission for the terminal that runs it.
#
#   PRISM_CAPTURE_BACKEND=fast|pre   backend to build (default fast: glass
#                                    samples the app's own content)
#   PRISM_GALLERY_BIN=<path>         use this binary instead of building
#   PRISM_CAPTURE_SIZE=1320x860      window size in points
#   PRISM_CAPTURE_WAIT=4             seconds to let a page settle
set -euo pipefail
if [[ "$(uname)" != "Darwin" ]]; then
  echo "capture-gallery: macOS only" >&2
  exit 1
fi
if [[ $# -lt 1 ]]; then
  sed -n '2,22p' "$0" >&2
  exit 2
fi
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$1"; shift
BACKEND="${PRISM_CAPTURE_BACKEND:-fast}"
WAIT="${PRISM_CAPTURE_WAIT:-4}"
SIZE="${PRISM_CAPTURE_SIZE:-1320x860}"
if [[ $# -eq 0 ]]; then
  set --
  for mode in light dark; do
    for page in overview atlas dashboard settings workspace; do
      set -- "$@" "$page:liquid-glass:$mode"
    done
    set -- "$@" "selection:liquid-glass:$mode:420"
  done
fi

BIN="${PRISM_GALLERY_BIN:-}"
if [[ -z "$BIN" ]]; then
  # A target directory per backend, so switching does not rebuild the world.
  TARGET="$ROOT/target/capture-$BACKEND"
  if [[ "$BACKEND" == "fast" ]]; then
    FEATURES=(--no-default-features --features gpui-fast)
  else
    FEATURES=()
  fi
  (cd "$ROOT" && CARGO_TARGET_DIR="$TARGET" cargo build --release -p prism-gallery "${FEATURES[@]}")
  BIN="$TARGET/release/prism-gallery"
fi

HELPER="$(mktemp -d)/window-id"
swiftc -O -o "$HELPER" "$ROOT/scripts/support/window-id.swift"
mkdir -p "$OUT"
PID=""
trap '[[ -n "$PID" ]] && kill "$PID" 2>/dev/null; rm -rf "$(dirname "$HELPER")"' EXIT

for spec in "$@"; do
  IFS=: read -r page lang mode scroll <<<"$spec"
  ARGS=(--backdrop --page "$page" --language "$lang" --mode "$mode" --size "$SIZE")
  NAME="gallery-$page-$lang-$mode"
  if [[ -n "${scroll:-}" ]]; then
    ARGS+=(--scroll "$scroll")
    NAME="$NAME-scrolled"
  fi
  "$BIN" "${ARGS[@]}" >/dev/null 2>&1 &
  PID=$!
  sleep "$WAIT"
  if ! ID="$("$HELPER" "$PID")"; then
    echo "capture-gallery: no window for $spec (is the display awake?)" >&2
    exit 1
  fi
  # The window alone, without its shadow, whatever is in front of it.
  screencapture -x -o -l "$ID" "$OUT/$NAME.png"
  kill "$PID" 2>/dev/null || true
  wait "$PID" 2>/dev/null || true
  PID=""
  echo "$OUT/$NAME.png"
done
