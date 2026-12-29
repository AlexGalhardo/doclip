# GEMINI.md

This repository uses [`AGENTS.md`](./AGENTS.md) as its canonical architecture and maintenance specification, complemented by the rules in `.agents/rules/` and skills in `.agents/skills/`.

## Quick Directives for Antigravity / Gemini

- **Always start every working session by activating the Rust quality skills (`BeautifulRust`):**
    - `.agents/skills/rust-best-practices/SKILL.md` — mandatory when writing, refactoring, or debugging Rust code.
    - `.agents/skills/rust-review/SKILL.md` — mandatory when reviewing Rust code/diffs before completing tasks or releases.
    - Follow `.agents/rules/rust-quality.md` and `.agents/workflows/rust-session.md`.
- **Always maintain tri-target parity and docs/UI sync:** `desktop/` (Windows GPUI Kit), `web/` (Laravel Rust + React + Inertia + Tailwind CSS v4), and `mobile/` (Android Slint Kit). Whenever UI, features, CLI/MCP, or pipelines change, keep `design/v2/` (FigCraft), `site/`, `README.md`, `docs/`, `.agents/skills/`, and `.agents/rules/` updated in the same delivery/PR (`.agents/rules/docs-and-site-sync.md`, `.agents/rules/figcraft-design.md`).
- **Consult workspace skills when applicable:**
    - `.agents/skills/add-feature-tri-target/SKILL.md` — new screens, filters, categories, or SQLite migrations.
    - `.agents/skills/media-pipeline/SKILL.md` — download pipeline (`yt-dlp`/`youtube-dl`, cookies auth), FFmpeg editing (trim/visual crop), `.mp3` extraction, and 60-second splitting.
    - `.agents/skills/sync-release/SKILL.md` — synchronized builds with the same `DOCLIP_BUILD_STAMP` and GitHub Releases publishing.
- **Code and delivery standards:** 4 spaces (`.editorconfig`), zero warnings in sequential `cargo test -j 1` runs, and binary distribution via GitHub Releases (`build-all-release.bat --publish`).
- **Reference documentation:** see `docs/architecture.md`, `docs/database-schema.md`, `docs/domain-doclip.md`, `docs/media-tools.md`, `docs/release-workflow.md`, and `docs/testing-and-debugging.md`.
