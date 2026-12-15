---
description: Garante sincronizacao obrigatoria entre desktop/, web/ e mobile/ em todas as entregas do MemeVault.
---

# Regra: Sincronizacao Tri-Alvo (`desktop/`, `web/`, `mobile/`)

1. Toda funcionalidade, tela, filtro, categoria ou migracao SQLite deve ser entregue nos tres alvos:
    - `desktop/` (Rust + GPUI Kit + Laravel Rust + SQLite)
    - `web/` (Laravel Rust + React + Inertia.js + Tailwind CSS v4 + SQLite)
    - `mobile/` (Rust + Slint + Slint Kit + Laravel Rust + SQLite)
2. Regras puras de dominio e autenticacao vivem em `shared/` (`shared/auth.rs`, `shared/domain.rs`).
3. Migracoes SQLite em `desktop/database/migrations/` sao a fonte canonica e devem ser mantidas byte a byte identicas em `web/database/migrations/` e `mobile/database/migrations/`.
4. Nunca rode `cargo build` ou `cargo test` de multiplos alvos simultaneamente no Windows (8 GB RAM); execute sempre sequencialmente com `-j 1`.
