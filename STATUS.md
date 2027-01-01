# DoClip — Project Status

Last updated: **2027-01-01 19:47 BRT (`America/Sao_Paulo`)**
Current release: **`v0.20.5`** (branch `release/v0.20.5` -> `main`)

---

## Shipped in `v0.20.5`

- **Full Out-of-the-Box Bundled Media Engines (`shared/media.rs`, `scripts/fetch-bundled-media-tools.sh`, `scripts/bundle-macos-ffmpeg.py`, `packaging/`, `.github/workflows/release.yml`):** desktop releases for macOS Apple Silicon (`.dmg`), Linux x64 (`.AppImage` and `.deb`), and Windows x64 (Inno Setup installer) now ship `ffmpeg`, `ffprobe`, and SHA-256 verified `yt-dlp` pre-bundled alongside `THIRD_PARTY_LICENSES.txt`, with automatic runtime discovery prioritized ahead of system `PATH`.

---

## Verification Summary (`v0.20.5`)

- macOS bundler (`scripts/fetch-bundled-media-tools.sh darwin arm64`): relocated 2 binaries (`ffmpeg`, `ffprobe`) + 19 dylibs (zero `/opt/homebrew` refs) + SHA-256 verified `yt-dlp` (74 MB total), all 3 smoke-tested cleanly.
- `desktop/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `bundled_bin_dirs` unit test, `playlist_jobs_test` (10/10) PASS.
- `web/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `bundled_bin_dirs` unit test PASS.
- Hygiene: `python3 scripts/changelog.py check 0.20.5` PASS.
