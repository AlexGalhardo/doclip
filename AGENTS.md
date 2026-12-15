# AGENTS.md — Guia Canônico para Agentes de IA

Este documento define a arquitetura, as convenções obrigatórias e os procedimentos de manutenção do monorepo **MemeVault**.

Leia também as regras em `.agents/rules/`, siga o workflow em `.agents/workflows/rust-session.md` e **inicie obrigatoriamente as skills `rust-best-practices` e `rust-review`** (`.agents/skills/rust-best-practices/SKILL.md` e `.agents/skills/rust-review/SKILL.md`) em toda sessão de trabalho, além das demais skills em `.agents/skills/` conforme a tarefa.

---

## 1. Mapa do Monorepo

| Diretório | Papel | Stack |
| :--- | :--- | :--- |
| `shared/` | Domínio compartilhado, autenticação PBKDF2 (`alex`/`alex123`), validação de mídia, planejamento de cortes 60s e regras puras | Rust (`ring`, `serde`) |
| `desktop/` | Aplicativo nativo Windows 10 principal (Vault, downloads yt-dlp/youtube-dl, edição FFmpeg, 60s, player inline + servidor web LAN embutido) | Rust, GPUI Kit, Laravel Rust, SQLite |
| `web/` | Aplicativo Web full-stack com Inertia.js, React e Tailwind CSS v4 (streaming HTTP Range, upload, edição, downloads, 60s) | Rust (`laravel-rust` + Inertia), React, TypeScript, Tailwind CSS v4, Vite, Bun |
| `mobile/` | Aplicativo Android nativo (Vault local + player nativo Android `VideoView` + trim/corte 60s nativo + ponte opcional para servidor PC LAN) | Rust, Slint, Slint Kit, Laravel Rust, SQLite, `cargo apk2` |
| `docs/` | Documentação técnica detalhada (arquitetura, banco, domínio, mídia, release, testes) | Markdown |
| `.agents/` | Regras (`rules/`), skills (`skills/`) e workflows (`workflows/`) | Markdown com frontmatter YAML |
| `.githooks/` | Validações automáticas de `pre-commit` e `pre-push` | POSIX `sh` |

---

## 2. Regras Invioláveis

1. **Paridade nos 3 alvos (`desktop/`, `web/`, `mobile/`):** todas as 8 seções principais da sidebar (`Vault`, `YouTube`, `X.com`, `Reddit`, `Instagram`, `TikTok`, `Edit Video`, `60 seconds`), login (`alex`/`alex123`), 6 categorias iniciais, espaço em disco por vault e por vídeo, limite máximo de 10 minutos e preview completo de vídeo devem funcionar nos 3 alvos.
2. **Fonte única da verdade:**
    - Regras puras de domínio e autenticação vivem em `shared/` (`shared/auth.rs`, `shared/domain.rs`).
    - Migrações SQLite em `desktop/database/migrations/` devem permanecer byte a byte idênticas em `mobile/database/migrations/` e `web/database/migrations/`.
    - O hook `.githooks/pre-commit` bloqueia commits se migrações ou `assets/logo.png` divergirem.
3. **Formatação:** respeite `.editorconfig` (**1 tab = 4 espaços**, UTF-8, LF em código/docs, CRLF em `.bat`).
4. **Zero warnings e testes sequenciais no Windows (8 GB RAM):** execute `cargo test` e `cargo clippy` **sequencialmente** (`desktop/` -> `web/` -> `mobile/`, nunca em paralelo) e use **`-j 1`** para evitar múltiplos processos `link.exe` simultâneos.
5. **Binários e mídias fora do Git:** nunca commite `.exe`, `.apk`, `.sqlite*`, `.mp4`, `.mp3`, `.env` ou `.keystore`. Use `build-all-release.bat --publish` para publicar no **GitHub Releases** com o mesmo `MEMEVAULT_BUILD_STAMP`.
6. **Conventional Commits + SemVer + Keep a Changelog:** toda entrega atualiza `CHANGELOG.md` e `STATUS.md` (sobrescrito limpo do zero com data/hora de Brasília `America/Sao_Paulo`).
7. **Regras de domínio críticas do MemeVault:**
    - Usuário default no seed inicial: **`alex`** / senha **`alex123`** (PBKDF2-HMAC-SHA256).
    - Categorias iniciais obrigatórias: **Risadas**, **Danças**, **Não Acredito**, **Games**, **Filmes**, **Chorando**.
    - Limite máximo rigoroso de **10 minutos (`600` segundos)** para downloads, importações, edições e cortes de 60 segundos.
    - Espaço em disco (bytes formatados) exibido em cada pasta (vault) e em cada vídeo/áudio individual.
    - Preview de vídeo completo disponível nos assets do Vault, downloads, Edit Video e 60 seconds.
8. **Qualidade Rust obrigatória (`BeautifulRust`):** ative `.agents/skills/rust-best-practices/SKILL.md` e `.agents/skills/rust-review/SKILL.md` em toda sessão Rust.

---

## 3. Comandos Rápidos (Windows PowerShell)

```powershell
# Garantir hooks ativos
git config core.hooksPath .githooks

# Build frontend Web (React + Inertia + Tailwind v4)
cmd /c "set PATH=%USERPROFILE%\.bun\bin;%PATH% && cd /d C:\dev\vault\web && bun install && bun run build"

# Testes Desktop (sequencial, -j 1)
cmd /c "set PATH=%USERPROFILE%\.cargo\bin;%PATH% && if exist %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat call %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat && cd /d C:\dev\vault\desktop && cargo test -j 1"

# Testes Web (sequencial, -j 1)
cmd /c "set PATH=%USERPROFILE%\.cargo\bin;%PATH% && if exist %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat call %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat && cd /d C:\dev\vault\web && cargo test -j 1"

# Testes Mobile (sequencial, -j 1)
cmd /c "set PATH=%USERPROFILE%\.cargo\bin;%PATH% && if exist %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat call %LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat && cd /d C:\dev\vault\mobile && cargo test -j 1"

# Release sincronizado (Web + Desktop + Mobile)
cmd /c "C:\dev\vault\build-all-release.bat"

# Release sincronizado + publicação automática no GitHub Releases
cmd /c "C:\dev\vault\build-all-release.bat --publish"
```

---

## 4. Referências

- Regras: `.agents/rules/rust-quality.md`, `.agents/rules/tri-target-sync.md`, `.agents/rules/domain-memevault.md`, `.agents/rules/code-style-and-git.md`
- Workflow: `.agents/workflows/rust-session.md`
- Skills: `.agents/skills/rust-best-practices/SKILL.md`, `.agents/skills/rust-review/SKILL.md`, `.agents/skills/add-feature-tri-target/SKILL.md`, `.agents/skills/media-pipeline/SKILL.md`, `.agents/skills/sync-release/SKILL.md`
- Documentação: `docs/architecture.md`, `docs/database-schema.md`, `docs/domain-memevault.md`, `docs/media-tools.md`, `docs/release-workflow.md`, `docs/testing-and-debugging.md`
