---
description: Fluxo obrigatorio de sessao de trabalho Rust ativando rust-best-practices e rust-review desde o inicio.
---

# Workflow: Sessao de Trabalho Rust (MemeVault)

1. **Inicio obrigatorio:**
    - Carregue `.agents/skills/rust-best-practices/SKILL.md` e `.agents/skills/rust-review/SKILL.md`.
    - Consulte `AGENTS.md` e `.agents/rules/`.
2. **Implementacao (`rust-best-practices`):**
    - Mantenha regras de negocio puras em `shared/`.
    - Evite `unwrap()` fora de testes, evite `bool` ambiguos em APIs publicas e propague erros com contexto claro em portugues.
    - Sincronize migracoes SQLite entre `desktop/`, `web/` e `mobile/`.
3. **Verificacao sequencial (`rust-review`):**
    - Rode `cargo fmt --check`, `cargo clippy -- -D warnings` e `cargo test -j 1` sequencialmente em `desktop/`, `web/` e `mobile/`.
    - Rode `bun run build` em `web/` para validar React + TypeScript + Tailwind v4.
    - Revise o diff seguindo `rust-review` antes de commitar ou publicar release.
