# Ferramentas de Mídia (`yt-dlp` / `youtube-dl` e `ffmpeg` / `ffprobe`)

## Detecção Automática no Windows 10

O MemeVault resolve automaticamente os executáveis na seguinte ordem de prioridade:

1. Caminho configurado manualmente em **Preferências** (`app_prefs`).
2. Variável de ambiente `PATH`.
3. Mesma pasta do executável do MemeVault.
4. Pastas conhecidas locais:
    - `%LOCALAPPDATA%\MemeVault\bin\` (`yt-dlp.exe`, `youtube-dl.exe`, `ffmpeg.exe`, `ffprobe.exe`)
    - `%LOCALAPPDATA%\Programs\Stuarty-FFmpeg\bin\` (`ffmpeg.exe`, `ffprobe.exe`)
    - `%LOCALAPPDATA%\Programs\Python\*\Scripts\` (`yt-dlp.exe`, `youtube-dl.exe`)

## Instalação em 1 Clique do `yt-dlp.exe`

Tanto no Desktop quanto na Web, caso `yt-dlp`/`youtube-dl` não seja encontrado, há um botão **"Baixar yt-dlp automaticamente"** que baixa o binário oficial `yt-dlp.exe` para `%LOCALAPPDATA%\MemeVault\bin\yt-dlp.exe`.

## Pipeline de Processamento

- **Probe pré-download:** `yt-dlp --dump-json --no-playlist <url>` verifica `duration <= 600.0` segundos antes de baixar.
- **Download `.mp4`:** `-f "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b" --merge-output-format mp4 --ffmpeg-location <dir>`
- **Download `.mp3`:** `-x --audio-format mp3 --audio-quality 0 --ffmpeg-location <dir>`
- **Trim + Crop:** `ffmpeg -y -ss <start> -to <end> -i <input> [-vf crop=w:h:x:y] -c:v libx264 -preset veryfast -crf 22 -c:a aac -movflags +faststart <output>`
- **60 seconds:** divide `[0..60]`, `[60..120]`, ..., `[n*60..duration]` com os mesmos codecs compatíveis com Instagram Reels.
- **Android nativo:** `MemeVaultActivity.java` executa reprodução via `VideoView` + `MediaController`, e trim/cortes de 60 segundos nativos via `MediaExtractor` + `MediaMuxer` (API 26+), além de poder delegar downloads e crops ao servidor Desktop/Web na rede local.
