#!/usr/bin/env bash
set -euo pipefail

# Build a universal Linux AppImage (x86_64) for DoClip.
# Runs with APPIMAGE_EXTRACT_AND_RUN=1 so it works on Ubuntu 24.04 / CI without FUSE2.
# Usage:
#   packaging/linux/build-appimage.sh <version> <desktop_bin> <web_bin> <out_dir> [arch]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

VERSION="${1:-0.7.0}"
DESKTOP_BIN="${2:-${REPO_ROOT}/desktop/target/release/doclip-desktop}"
WEB_BIN="${3:-${REPO_ROOT}/web/target/release/doclip-web}"
OUT_DIR="${4:-${REPO_ROOT}/dist}"
ARCH="${5:-x86_64}"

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

APPDIR="${WORK_DIR}/DoClip.AppDir"
mkdir -p \
    "${APPDIR}/usr/bin" \
    "${APPDIR}/usr/share/applications" \
    "${APPDIR}/usr/share/icons/hicolor/512x512/apps" \
    "${APPDIR}/usr/share/icons/hicolor/scalable/apps" \
    "${APPDIR}/usr/share/doc/doclip"

install -m 0755 "$DESKTOP_BIN" "${APPDIR}/usr/bin/doclip-desktop"
install -m 0755 "$WEB_BIN" "${APPDIR}/usr/bin/doclip-web"
install -m 0644 "${REPO_ROOT}/desktop/assets/logo.png" "${APPDIR}/doclip.png"
install -m 0644 "${REPO_ROOT}/desktop/assets/logo.png" "${APPDIR}/usr/share/icons/hicolor/512x512/apps/doclip.png"
install -m 0644 "${REPO_ROOT}/desktop/assets/logo.svg" "${APPDIR}/usr/share/icons/hicolor/scalable/apps/doclip.svg"
install -m 0644 "${REPO_ROOT}/LICENSE.md" "${APPDIR}/usr/share/doc/doclip/copyright"
install -m 0644 "${REPO_ROOT}/packaging/THIRD_PARTY_LICENSES.txt" "${APPDIR}/usr/share/doc/doclip/THIRD_PARTY_LICENSES.txt"
ln -sf "doclip.png" "${APPDIR}/.DirIcon"

if [ "${BUNDLE_ENGINES:-1}" != "0" ] && [ -f "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" ]; then
    bash "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" linux amd64 "${APPDIR}/usr/engines"
fi

cat > "${APPDIR}/doclip.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=DoClip
GenericName=Short-Video & Meme Vault
Comment=Download, organize, trim, visually crop, and extract audio from short videos locally
Exec=doclip-desktop
Icon=doclip
Terminal=false
Categories=AudioVideo;Video;Utility;
Keywords=video;clips;memes;ffmpeg;yt-dlp;vault;
StartupWMClass=doclip-desktop
EOF
cp "${APPDIR}/doclip.desktop" "${APPDIR}/usr/share/applications/doclip.desktop"

cat > "${APPDIR}/AppRun" <<'EOF'
#!/bin/sh
set -e
HERE="$(dirname "$(readlink -f "$0")")"
if [ -d "${HERE}/usr/engines/bin" ]; then
    export PATH="${HERE}/usr/engines/bin:${HERE}/usr/bin:${PATH}"
else
    export PATH="${HERE}/usr/bin:${PATH}"
fi
if [ "${1:-}" = "--web" ]; then
    shift
    exec "${HERE}/usr/bin/doclip-web" "$@"
fi
exec "${HERE}/usr/bin/doclip-desktop" "$@"
EOF
chmod 0755 "${APPDIR}/AppRun"

APPIMAGETOOL="${APPIMAGETOOL_BIN:-}"
if [ -z "$APPIMAGETOOL" ]; then
    if command -v appimagetool >/dev/null 2>&1; then
        APPIMAGETOOL="$(command -v appimagetool)"
    else
        APPIMAGETOOL="${WORK_DIR}/appimagetool-${ARCH}.AppImage"
        echo "Downloading appimagetool (${ARCH})..."
        curl -fsSL \
            "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${ARCH}.AppImage" \
            -o "$APPIMAGETOOL"
        chmod +x "$APPIMAGETOOL"
    fi
fi

OUT_APPIMAGE="${OUT_DIR}/DoClip-${VERSION}-${ARCH}.AppImage"
rm -f "$OUT_APPIMAGE"

ARCH="$ARCH" APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APPDIR" "$OUT_APPIMAGE"
chmod +x "$OUT_APPIMAGE"

ls -lh "$OUT_APPIMAGE"
echo "Created Linux AppImage: $OUT_APPIMAGE"
