# DoClip — Project Status

Last updated: **2027-01-01 14:43 BRT (`America/Sao_Paulo`)**
Current release: **`v0.20.2`** (branch `release/v0.20.2` -> `main`)

---

## Shipped in `v0.20.2`

- **Top-Right Window Fullscreen Toggle (`desktop/`):** added a bordered top-right fullscreen toggle button across the auth screen, Library header, and every workspace page header, synchronized with native macOS/OS window fullscreen state (`Maximize` / `Minimize2`).
- **Native macOS CoreAudio Playback & Video Stream Stability (`desktop/`):** implemented native macOS AudioToolbox (`AudioQueue`) audio playback with silent-clock fallback, fixed FFmpeg stdin blocking in `LiveVideoStream`, resumed the currently selected clip from the Library header Play button, surfaced unplayable/warning audio toasts, and added live FFmpeg-backed audio & video playback tests.
- **macOS Bundle Packaging (`desktop/build-macos.sh`):** dynamically reads `CFBundleVersion` and `CFBundleShortVersionString` from `desktop/Cargo.toml`.

---

## Verification Summary (`v0.20.2`)

- `desktop/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (223 unit tests + E2E + MCP + moved_library + playlist_jobs + store_test, including live macOS CoreAudio & video streaming tests) PASS.
- `web/`: `bun install --frozen-lockfile`, `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` PASS.
- Hygiene: `python3 scripts/changelog.py check 0.20.2` PASS.
