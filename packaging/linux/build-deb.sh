#!/usr/bin/env bash
set -euo pipefail

# Build a Debian/Ubuntu/Mint/Pop!_OS (.deb) installer package for DoClip.
# Usage:
#   packaging/linux/build-deb.sh <version> <desktop_bin> <web_bin> <out_dir>

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

VERSION="${1:-0.7.0}"
DESKTOP_BIN="${2:-${REPO_ROOT}/desktop/target/release/doclip-desktop}"
WEB_BIN="${3:-${REPO_ROOT}/web/target/release/doclip-web}"
OUT_DIR="${4:-${REPO_ROOT}/dist}"
ARCH="${DEB_ARCH:-amd64}"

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

PKG_ROOT="${WORK_DIR}/doclip_${VERSION}_${ARCH}"
mkdir -p \
    "${PKG_ROOT}/DEBIAN" \
    "${PKG_ROOT}/usr/bin" \
    "${PKG_ROOT}/usr/share/applications" \
    "${PKG_ROOT}/usr/share/icons/hicolor/512x512/apps" \
    "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps" \
    "${PKG_ROOT}/usr/share/doc/doclip"

install -m 0755 "$DESKTOP_BIN" "${PKG_ROOT}/usr/bin/doclip-desktop"
install -m 0755 "$WEB_BIN" "${PKG_ROOT}/usr/bin/doclip-web"
install -m 0644 "${REPO_ROOT}/desktop/assets/logo.png" "${PKG_ROOT}/usr/share/icons/hicolor/512x512/apps/doclip.png"
install -m 0644 "${REPO_ROOT}/desktop/assets/logo.svg" "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps/doclip.svg"
install -m 0644 "${REPO_ROOT}/LICENSE.md" "${PKG_ROOT}/usr/share/doc/doclip/copyright"
install -m 0644 "${REPO_ROOT}/packaging/THIRD_PARTY_LICENSES.txt" "${PKG_ROOT}/usr/share/doc/doclip/THIRD_PARTY_LICENSES.txt"

if [ "${BUNDLE_ENGINES:-1}" != "0" ] && [ -f "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" ]; then
    bash "${REPO_ROOT}/scripts/fetch-bundled-media-tools.sh" linux amd64 "${PKG_ROOT}/usr/lib/doclip/engines"
fi

cat > "${PKG_ROOT}/usr/share/applications/doclip.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=DoClip
GenericName=Short-Video & Meme Vault
Comment=Download, organize, trim, visually crop, and extract audio from short videos locally
Exec=/usr/bin/doclip-desktop
Icon=doclip
Terminal=false
Categories=AudioVideo;Video;Utility;
Keywords=video;clips;memes;ffmpeg;yt-dlp;vault;
StartupWMClass=doclip-desktop
EOF
chmod 0644 "${PKG_ROOT}/usr/share/applications/doclip.desktop"

INSTALLED_KB="$(du -sk "${PKG_ROOT}/usr" | awk '{print $1}')"

cat > "${PKG_ROOT}/DEBIAN/control" <<EOF
Package: doclip
Version: ${VERSION}
Section: video
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${INSTALLED_KB}
Maintainer: Alex Galhardo <https://github.com/AlexGalhardo/doclip>
Homepage: https://github.com/AlexGalhardo/doclip
Depends: libc6, libgtk-3-0 | libgtk-3-0t64, libasound2 | libasound2t64, libvulkan1, libxcb1, libxkbcommon0
Recommends: ffmpeg, yt-dlp
Description: Local-first short-video and meme vault (Desktop + Web)
 DoClip downloads, organizes, trims, visually crops, splits into 60-second
 Reels, and extracts MP3 audio from short videos offline using SQLite,
 FFmpeg, and yt-dlp. Includes both doclip-desktop and doclip-web binaries.
EOF

cat > "${PKG_ROOT}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 0755 "${PKG_ROOT}/DEBIAN/postinst"

cat > "${PKG_ROOT}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 0755 "${PKG_ROOT}/DEBIAN/postrm"

OUT_DEB="${OUT_DIR}/doclip_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$PKG_ROOT" "$OUT_DEB"

echo "=== Debian package metadata ==="
dpkg-deb --info "$OUT_DEB"
echo "=== Debian package contents ==="
dpkg-deb --contents "$OUT_DEB"
echo "Created Debian installer: $OUT_DEB"
