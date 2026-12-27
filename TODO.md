# TODO — v0.18.1 & v0.19.0

Atualizado em 27/12/2026. Os detalhes estão em [`STATUS.md`](STATUS.md) e [`plans/README.md`](plans/README.md).

## v0.18.1 (pronta para merge na `release/v0.18.1`)

- [x] **Categorias no topo da Biblioteca (Desktop e Web):** filtro de Categorias movido para o topo do card lateral, acima de Playlists
- [x] **Acordeão de Artistas / pastas pai e criação guiada (Desktop, Web e Android):** agrupamento compartilhado em `shared/domain.rs`, acordeão recolhível com contagem agregada, criação diferenciando **Artista / pasta** vs **Playlist no artista**, ação rápida **"Nova playlist dentro"** no menu do artista, e escopo agregado no Android
- [x] **Mockups FigCraft (`design/v2/`):** `01-biblioteca.png`, `09b-nova-playlist.png`, tema claro, todos os 12 monitores e contact sheets regenerados com 0 avisos
- [x] **Qualidade e release `0.18.1`:** `bun run typecheck/test/build` (60 testes), `cargo fmt/clippy/test -j 1` (0 avisos) em `web/`, `desktop/` e `mobile/`, versões sincronizadas (`AndroidManifest.xml` `versionCode="14"`), `CHANGELOG.md` (`0.18.1: OK`) e `STATUS.md`

## Com você (após a PR `v0.18.1`)

- [ ] Fazer merge da PR `chore(release): v0.18.1` (recomendado **Create a merge commit** para preservar os links do `CHANGELOG.md`)
- [ ] Subir a tag `v0.18.1` na `main` para publicar os instaladores e o APK assinado no GitHub Releases

## v0.19.0 (próxima release)

- [ ] **Plano 018 (parte final):** telas de troca de senha e códigos de recuperação no desktop e Android
- [ ] **Planos 020, 019 e 016:** lembrar só o usuário, migração `chrono` → `jiff`, documentação alinhada
- [ ] **Plano 022:** app iOS (aguardando decisão)
