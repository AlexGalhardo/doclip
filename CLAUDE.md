# CLAUDE.md

This repository uses [`AGENTS.md`](./AGENTS.md) as its canonical architecture and maintenance specification.

## Quick Directives for Claude Code

- Always start every Rust session by reading and applying `.agents/skills/rust-best-practices/SKILL.md` and `.agents/skills/rust-review/SKILL.md`.
- Maintain strict tri-target parity across `desktop/` (Windows GPUI Kit), `web/` (Laravel Rust + React + Inertia + Tailwind CSS v4), and `mobile/` (Android Slint Kit).
- Run `cargo fmt`, `cargo clippy -j 1 --all-targets -- -D warnings`, and `cargo test -j 1` **sequentially** across targets with zero warnings.
- Never commit compiled binaries, SQLite databases, or media files; distribute releases via `build-all-release.bat --publish`.
- Consult `.agents/rules/`, `.agents/skills/`, and `docs/` for detailed specifications.
