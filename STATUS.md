# DoClip — Project Status

Last updated: **2027-01-01 17:15 BRT (`America/Sao_Paulo`)**
Current release: **`v0.20.4`** (branch `release/v0.20.4` -> `main`)

---

## Shipped in `v0.20.4`

- **FFmpeg Verification, PATH Enrichment & Unmerged Download Recovery (`shared/media.rs`, `shared/telemetry.rs`):** verifies that `ffmpeg -version` runs cleanly before invoking `yt-dlp`, passes `--ffmpeg-location` and prepends common FFmpeg directories to child `PATH` for both probing and downloads, falls back to progressive streams when FFmpeg is unavailable, recovers single fragmented downloads, reports actionable merge errors for unmerged streams (Fixes #29), and makes missing/broken FFmpeg reportable as a GitHub issue.
- **Report on GitHub Action on Every Error & Warning Toast (`desktop/`, `web/`):** every error and warning toast across Desktop and Web now includes a localized **Report** / **Reportar** action opening a pre-filled, sanitized GitHub Issue URL with severity and area context.
- **Licenses Screen Aligned with Toolsusy (`shared/licenses.rs`, `desktop/`, `web/`):** redesigned the Licenses screen to match Toolsusy's layout — top project card with `DoClip MIT` + GitHub repository CTA and amber copyleft warning callout, followed by a divided open-source software & fonts list with SPDX badges and **Project site** links.

---

## Verification Summary (`v0.20.4`)

- `desktop/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib` PASS.
- `web/`: `bun test` (62/62), `bun run typecheck`, `bun run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib` PASS.
- `mobile/`: `cargo check --locked --all-targets` PASS.
- Hygiene: `python3 scripts/changelog.py check 0.20.4` PASS.
