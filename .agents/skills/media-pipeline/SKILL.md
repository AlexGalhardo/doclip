---
name: media-pipeline
description: Guia operacional para integracao com yt-dlp/youtube-dl, ffmpeg/ffprobe, limite de 10 minutos, crop/trim e cortes automaticos de 60 segundos.
---

# Skill: Pipeline de Midia (yt-dlp / youtube-dl + FFmpeg)

1. **Resolucao de binarios:**
    - `yt-dlp` / `youtube-dl`: preferencia do usuario -> `PATH` -> pasta do executavel -> `%LOCALAPPDATA%\MemeVault\bin\yt-dlp.exe`.
    - `ffmpeg` / `ffprobe`: preferencia do usuario -> `PATH` -> pasta do executavel -> `%LOCALAPPDATA%\Programs\Stuarty-FFmpeg\bin` -> `%LOCALAPPDATA%\MemeVault\bin`.
2. **Validacao obrigatoria de duracao (`MAX_DURATION_SECS = 600.0`):**
    - Antes de baixar: execute `--dump-json --no-playlist` e bloqueie se `duration > 600.0`.
    - Antes de importar/editar/cortar 60s: execute `ffprobe` e bloqueie se `duration > 600.0`.
3. **Downloads (`.mp4` e `.mp3`):**
    - `.mp4`: mescla melhor video/audio MP4 com `--merge-output-format mp4`.
    - `.mp3`: extrai audio com `-x --audio-format mp3 --audio-quality 0`.
4. **Edit Video (Trim + Crop) e 60 seconds:**
    - Sempre codificar saida com `libx264`, `aac`, `-movflags +faststart` para garantir seek instantaneo em HTML5, Desktop e Android `VideoView`.
    - Gerar thumbnail JPEG via `ffmpeg -ss <t> -frames:v 1` e atualizar `size_bytes` no SQLite.
