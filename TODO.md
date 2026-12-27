# TODO — v0.17.2 & v0.18.0

Atualizado em 27/12/2026. Os detalhes estão em [`STATUS.md`](STATUS.md) e [`plans/README.md`](plans/README.md).

## v0.17.2 (pronta para merge na PR `release/v0.17.2`)

- [x] **Tela Learn (tri-target):** guia compartilhado de formatos de vídeo, áudio e legendas (`en`/`pt`/`es`) com tamanhos reais medidos e tutorial de legendas no Desktop, Web e Android
- [x] **Botão Repeat (tri-target):** preferência persistida (`repeat`) e botão de repetir nos players de Desktop, Web e Android (`PlayerDialog`, `MiniVideoWindow` e `MiniAudioBar`)
- [x] **Correção Android (`3bd1eb7`):** sair de Settings com o botão voltar após visitar o Changelog
- [x] **Imagens IA, design, site e README:** capturas atualizadas com cenas geradas por IA, tela Learn e botão Repeat em `design/`, `site/` e `README.md`
- [x] **Qualidade e release `0.17.2`:** `bun run typecheck/test/build`, `site` build, `javac`, `cargo fmt/clippy/test -j 1` (0 avisos) em `mobile/`, `web/` e `desktop/`, versões sincronizadas (`AndroidManifest.xml` `versionCode="13"`), `CHANGELOG.md` (`0.17.2: OK`), `STATUS.md` e PR aberta

## Com você (após a PR `v0.17.2`)

- [ ] Fazer merge da PR `chore(release): v0.17.2` (recomendado **Create a merge commit** para preservar os links do `CHANGELOG.md`)
- [ ] Subir a tag `v0.17.2` na `main` para publicar os instaladores no GitHub Releases
- [ ] Testar o APK assinado num celular de verdade

## v0.18.0 (próxima release)

- [ ] **Plano 018 (parte final):** telas de troca de senha e códigos de recuperação no desktop e Android
- [ ] **Planos 020, 019 e 016:** lembrar só o usuário, migração `chrono` → `jiff`, documentação alinhada
- [ ] **Plano 022:** app iOS (aguardando decisão)
