#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STAMP="${DOCLIP_BUILD_STAMP:-$(date +%d-%m-%Y_%H-%M)}"
export DOCLIP_BUILD_STAMP="$STAMP"

TARGET="${1:-}"
if [ -n "$TARGET" ]; then
    ARCH_LABEL="$TARGET"
    BUILD_ARGS=(--release --target "$TARGET")
    BIN_PATH="target/${TARGET}/release/doclip-desktop"
else
    ARCH_LABEL="$(uname -m)-apple-darwin"
    BUILD_ARGS=(--release)
    BIN_PATH="target/release/doclip-desktop"
fi

PKG_NAME="doclip-desktop-macos-${ARCH_LABEL}_${STAMP}"
OUT_DIR="${SCRIPT_DIR}/dist-macos"
APP_BUNDLE="${OUT_DIR}/DoClip.app"

echo "=== Compilando DoClip Desktop macOS (${ARCH_LABEL}) [${STAMP}] ==="
cd "$SCRIPT_DIR"
cargo build "${BUILD_ARGS[@]}"

rm -rf "$APP_BUNDLE"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"
cp "$BIN_PATH" "${APP_BUNDLE}/Contents/MacOS/doclip-desktop"
chmod +x "${APP_BUNDLE}/Contents/MacOS/doclip-desktop"
cp "assets/logo.svg" "${APP_BUNDLE}/Contents/Resources/logo.svg"
cp "assets/logo.png" "${APP_BUNDLE}/Contents/Resources/logo.png"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cp "${REPO_ROOT}/packaging/THIRD_PARTY_LICENSES.txt" "${APP_BUNDLE}/Contents/Resources/THIRD_PARTY_LICENSES.txt"

if [ "${BUNDLE_ENGINES:-1}" != "0" ] && [ -f "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" ]; then
    bash "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" darwin arm64 "${APP_BUNDLE}/Contents/Resources/engines"
fi

# Generate native macOS .icns if sips/iconutil are available
if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    ICONSET="${OUT_DIR}/DoClip.iconset"
    rm -rf "$ICONSET"
    mkdir -p "$ICONSET"
    for sz in 16 32 128 256; do
        sips -z "$sz" "$sz" "assets/logo.png" --out "${ICONSET}/icon_${sz}x${sz}.png" >/dev/null 2>&1 || true
    done
    iconutil -c icns "$ICONSET" -o "${APP_BUNDLE}/Contents/Resources/AppIcon.icns" || true
    rm -rf "$ICONSET"
fi

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${SCRIPT_DIR}/Cargo.toml" | head -n 1)"
VERSION="${VERSION:-0.20.5}"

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
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

tar -C "$OUT_DIR" -czf "${SCRIPT_DIR}/${PKG_NAME}.tar.gz" "DoClip.app"
echo "Pacote macOS gerado: ${SCRIPT_DIR}/${PKG_NAME}.tar.gz"
