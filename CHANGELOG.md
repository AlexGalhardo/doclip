# Changelog

Todas as alterações relevantes do **MemeVault** são documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e este projeto segue [Versionamento Semântico (SemVer)](https://semver.org/lang/pt-BR/).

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
