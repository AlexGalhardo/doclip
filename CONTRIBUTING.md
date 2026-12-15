# Contributing

Thank you for your interest in contributing to **MemeVault**. This is an open-source, local-first
short-video and meme vault built in Rust with tri-target parity across Desktop (`desktop/`),
Web (`web/`), and Android (`mobile/`).

## Before You Write Code

- Open an issue first to discuss new features or architectural changes.
- Read [`AGENTS.md`](AGENTS.md) and [`docs/architecture.md`](docs/architecture.md) to understand the
  shared domain model (`shared/`) and tri-target parity requirements.
- Respect the repository code style in `.editorconfig` (4-space indentation, UTF-8, LF for source
  and docs, CRLF for `.bat` scripts).

## Development Setup

Requirements:

- **Rust 1.99+** (`rustfmt` and `clippy` components installed)
- **[Bun](https://bun.sh)** for building the Web frontend (`web/`)
- **FFmpeg / FFprobe** and **yt-dlp** on `PATH` (or configured in Settings)
- Android NDK + `cargo apk2` (only needed when compiling Android APKs in `mobile/`)

```powershell
# Enable repository Git hooks (blocks binaries/media/migrations drift)
git config core.hooksPath .githooks

# Build the Web React + Inertia + Tailwind CSS v4 bundle
cmd /c "cd /d web && bun install && bun run build"
```

## Quality Gates

Every pull request must pass all checks with **zero warnings**. On Windows machines with 8 GB RAM,
always run Cargo targets **sequentially** with `-j 1`:

```powershell
# 1. Web
cmd /c "cd /d web && cargo fmt --check && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1"

# 2. Desktop
cmd /c "cd /d desktop && cargo fmt --check && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1"

# 3. Mobile
cmd /c "cd /d mobile && cargo fmt --check && cargo clippy -j 1 --all-targets -- -D warnings && cargo test -j 1"
```

Optional live E2E suite (tests real downloads on YouTube, X.com, Reddit, Instagram, and TikTok):

```powershell
cmd /c "run-e2e-real.bat"
```

## Commit and Release Conventions

- Follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).
- Keep SQLite migrations byte-identical across `desktop/database/migrations/`, `web/database/migrations/`, and `mobile/database/migrations/`.
- Keep `desktop/assets/logo.png` and `mobile/assets/logo.png` byte-identical.
- Never commit `.exe`, `.apk`, `.sqlite*`, `.mp4`, `.mp3`, `.env`, or `.keystore` files.
- Document user-facing changes in [`CHANGELOG.md`](CHANGELOG.md).
