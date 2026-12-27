# TODO — v0.17.0 & v0.18.0

Atualizado em 27/12/2026. Os detalhes estão em [`STATUS.md`](STATUS.md) e [`plans/README.md`](plans/README.md).

## v0.17.0 (em finalização na PR #13)

- [x] **Android (029):** corrigido Enter nos campos `KitTextField` (`slint_kit::install`) e vídeo flutuante preto quando pausado (`primePausedFrame`)
- [x] **Web (032 + telas novas):** revisado e validado no navegador com banco novo e banco legado `alex`
- [x] **Design (035):** `design/v2/` regenerado via FigCraft MCP (203 frames, 0 avisos)
- [x] **Robô de QA (033):** workspace `rpa/` criado com 21 cenários, 0 warnings e 8 testes passando
- [x] **Issue #12:** verificada corrigida (`afdb9f5`) e fechada no GitHub
- [x] Integração de Android (029), senha/web (018), telas web e conta inicial (032) na `release/v0.17.0`
- [ ] **Playlists e canais pelo MCP (031)** + **Reddit sem cookie e verificação de sites (034):** finalizar agente `Core Media Engineer` e integrar na `release/v0.17.0`
- [ ] Versão `0.17.0`: bump nos 3 targets + `site/`, `CHANGELOG.md`, `STATUS.md`, push e tirar PR #13 do rascunho

## Com você (após a PR #13 sair de rascunho)

- [ ] Testar o APK assinado num celular de verdade
- [ ] Fazer o merge da PR #13 (recomendado **merge commit** para preservar os links de commit no `CHANGELOG.md`)

## v0.18.0 (próxima release)

- [ ] **Plano 036:** cancelar download em andamento (< 100%) nos 3 targets
- [ ] **Plano 037:** seletor de qualidade de vídeo (360p a 2160p) analisado por vídeo antes de baixar
- [ ] **Plano 038:** formatos expandidos (`MP4`, `MKV`, `WEBM`, `MOV`, `MP3`, `M4A`, `AAC`, `FLAC`, `WAV`, `OGG`, `OPUS`), entrada HLS/DASH (`.m3u8`, `.mpd`, `.m3u`) e legendas (`SRT`, `VTT`, `ASS`, `SSA`)
- [ ] **Plano 018 (parte final):** telas de troca de senha e códigos de recuperação no desktop e Android
- [ ] **Planos 020, 019 e 016:** lembrar só o usuário, migração `chrono` → `jiff`, documentação alinhada
- [ ] Adicionar labels de acessibilidade em `desktop/src/ui/` e rodar o robô `rpa/` completo
- [ ] Teste prático MCP nas 36 playlists de Two Steps From Hell + screenshots finais no `README.md` e `site/`
