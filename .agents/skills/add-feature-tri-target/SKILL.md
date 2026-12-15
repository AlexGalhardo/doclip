---
name: add-feature-tri-target
description: Implementa novas telas, filtros, categorias, acoes ou migracoes SQLite mantendo paridade entre desktop/, web/ e mobile/.
---

# Skill: Adicionar Funcionalidade Tri-Alvo (MemeVault)

1. Atualize os tipos e validacoes puras em `shared/domain.rs` (e `shared/auth.rs` se envolver autenticacao).
2. Se houver mudanca de banco, crie/atualize a migracao em `desktop/database/migrations/` e copie byte a byte para `web/database/migrations/` e `mobile/database/migrations/`.
3. Implemente o servico e a tela em:
    - `desktop/` (GPUI Kit + Laravel Rust)
    - `web/` (Laravel Rust + React + Inertia + Tailwind v4)
    - `mobile/` (Slint Kit + Android JNI + Laravel Rust)
4. Adicione testes cobrindo a nova funcionalidade e valide sequencialmente com `-j 1` nos 3 alvos.
