# TODO — v0.17.1 & v0.18.0

Atualizado em 27/12/2026. Os detalhes estão em [`STATUS.md`](STATUS.md) e [`plans/README.md`](plans/README.md).

## v0.17.1 (pronta para merge na PR `release/v0.17.1`)

- [x] **Issues #14 e #15:** desempacotar `.shim` do Scoop + resolver junctions NTFS via `read_link` em `shared/media.rs`, sanitizar `PATH` + `--no-plugin-dirs` quando `ProcessRedirectionTrustPolicy` estiver ativo, e guardar `RedirectionGuard=no` para Inno Setup 6.7.0–6.7.3 em `packaging/windows/doclip.iss`
- [x] **Sidebar `Assistants` → `Agents`:** renomeado em `shared/i18n.rs` (`Agents` / `Agentes` / `Agentes`) e atualizado no RPA (`rpa/src/scenarios/{navigation,system}.rs`)
- [x] **Testes e qualidade:** `cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings` e `cargo test --locked -j 1` verdes em `web/`, `desktop/`, `mobile/` e `rpa/`
- [x] **Release `0.17.1`:** versões sincronizadas nos 3 targets + `AndroidManifest.xml` (`versionCode="12"`), `build-all-release.bat`, `site/`, `Cargo.lock`, `CHANGELOG.md` (`0.17.1: OK`), `STATUS.md` e PR aberta

## Com você (após a PR `v0.17.1`)

- [ ] Fazer merge da PR `chore(release): v0.17.1` (recomendado **Create a merge commit** para preservar os links do `CHANGELOG.md`)
- [ ] Subir a tag `v0.17.1` na `main` para publicar os instaladores corrigidos no GitHub Releases
- [ ] Testar o APK assinado num celular de verdade

## v0.18.0 (próxima release)

- [ ] **Plano 018 (parte final):** telas de troca de senha e códigos de recuperação no desktop e Android
- [ ] **Planos 020, 019 e 016:** lembrar só o usuário, migração `chrono` → `jiff`, documentação alinhada
- [ ] **Plano 022:** app iOS (aguardando decisão)
