---
trigger: always_on
description: Qualidade obrigatoria de codigo Rust usando as skills rust-best-practices e rust-review (BeautifulRust) em todas as sessoes de trabalho.
---

# Regra: Qualidade Rust Obrigatoria (BeautifulRust)

1. **Ativacao obrigatoria no inicio de toda sessao de trabalho:**
    - Sempre que iniciar uma sessao de trabalho que envolva codigo Rust (`shared/`, `desktop/`, `web/`, `mobile/`), leitura de diffs, refatoracao, diagnostico ou preparacao de release, **leia e ative obrigatoriamente** as duas skills instaladas no projeto:
        - `.agents/skills/rust-best-practices/SKILL.md`
        - `.agents/skills/rust-review/SKILL.md`
2. **Escrita e evolucao de codigo (`rust-best-practices`):**
    - Evitar `unwrap()` em caminhos alcancaveis fora de testes; preferir `Result`/`Option` ou `expect("motivo com contexto")`.
    - Preferir `&str`/`&[T]` em parametros, modelar invariantes com enums/newtypes em vez de parametros `bool` ambiguos e evitar `.clone()` apenas para satisfazer o borrow checker.
3. **Revisao obrigatoria antes de concluir (`rust-review`):**
    - Validar `cargo fmt --check`, `cargo clippy` e `cargo test -j 1` sequencialmente em `desktop/`, `web/` e `mobile/`, mantendo **0 warnings**.
    - Seguir o workflow `.agents/workflows/rust-session.md`.
