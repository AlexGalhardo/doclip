#!/usr/bin/env bash
set -euo pipefail

# Build a native macOS DoClip.app bundle and drag-to-Applications .dmg disk image.
# Usage:
#   packaging/macos/build-dmg.sh <version> <desktop_bin> <web_bin> <out_dir> [arch_label]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

VERSION="${1:-0.7.0}"
DESKTOP_BIN="${2:-${REPO_ROOT}/desktop/target/release/doclip-desktop}"
WEB_BIN="${3:-${REPO_ROOT}/web/target/release/doclip-web}"
OUT_DIR="${4:-${REPO_ROOT}/dist}"
ARCH_LABEL="${5:-arm64}"

if [ ! -f "$DESKTOP_BIN" ]; then
    echo "ERROR: desktop binary not found at $DESKTOP_BIN" >&2
    exit 1
fi
if [ ! -f "$WEB_BIN" ]; then
    echo "ERROR: web binary not found at $WEB_BIN" >&2
    exit 1
fi

mkdir -p "$OUT_DIR"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

STAGE_DIR="${WORK_DIR}/dmg-stage"
APP_BUNDLE="${STAGE_DIR}/DoClip.app"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"

install -m 0755 "$DESKTOP_BIN" "${APP_BUNDLE}/Contents/MacOS/doclip-desktop"
install -m 0755 "$WEB_BIN" "${APP_BUNDLE}/Contents/MacOS/doclip-web"
cp "${REPO_ROOT}/desktop/assets/logo.png" "${APP_BUNDLE}/Contents/Resources/logo.png"
cp "${REPO_ROOT}/desktop/assets/logo.svg" "${APP_BUNDLE}/Contents/Resources/logo.svg"
cp "${REPO_ROOT}/packaging/THIRD_PARTY_LICENSES.txt" "${APP_BUNDLE}/Contents/Resources/THIRD_PARTY_LICENSES.txt"

if [ "${BUNDLE_ENGINES:-1}" != "0" ] && [ -f "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" ]; then
    bash "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" darwin "$ARCH_LABEL" "${APP_BUNDLE}/Contents/Resources/engines"
    if [ -d "${APP_BUNDLE}/Contents/Resources/engines" ]; then
        while IFS= read -r -d '' nested; do
            codesign --force --sign - "$nested"
        done < <(find "${APP_BUNDLE}/Contents/Resources/engines" -type f \( -name "*.dylib" -o -perm -111 \) -print0)
    fi
fi

# Generate native macOS AppIcon.icns from 512x512 logo.png
if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    ICONSET="${WORK_DIR}/AppIcon.iconset"
    mkdir -p "$ICONSET"
    sips -z 16 16     "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_16x16.png"      >/dev/null
    sips -z 32 32     "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_16x16@2x.png"   >/dev/null
    sips -z 32 32     "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_32x32.png"      >/dev/null
    sips -z 64 64     "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_32x32@2x.png"   >/dev/null
    sips -z 128 128   "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_128x128.png"    >/dev/null
    sips -z 256 256   "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_128x128@2x.png" >/dev/null
    sips -z 256 256   "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_256x256.png"    >/dev/null
    sips -z 512 512   "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_256x256@2x.png" >/dev/null
    sips -z 512 512   "${REPO_ROOT}/desktop/assets/logo.png" --out "${ICONSET}/icon_512x512.png"    >/dev/null
    iconutil -c icns "$ICONSET" -o "${APP_BUNDLE}/Contents/Resources/AppIcon.icns"
fi

cat > "${APP_BUNDLE}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>DoClip</string>
    <key>CFBundleDisplayName</key>
    <string>DoClip</string>
    <key>CFBundleIdentifier</key>
    <string>com.alexgalhardo.doclip</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleExecutable</key>
    <string>doclip-desktop</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

# Ad-hoc codesign so Apple Silicon Gatekeeper can execute the local bundle cleanly
if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "$APP_BUNDLE" || true
fi

ln -s /Applications "${STAGE_DIR}/Applications"

OUT_DMG="${OUT_DIR}/DoClip-${VERSION}-macos-${ARCH_LABEL}.dmg"
rm -f "$OUT_DMG"
hdiutil create \
    -volname "DoClip ${VERSION}" \
    -srcfolder "$STAGE_DIR" \
    -ov \
    -format UDZO \
    "$OUT_DMG"

hdiutil verify "$OUT_DMG"
echo "Created macOS installer: $OUT_DMG"
