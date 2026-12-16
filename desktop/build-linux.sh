#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STAMP="${DOCLIP_BUILD_STAMP:-$(date +%d-%m-%Y_%H-%M)}"
export DOCLIP_BUILD_STAMP="$STAMP"

ARCH="$(uname -m)"
OUT_DIR="${SCRIPT_DIR}/dist-linux"
PKG_NAME="doclip-desktop-linux-${ARCH}_${STAMP}"
STAGE="${OUT_DIR}/${PKG_NAME}"

echo "=== Compilando DoClip Desktop Linux (${ARCH}) [${STAMP}] ==="
cd "$SCRIPT_DIR"
cargo build --release

rm -rf "$STAGE"
mkdir -p "$STAGE/icons"
cp "target/release/doclip-desktop" "$STAGE/doclip-desktop"
chmod +x "$STAGE/doclip-desktop"
cp "assets/logo.svg" "$STAGE/icons/doclip.svg"
cp "assets/logo.png" "$STAGE/icons/doclip.png"

cat > "$STAGE/doclip.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=DoClip
Comment=Hub pessoal de vídeos curtos e memes (Laravel Rust + GPUI Kit + SQLite)
Exec=doclip-desktop
Icon=doclip
Terminal=false
Categories=AudioVideo;Video;Utility;
EOF

mkdir -p "$OUT_DIR"
tar -C "$OUT_DIR" -czf "${SCRIPT_DIR}/${PKG_NAME}.tar.gz" "${PKG_NAME}"
echo "Pacote Linux gerado: ${SCRIPT_DIR}/${PKG_NAME}.tar.gz"
