# GEMINI.md

Este repositório utiliza [`AGENTS.md`](./AGENTS.md) como especificação canônica de arquitetura e manutenção, complementada pelas regras em `.agents/rules/` e skills em `.agents/skills/`.

## Diretrizes Rápidas para Antigravity / Gemini

- **Sempre iniciar cada sessão de trabalho ativando as skills de qualidade Rust (`BeautifulRust`):**
    - `.agents/skills/rust-best-practices/SKILL.md` — obrigatória ao escrever, refatorar ou depurar qualquer código Rust.
    - `.agents/skills/rust-review/SKILL.md` — obrigatória para revisar código/diffs Rust antes de concluir tarefas ou releases.
    - Siga `.agents/rules/rust-quality.md` e o workflow `.agents/workflows/rust-session.md`.
- **Sempre manter paridade tri-alvo:** `desktop/` (Windows GPUI Kit), `web/` (Laravel Rust + React + Inertia + Tailwind v4) e `mobile/` (Android Slint Kit).
- **Consultar as demais skills do workspace** quando aplicáveis:
    - `.agents/skills/add-feature-tri-target/SKILL.md` — novas telas, filtros, categorias ou migrações.
    - `.agents/skills/media-pipeline/SKILL.md` — pipeline de download (`yt-dlp`/`youtube-dl`), edição FFmpeg (trim/crop) e cortes de 60 segundos.
    - `.agents/skills/sync-release/SKILL.md` — builds sincronizados com o mesmo `MEMEVAULT_BUILD_STAMP` e GitHub Releases.
- **Padrão de código e entrega:** 4 espaços (`.editorconfig`), zero warnings em `cargo test` executados sequencialmente com `-j 1`, e distribuição de `.exe`/`.apk` via GitHub Releases (`build-all-release.bat --publish`).
- **Documentação de referência:** consulte `docs/architecture.md`, `docs/database-schema.md`, `docs/domain-memevault.md`, `docs/media-tools.md`, `docs/release-workflow.md` e `docs/testing-and-debugging.md`.
