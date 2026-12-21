# Tarefas

## Release `v0.13.0`

- [x] 1. Corrigir erro `waveOutOpen code 2` ao dar play em arquivos `.mp3` no Desktop (`desktop/src/services/audio_player.rs` com negociação automática de device/formato e fallback silencioso não-fatal).
- [x] 2. Deixar o Preview sempre ativo (`ON`) como default e remover o card de `play` no footer da tela de Library (Desktop, Web e Mobile).
- [x] 3. Diminuir ~20% o width da sidebar (Desktop, Web e Mobile drawer).
- [x] 4. Melhorar a UI/UX da tela de Library e criar designs FigCraft para o monitor atual (`1366×768`) e para as 10 dimensões de monitor mais usadas no mercado mundial (todas as 9 telas em cada dimensão), organizados em `design/monitors/` e `design/library/`, aplicados no código com detecção automática em background das dimensões do monitor e ajuste proporcional de fontes, sidebar e painéis.
- [x] 5. Deixar as bordas gerais da aplicação bem levemente arredondadas (`4–6 px`) em Desktop, Web e Mobile.
- [x] 6. Corrigir crash ao clicar no botão de upload de vídeo/áudio (mover todos os `rfd::FileDialog` para thread OS dedicada fora do loop Win32 COM/GPUI).
- [x] 7. Corrigir os 4 links de download do site comercial (`site/src/pages/index.astro`) para `v0.13.0` (sem 404, com resolução automática do asset mais recente por OS) e tornar `.github/workflows/release.yml` resiliente a falhas de runner individual.
- [x] 8. Atualizar `CHANGELOG.md`, `STATUS.md`, bumps de versão para `0.13.0` e abrir a PR `chore(release): v0.13.0`.
