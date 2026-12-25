#!/usr/bin/env bash
# Wraps a built PRISM binary into a minimal macOS .app bundle so it can be
# launched from Finder, gets a bundle identifier, and can be driven by UI
# automation. Usage: scripts/bundle-macos.sh <binary-path> <App Name> <bundle-id>
set -euo pipefail
BIN="$1"; NAME="$2"; ID="$3"
OUT="$(dirname "$BIN")/$NAME.app"
rm -rf "$OUT"
mkdir -p "$OUT/Contents/MacOS" "$OUT/Contents/Resources"
cp "$BIN" "$OUT/Contents/MacOS/$(basename "$BIN")"
# The app icon comes from brand/ (the brand's one owner).
cp "$(dirname "$0")/../brand/app-icon/AppIcon.icns" "$OUT/Contents/Resources/AppIcon.icns"
cat > "$OUT/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundleDisplayName</key><string>$NAME</string>
  <key>CFBundleIdentifier</key><string>$ID</string>
  <key>CFBundleExecutable</key><string>$(basename "$BIN")</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${PRISM_VERSION:-0.5.0}</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$OUT" >/dev/null 2>&1 || true
echo "$OUT"
