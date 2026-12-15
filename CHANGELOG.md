# Changelog

Todas as alterações relevantes do **MemeVault** são documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e este projeto segue [Versionamento Semântico (SemVer)](https://semver.org/lang/pt-BR/).

## [1.4.0] - 2026-12-15

### Added

- **spotify-mp3-audio-player:** Built a full Spotify-style inline `.mp3` audio player inside Preview across Desktop (real-time native Windows `winmm.dll` `waveOut` + FFmpeg PCM streaming, Play/Pause, clickable timeline scrubber, `-10s`/`+10s`, volume presets + Mute, playback speed `0.5x–2x`) and Web (custom Spotify-style HTML5 `<audio>` player with scrubber, volume slider, mute, and speed).
- **subfolders-depth-2:** Added Level-2 subfolder creation inside the `Create Folder` modal across Desktop, Web, and Mobile (`0. exports/` -> `1. exports/games/` -> `2. exports/games/gta6/`, strictly enforced to max depth 2 with automatic `video/` + `audio/` subfolders and linked UPPERCASE categories).
- **activity-history:** Added a new **`History` (`Histórico`)** sidebar tab backed by the synchronized SQLite migration `2026_12_15_000002_create_activity_history.rs` (byte-identical across `desktop/`, `web/`, and `mobile/`) and `GET /api/v1/history`, logging folder creations, category creations, downloads, video edits, 60s splits, MP3 extractions, renames, moves, and deletions.
- **mcp-server-and-docs:** Implemented a complete built-in **JSON-RPC 2.0 MCP Server** (`desktop/src/services/mcp.rs`) supporting both **stdio** (`memevault-desktop.exe --mcp`) and **local HTTP** (`127.0.0.1:7337/mcp` with Start/Stop toggle in the new **`MCP`** sidebar tab), exposing 11 autonomous tools, 2 live resources, copyable AI client configs, and [docs/mcp-server.md](docs/mcp-server.md).
- **processing-spinners:** Added animated spinning loaders and active processing banners on **Edit Video** and **60 Seconds** screens while FFmpeg / MediaMuxer runs in the background.
- **didactic-guides-and-tooltips:** Added a numbered 4-step `cookies.txt` setup tutorial for Reddit downloads (Brave/Chrome/Edge Windows DPAPI lock explanation + recommended `cookies.txt`/Firefox workflow) and helpful tooltips/hints on main inputs.

### Fixed

- **desktop-file-dialog-crash:** Fixed the Windows Desktop crash when clicking `Upload / Pick Video` (Edit Video & 60 Seconds) or `Select cookies.txt` by moving all `rfd::FileDialog` invocations off the GPUI UI thread onto dedicated OS threads (`std::thread::Builder`) bridged via async channels so Win32 COM modal pumps never re-enter GPUI.
- **smart-cookie-scoping:** Fixed the Reddit/Brave cookies DPAPI bug that also broke YouTube and X.com downloads: non-Reddit-post URLs (YouTube, X.com, Instagram, TikTok, `v.redd.it`) now always run anonymously first and only retry with cookies when authentication is explicitly required.

### Changed

- **home-filter-bar-redesign:** Main Home search now searches strictly by asset description/name (`title`/`file_name`), and the category pill/check bar has been replaced by 3 clean dropdown filters (**Folder**, **Category**, and **Format** `.mp4`/`.mp3`).
- **destination-folder-label:** Simplified the Download destination label from `'Destination Vault Folder (exports/)'` / `'Pasta Vault de Destino (exports/)'` to **`'Destination Folder'`** / **`'Pasta de Destino'`**.

## [1.3.0] - 2026-12-15

### Added

- **default-vaults:** Added 5 new pre-seeded `snake_case` Vault folders in `exports/` (`musicas`, `memes`, `tech`, `animais`, `engracado`), bringing the total to **12 default vaults**, each with `video/` and `audio/` subfolders.
- **home-3-columns-and-categories:** Redesigned the **Home** screen with **`Create Folder`** and **`Create Category`** buttons on the far right of the top header row, search & filters right at the top of the main content area, removed the `"Vault Folders / exports/..."` heading/subtext, and split the workspace into **3 equal-width columns** (`Folders` | `Assets` | `Playable Preview`) with uniform card styling.
- **linked-uppercase-categories:** Categories are now automatically linked 1:1 with Vault folder names (`games` -> `GAMES`, `nao_acredito` -> `NAO ACREDITO`, etc.), stored and typed strictly in **UPPERCASE alphanumeric** (letters, numbers, spaces only — zero special characters, case-insensitive unique, maximum **20** categories) with `POST /api/v1/categories` parity across Desktop, Web, and Mobile.
- **collapsible-sidebar:** Added a **Minimize / Maximize sidebar** toggle button on Desktop and Web (persisted in SQLite `app_prefs.side_min`).
- **reddit-cookies-auth:** Resolved the Reddit `Account authentication is required` error by adding first-class `yt-dlp` cookies support (`--cookies <cookies.txt>` and `--cookies-from-browser firefox|chrome|edge|brave`) directly on the Reddit Download page and in Settings (plus auto-detection of `shared/cookies.txt` and `%LOCALAPPDATA%\MemeVault\cookies.txt`) with clear actionable guidance.
- **official-icon:** Converted and deployed the new official project icon across all targets (`assets/logo.png`, `desktop/assets/logo.png`, `desktop/build/windows/icon.ico`, `mobile/assets/logo.png`, `mobile/android/res/drawable/memevault.png`, `web/public/logo.png`, `/favicon.ico`, sidebars, and login screens).
- **open-source-docs:** Standardized the repository as an MIT open-source project modeled on `vukem-tools`, adding `LICENSE.md`, `SECURITY.md`, `CONTRIBUTING.md`, and `CODE_OF_CONDUCT.md`, and translating `README.md`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `docs/`, `.agents/rules/`, `.agents/skills/`, and `.agents/workflows/` into English.

### Changed

- **session-delete-visibility:** When *"Allow deleting items in this session?"* is disabled in Settings, all **Delete** buttons are now completely **hidden** from the UI across Desktop, Web, and Mobile.
- **unified-asset-naming-and-uniqueness:** Enforced unified asset naming (`title == disk file_stem`, `4` to `128` characters), global duplicate name blocking across all folders and categories, and blocking duplicate `.mp3` audio extraction from the same video.
- **cleaner-download-forms:** Removed total folder byte sizes from destination Vault selectors on Download pages (shown on Home only) and simplified format buttons to **`.mp4`** and **`.mp3`** (without `video/` and `audio/` labels).

## [1.2.0] - 2026-12-15

### Added

- **toast-notifications:** Notificações **Toast** flutuantes no canto superior direito (`success`/`error`/`warning`) nos 3 alvos (`desktop/`, `web/`, `mobile/`), substituindo todos os banners fixos de alerta na interface.
- **vaults-snake-case-and-audio:** Estrutura canônica exclusivamente dentro de `exports/` com **7 pastas padrão em `snake_case` minúsculo** (`games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`), cada uma com subpastas `video/` e `audio/`, validação/normalização rigorosa em `snake_case` ao criar/renomear vaults e botão **"Save Audio (.mp3)"** no preview do vídeo para extrair `.mp3` via FFmpeg diretamente em `<vault>/audio/`.
- **timeline-and-visual-crop:** Barra de **timeline clicável** estilo YouTube no preview de vídeo (clique em qualquer posição para pular para o instante exato) e **crop visual manual com o mouse** diretamente sobre o vídeo na tela **Editar Vídeo** (removidos os campos numéricos manuais de X/Y/W/H).
- **i18n:** Sistema completo de internacionalização em **Configurações** com **English (Default)**, **Português** e **Español** traduzindo toda a UI (`shared/i18n.rs`, `web/resources/js/i18n.ts` e `mobile/ui/app.slint`), incluindo rótulos da sidebar (`Home`/`Início`, `Edit Video`/`Editar Vídeo`, `60 Seconds`/`60 Segundos`).
- **vault-ux-and-copy-path:** Exibição da **data de criação** (`created_at`) nos vídeos individuais, listas de recentes e preview; botão **Copiar Caminho** em pastas Vault e arquivos; edição de vídeo para renomear título/arquivo físico **e mover entre pastas Vault**; seleção explícita da pasta Vault de destino nas telas de download.
- **shared-sqlite-and-theme:** Banco SQLite padrão unificado em `shared/memevault.sqlite` (compartilhado entre Desktop, Web e preview Mobile), login flat limpo (sem card, sem subtexto, botão `"Sign In"`/`"Entrar"`), rodapé da sidebar no padrão `patrimonio/` (divisor `<hr/>`, Configurações, Tema, Usuário + Logout, sem linha de Build) e **texto preto puro** no tema claro para contraste máximo.
- **e2e-suite:** Suíte E2E completa ([desktop/tests/e2e_platforms_test.rs](desktop/tests/e2e_platforms_test.rs) + [run-e2e-real.bat](run-e2e-real.bat)) validando fluxo local (upload em `uploads/`, trim+crop em `exports/<vault>/video/`, extração MP4→MP3 em `exports/<vault>/audio/`, corte 60s, rename/move e preferências i18n) **e downloads reais com links públicos nas 5 plataformas** (`YouTube`, `X.com`, `Reddit`, `Instagram` e `TikTok`).

## [1.1.0] - 2026-12-15

### Added

- **video-player:** Player de vídeo completo nos 3 alvos com reprodução fluida em tempo real, Play/Pause, seek (`0:00`, `-5s`, `+5s`) e controle de velocidade estilo YouTube até **2x** (`0.5x`, `1x`, `1.25x`, `1.5x`, `2x`) — decoder FFmpeg BGRA ao vivo no GPUI Desktop, HTML5 `<video>` com controle `playbackRate` na Web e `VideoView` + `MediaPlayer.setPlaybackParams` no Android.
- **settings:** Nova tela **Configurações** com link na sidebar/menu nos 3 alvos seguindo o padrão do projeto `patrimonio/`:
  - Trava de segurança por sessão **"Deletar itens nessa sessão?"** (sempre **desativada por padrão** ao abrir o app);
  - **Auto-atualização (Auto-upgrade)** no padrão `patrimonio/` (`desktop/src/services/updater.rs`, `--no-auto-upgrade`, verificação local de builds mais novas, limpeza automática de `.exe`/`.apk` obsoletos e parser pronto para GitHub Releases);
  - **Zoom geral** (`-20% (80%)`, `Padrão (100%)`, `+20% (120%)`), **Tela Cheia**, tema claro/escuro e visualização/cópia das pastas padrão (`exports/`, `uploads/`, SQLite).
- **downloads:** Barra de loading em **2 etapas** nos downloads (Etapa 1: busca metadados + exibe preview do vídeo da URL; Etapa 2: barra de progresso ao vivo `0%` → `100%` via `yt-dlp`), campos **Link** e **Nome do Arquivo** obrigatórios e exibição explícita do caminho completo onde o vídeo será salvo.
- **ux-modals:** Botões de exclusão vermelhos arredondados (`rounded-full`), botões com rótulos explícitos (`Criar Pasta`, `Escanear`, `Editar`, `Assistir`, `Renomear / Editar`, `Excluir`) e modais dedicados para criação, edição/renomeação de arquivo no disco e **confirmação obrigatória de exclusão**.
- **storage:** Pastas padrão `uploads/` e `exports/` criadas e versionadas vazias (`.gitkeep`) na raiz do repositório, com `.gitignore` ignorando arquivos de vídeo e `.mp3`.

## [1.0.0] - 2026-12-15

### Added

- **scaffold:** Estrutura monorepo tri-alvo (`shared/`, `desktop/`, `web/`, `mobile/`), `.editorconfig`, `.githooks/`, `.agents/` (com skills BeautifulRust), `docs/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md` e `build-all-release.bat`.
- **auth:** Login local PBKDF2-HMAC-SHA256 com usuário padrão `alex` / `alex123` semeado no SQLite em todos os alvos.
- **vault:** Criação, edição/renomeação e exclusão de pastas de vault, movimentação de assets entre pastas, 6 categorias iniciais (`Risadas`, `Danças`, `Não Acredito`, `Games`, `Filmes`, `Chorando`) e cálculo de espaço em disco por vault e por vídeo individual.
- **downloads:** Telas dedicadas para YouTube, X.com, Reddit, Instagram e TikTok via `yt-dlp`/`youtube-dl` com escolha de nome, formato `.mp4`/`.mp3`, pasta de destino, categoria, trava de 10 minutos e download automático do `yt-dlp.exe`.
- **editor:** Tela **Edit Video** com corte temporal (`start`..`end`) e crop de dimensões (`x`, `y`, `w`, `h`) usando FFmpeg (Desktop/Web) e `MediaMuxer` nativo (Android).
- **split60:** Tela **60 seconds** com corte automático em blocos de 60 segundos em 1 clique para Instagram Reels (limite máximo de 10 minutos).
- **preview:** Preview completo de vídeo em Vault, Downloads, Edit Video e 60 seconds — player inline de frames + player completo no Desktop, HTML5 `<video>` com HTTP Range 206 na Web e `VideoView` nativo no Android.
- **web:** Aplicativo Web full-stack construído com `laravel-rust`, React, Inertia.js e Tailwind CSS v4.
- **mobile:** Aplicativo Android nativo (`memevault-mobile.apk`) com Slint Kit, SQLite local, `VideoView`, seletor de vídeos, `MediaMuxer` local e ponte LAN opcional para o servidor Desktop/Web.
