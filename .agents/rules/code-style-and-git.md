---
description: Padroes de formatacao (1 tab = 4 espacos), qualidade Rust/TS e politica de Git/GitHub Releases.
---

# Regra: Estilo de Codigo, Testes e Git

1. **Formatacao (`.editorconfig`):** 4 espacos, UTF-8, LF em codigo/docs e CRLF em `.bat`/`.cmd`.
2. **Qualidade Rust e controle de memoria no Windows:**
    - Ativar `.agents/skills/rust-best-practices/SKILL.md` e `.agents/skills/rust-review/SKILL.md`.
    - Manter **0 warnings** em `desktop/`, `web/` e `mobile/`.
    - Rodar `cargo test -j 1` sequencialmente em cada alvo.
3. **Politica de Git e Releases:**
    - Nunca commitar `.exe`, `.apk`, `.sqlite*`, `.mp4`, `.mp3`, `.env*`, `.keystore` ou `.jks`.
    - Manter `git config core.hooksPath .githooks` ativo.
    - Usar Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`), SemVer e `CHANGELOG.md`.
    - Publicar binarios exclusivamente via GitHub Releases (`build-all-release.bat --publish`).
4. **Politica do `STATUS.md`:** sempre sobrescrever o arquivo do zero com a data/hora atual de Brasilia (`America/Sao_Paulo`) na primeira linha no formato `Atualizado em DD/MM/AAAA às HH:mm (horário de Brasília)`.
