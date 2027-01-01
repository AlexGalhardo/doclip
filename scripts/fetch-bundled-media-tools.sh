#!/usr/bin/env bash
# Fetches, verifies (by SHA-256), and bundles the full offline media tool suite
# (ffmpeg, ffprobe, yt-dlp) inside DoClip desktop releases across macOS, Linux,
# and Windows.
#
# usage: fetch-bundled-media-tools.sh <darwin|linux|windows> <amd64|arm64> <output dir>
set -euo pipefail

if [ $# -ne 3 ]; then
	echo "usage: fetch-bundled-media-tools.sh <darwin|linux|windows> <amd64|arm64> <output dir>" >&2
	exit 2
fi

os="$1"
arch="$2"
dest="$3"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

YTDLP_BASE="https://github.com/yt-dlp/yt-dlp/releases/latest/download"
BTBN_BASE="https://github.com/BtbN/FFmpeg-Builds/releases/download/latest"

mkdir -p "$dest/bin"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

sha256_file() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" | awk '{print $1}'
	elif command -v shasum >/dev/null 2>&1; then
		shasum -a 256 "$1" | awk '{print $1}'
	else
		echo "fetch-bundled-media-tools: need sha256sum or shasum" >&2
		exit 1
	fi
}

download_ytdlp_verified() {
	local asset="$1"
	local out_bin="$2"
	echo "fetch-bundled-media-tools: downloading yt-dlp (${asset})..." >&2
	curl -fsSL --retry 3 --retry-delay 2 --proto "=https" --proto-redir "=https" \
		-o "$work/SHA2-256SUMS" "${YTDLP_BASE}/SHA2-256SUMS"
	local expected
	expected="$(awk -v f="$asset" '$2 == f || $2 == "*" f { print $1; exit }' "$work/SHA2-256SUMS")"
	[ -n "$expected" ] || { echo "fetch-bundled-media-tools: missing SHA-256 for $asset" >&2; exit 1; }

	curl -fsSL --retry 3 --retry-delay 2 --proto "=https" --proto-redir "=https" \
		-o "$out_bin" "${YTDLP_BASE}/${asset}"
	local actual
	actual="$(sha256_file "$out_bin")"
	if [ "$actual" != "$expected" ]; then
		echo "fetch-bundled-media-tools: yt-dlp SHA-256 mismatch: expected $expected, got $actual" >&2
		exit 1
	fi
	chmod 0755 "$out_bin"
}

download_btbn_verified() {
	local asset="$1"
	local out_file="$2"
	echo "fetch-bundled-media-tools: downloading FFmpeg (${asset})..." >&2
	curl -fsSL --retry 3 --retry-delay 2 --proto "=https" --proto-redir "=https" \
		-o "$out_file" "${BTBN_BASE}/${asset}"
	if curl -fsSL --retry 2 --proto "=https" --proto-redir "=https" \
		-o "$work/checksums.sha256" "${BTBN_BASE}/checksums.sha256" 2>/dev/null; then
		local expected
		expected="$(awk -v f="$asset" '$2 == f || $2 == "*" f { print $1; exit }' "$work/checksums.sha256")"
		if [ -n "$expected" ]; then
			local actual
			actual="$(sha256_file "$out_file")"
			if [ "$actual" != "$expected" ]; then
				echo "fetch-bundled-media-tools: FFmpeg SHA-256 mismatch: expected $expected, got $actual" >&2
				exit 1
			fi
		fi
	fi
}

case "${os}/${arch}" in
darwin/arm64)
	python3 "$here/bundle-macos-ffmpeg.py" "$dest"
	download_ytdlp_verified "yt-dlp_macos" "$dest/bin/yt-dlp"
	codesign --force --sign - "$dest/bin/yt-dlp"
	"$dest/bin/yt-dlp" --version >/dev/null
	;;

linux/amd64)
	ff_asset="ffmpeg-n9.1-latest-linux64-gpl-9.1.tar.xz"
	download_btbn_verified "$ff_asset" "$work/$ff_asset"
	mkdir -p "$work/ff"
	tar -xJf "$work/$ff_asset" -C "$work/ff"
	ff_bin="$(find "$work/ff" -name ffmpeg -type f | head -n 1)"
	fp_bin="$(find "$work/ff" -name ffprobe -type f | head -n 1)"
	[ -n "$ff_bin" ] && [ -n "$fp_bin" ] || { echo "fetch-bundled-media-tools: ffmpeg/ffprobe missing" >&2; exit 1; }
	install -m 0755 "$ff_bin" "$dest/bin/ffmpeg"
	install -m 0755 "$fp_bin" "$dest/bin/ffprobe"
	download_ytdlp_verified "yt-dlp_linux" "$dest/bin/yt-dlp"
	"$dest/bin/ffmpeg" -version >/dev/null
	"$dest/bin/ffprobe" -version >/dev/null
	"$dest/bin/yt-dlp" --version >/dev/null
	;;

windows/amd64)
	ff_asset="ffmpeg-n9.1-latest-win64-gpl-9.1.zip"
	download_btbn_verified "$ff_asset" "$work/$ff_asset"
	mkdir -p "$work/ff"
	if command -v unzip >/dev/null 2>&1; then
		unzip -q "$work/$ff_asset" -d "$work/ff"
	elif command -v 7z >/dev/null 2>&1; then
		7z x -y "-o$work/ff" "$work/$ff_asset" >/dev/null
	else
		win_arc="$(cygpath -w "$work/$ff_asset")"
		win_dst="$(cygpath -w "$work/ff")"
		powershell.exe -NoProfile -Command "Expand-Archive -LiteralPath '$win_arc' -DestinationPath '$win_dst' -Force"
	fi
	ff_bin="$(find "$work/ff" -iname ffmpeg.exe -type f | head -n 1)"
	fp_bin="$(find "$work/ff" -iname ffprobe.exe -type f | head -n 1)"
	[ -n "$ff_bin" ] && [ -n "$fp_bin" ] || { echo "fetch-bundled-media-tools: ffmpeg.exe/ffprobe.exe missing" >&2; exit 1; }
	cp "$ff_bin" "$dest/bin/ffmpeg.exe"
	cp "$fp_bin" "$dest/bin/ffprobe.exe"
	download_ytdlp_verified "yt-dlp.exe" "$dest/bin/yt-dlp.exe"
	;;

*)
	echo "fetch-bundled-media-tools: unsupported target ${os}/${arch}" >&2
	exit 1
	;;
esac
