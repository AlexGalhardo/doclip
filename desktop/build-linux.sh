#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STAMP="${MEMEVAULT_BUILD_STAMP:-$(date +%d-%m-%Y_%H-%M)}"
export MEMEVAULT_BUILD_STAMP="$STAMP"

ARCH="$(uname -m)"
OUT_DIR="${SCRIPT_DIR}/dist-linux"
PKG_NAME="memevault-desktop-linux-${ARCH}_${STAMP}"
STAGE="${OUT_DIR}/${PKG_NAME}"

echo "=== Compilando MemeVault Desktop Linux (${ARCH}) [${STAMP}] ==="
cd "$SCRIPT_DIR"
cargo build --release

rm -rf "$STAGE"
mkdir -p "$STAGE/icons"
cp "target/release/memevault-desktop" "$STAGE/memevault-desktop"
chmod +x "$STAGE/memevault-desktop"
cp "assets/logo.svg" "$STAGE/icons/memevault.svg"
cp "assets/logo.png" "$STAGE/icons/memevault.png"

cat > "$STAGE/memevault.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=MemeVault
Comment=Hub pessoal de vídeos curtos e memes (Laravel Rust + GPUI Kit + SQLite)
Exec=memevault-desktop
Icon=memevault
Terminal=false
Categories=AudioVideo;Video;Utility;
EOF

mkdir -p "$OUT_DIR"
tar -C "$OUT_DIR" -czf "${SCRIPT_DIR}/${PKG_NAME}.tar.gz" "${PKG_NAME}"
echo "Pacote Linux gerado: ${SCRIPT_DIR}/${PKG_NAME}.tar.gz"
