# TODO — v0.17.0 & v0.18.0

Atualizado em 27/12/2026. Os detalhes estão em [`STATUS.md`](STATUS.md) e [`plans/README.md`](plans/README.md).

## v0.17.0 (pronta para merge na PR #13)

- [x] **Android (029):** UI v2 integrada, Enter nos campos `KitTextField` (`slint_kit::install`), vídeo flutuante pausado (`primePausedFrame`) e Issue #12 fechada no GitHub
- [x] **Web (027, 018, 032):** UI v2, criação de conta na primeira execução, troca de senha/códigos de reserva e segurança validadas no navegador e em testes
- [x] **MCP playlists e canais em paralelo (031):** 29/29 ferramentas MCP testadas ponta a ponta contra `doclip-desktop.exe --mcp`
- [x] **Reddit sem cookies e auditoria de sites (034):** 27/27 links públicos testados sem cookies nas 5 plataformas + auto-update diário do `yt-dlp` gerenciado
- [x] **Design (035) e screenshots v2:** `design/v2/` regenerado via FigCraft MCP (203 frames, 0 avisos) e imagens v2 atualizadas no `README.md` e `site/`
- [x] **Plano 036:** cancelar download em andamento (< 100%) nos 3 targets (mata a árvore de processos e remove arquivos parciais sem registro no banco/telemetria)
- [x] **Plano 037:** seletor de qualidade de vídeo (360p a 2160p) sondado por vídeo antes de baixar, preservando a resolução escolhida sem downscale/re-encode desnecessário
- [x] **Plano 038:** 11 formatos (`MP4`, `MKV`, `WEBM`, `MOV`, `MP3`, `M4A`, `AAC`, `FLAC`, `WAV`, `OGG`, `OPUS`), entrada HLS/DASH (`.m3u8`, `.mpd`, `.m3u`) com proteção SSRF e legendas (`SRT`, `VTT`, `ASS`, `SSA`) + modo "só legenda"
- [x] **Changelog ao vivo + Login:** link **Changelog** no rodapé da sidebar puxando releases oficiais do GitHub (com fallback offline) nos 3 targets e título da tela de entrada simplificado para `Login`
- [x] **Auto-update e RPA QA (033):** auto-update ao vivo verificado contra GitHub Releases (`0.16.0`, 60 MB, SHA-256 + swap atômico) e RPA QA silencioso validado no Desktop
- [x] Versão `0.17.0` sincronizada nos 3 targets + `site/`, `CHANGELOG.md`, `STATUS.md`, push e PR #13 pronta para revisão

## Com você (após a PR #13)

- [ ] Testar o APK assinado num celular de verdade
- [ ] Fazer o merge da PR #13 (recomendado **merge commit** para preservar os links de commit no `CHANGELOG.md`)

## v0.18.0 (próxima release)

- [ ] **Plano 018 (parte final):** telas de troca de senha e códigos de recuperação no desktop e Android
- [ ] **Planos 020, 019 e 016:** lembrar só o usuário, migração `chrono` → `jiff`, documentação alinhada
- [ ] **Plano 022:** app iOS (aguardando decisão)
