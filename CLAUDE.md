# CLAUDE.md

Este repositório segue as diretrizes canônicas documentadas em [`AGENTS.md`](./AGENTS.md). Leia `AGENTS.md` integralmente antes de fazer alterações.

## Resumo Operacional para Claude Code

1. **Alvos sincronizados:** toda alteração funcional deve manter paridade entre `desktop/` (GPUI Kit), `web/` (Laravel Rust + React + Inertia + Tailwind v4) e `mobile/` (Slint + Slint Kit + Android).
2. **Arquivos compartilhados:** regras puras vivem em `shared/`; migrações SQLite e `assets/logo.png` devem permanecer idênticos entre `desktop/`, `web/` e `mobile/`.
3. **Formatação:** 1 tab = 4 espaços (`.editorconfig`), zero warnings em Rust.
4. **Ambiente Windows:**
    - Cargo em `%USERPROFILE%\.cargo\bin`, Bun em `%USERPROFILE%\.bun\bin`.
    - MSVC via `%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat`.
    - Android SDK/JDK/NDK configurados automaticamente por `mobile/build-apk.bat`.
    - Nunca execute `cargo test`/`cargo build` de `desktop/`, `web/` e `mobile/` simultaneamente; use `-j 1` sequencialmente.
5. **Versionamento e Releases:**
    - Hooks em `.githooks/` (`git config core.hooksPath .githooks`).
    - Conventional Commits + SemVer + `CHANGELOG.md`.
    - Binários `.exe` e `.apk` ficam fora do Git e são publicados via `build-all-release.bat --publish`.
6. **Qualidade Rust:** ative `.agents/skills/rust-best-practices/SKILL.md` e `.agents/skills/rust-review/SKILL.md` em toda sessão Rust.
