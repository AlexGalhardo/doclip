# STATUS — DoClip

**Updated at:** 17/12/2026 14:07 BRT (`America/Sao_Paulo`)
**Version:** `v0.10.0` (PR #5 -> `main`)
**Repository:** `https://github.com/AlexGalhardo/doclip` (public, `main` protected)

## Release Summary (`v0.10.0` — PR #5)

- **Interactive Trim Range Bar & Live Loop Preview (Tri-Target):** Made the `Edit Video` Trim Range bar directly draggable via Start/End handles and a movable center window across Desktop, Web, and Mobile, with a live red playhead, one-click `Preview Trim`, and real-time looping inside `[start, end]` without requiring manual `MM:SS` input.
- **Movable Visual Crop Box (Tri-Target):** Enabled dragging any existing visual crop area (freehand or preset `9:16` / `1:1` / `16:9`) to reposition it freely across the video frame while preserving exact `width x height` dimensions clamped inside video bounds.
- **Sequential Release-per-PR Workflow (`.agents/`, `AGENTS.md`):** Documented the permanent workflow rule that every new PR targeting `main` represents the next sequential release (`v0.9.0` -> `v0.10.0` -> ...).
- **Synchronized `v0.10.0` Metadata:** Bumped Desktop, Web, and Mobile crates to `0.10.0`, Android `versionCode` to `4` (`versionName="0.10.0"`), `build-all-release.bat` to `v0.10.0`, and `site/` direct installer links to `v0.10.0`.

## Quality & Tests Verified

| Target / Suite | Verification | Result |
| :--- | :--- | :--- |
| `site/` (Astro 7.5) | `bun run build` | OK |
| `web/` (frontend + Rust) | `bunx tsc --noEmit` + `bun run build` + `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` + `--release` | OK (0 warnings, 9 tests) |
| `desktop/` (Rust GPUI) | `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` + `--release` | OK (0 warnings, 21 tests) |
| `mobile/` (Rust Slint + Android) | `cargo fmt --check` + `cargo clippy -j 1 --all-targets -- -D warnings` + `cargo test -j 1` | OK (0 warnings, 9 tests) |
