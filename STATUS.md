# Status do Projeto — MemeVault

**Última atualização (Brasília — America/Sao_Paulo):** 15/12/2026 13:10  
**Versão:** `v1.1.0`  
**Repositório:** `https://github.com/AlexGalhardo/meme-vault`

---

## Entregas Concluídas (`v1.1.0`)

- **Player de Vídeo Completo até 2x:** Reprodução fluida nos 3 alvos com Play/Pause, seek (`0:00`, `-5s`, `+5s`) e velocidade estilo YouTube (`0.5x`, `1x`, `1.25x`, `1.5x`, `2x`):
  - **Desktop (`desktop/`):** Streamer FFmpeg BGRA em tempo real (`desktop/src/services/video_player.rs`) renderizando `RenderImage` no GPUI com limpeza de GPU texture (`window.drop_image`).
  - **Web (`web/`):** HTML5 `<video>` com HTTP Range 206, controles explícitos e controle `playbackRate`.
  - **Mobile (`mobile/`):** `VideoView` nativo Android com barra de velocidades (`MediaPlayer.setPlaybackParams`).
- **Tela Configurações (padrão `patrimonio/`):** Link na sidebar/menu nos 3 alvos com:
  - Trava de segurança por sessão **"Deletar itens nessa sessão?"** (**desativada por padrão** a cada abertura do app);
  - **Auto-atualização (Auto-upgrade)** no padrão `patrimonio/` (`desktop/src/services/updater.rs`, `--no-auto-upgrade`, detecção de builds locais mais novas, limpeza automática de `.exe`/`.apk` obsoletos e parser pronto para GitHub Releases);
  - **Zoom geral** (`-20% (80%)`, `Padrão (100%)`, `+20% (120%)`), **Tela Cheia**, tema claro/escuro, pastas padrão (`exports/`, `uploads/`, SQLite) e status `yt-dlp` / `FFmpeg`.
- **Download em 2 Etapas + Campos Obrigatórios:**
  - Etapa 1: busca metadados da URL e exibe preview do vídeo;
  - Etapa 2: barra de progresso ao vivo `0%` → `100%`;
  - Campos **Link** e **Nome do Arquivo** obrigatórios com exibição explícita do caminho completo de destino no disco.
- **Botões Explícitos, Vermelhos Arredondados e Modais:**
  - Botões de exclusão vermelhos arredondados (`rounded-full`) protegidos pela trava de sessão;
  - Rótulos explícitos (`Criar Pasta`, `Escanear`, `Editar`, `Assistir`, `Renomear / Editar`, `Excluir`);
  - Modais dedicados para criação, edição/renomeação física no disco e confirmação de exclusão.
- **Pastas Padrão `uploads/` e `exports/`:** Versionadas vazias via `.gitkeep` com `.gitignore` ignorando arquivos de vídeo e áudio `.mp3`.

## Validação Técnica

- `web/`: `bun run build`, `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings` (0 warnings), `cargo test -j 1` (**8/8** passando).
- `desktop/`: `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings` (0 warnings), `cargo test -j 1 --lib && cargo test -j 1 --test desktop_test` (**13/13** passando).
- `mobile/`: `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings` (0 warnings), `cargo test -j 1` (**7/7** passando).
