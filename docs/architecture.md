# Arquitetura do MemeVault

O **MemeVault** é um monorepo Rust tri-alvo centrado em **Laravel Rust + SQLite**, projetado para organizar, baixar, pré-visualizar e editar vídeos curtos e memes localmente com paridade funcional entre **Desktop Windows**, **Web** e **Mobile Android**.

```mermaid
flowchart LR
    Shared["shared/ (Domínio, Auth PBKDF2, Validação 10min, Split 60s)"]
    Desktop["desktop/ (GPUI Kit + Laravel Rust + SQLite + Player Inline)"]
    Web["web/ (Laravel Rust + React + Inertia + Tailwind v4 + HTTP Range)"]
    Mobile["mobile/ (Slint Kit + Laravel Rust + SQLite + Android VideoView & MediaMuxer)"]
    Tools["yt-dlp / youtube-dl + FFmpeg / FFprobe"]

    Shared --> Desktop
    Shared --> Web
    Shared --> Mobile
    Desktop --> Tools
    Web --> Tools
    Mobile -. "Ponte LAN opcional" .-> Web
```

## Responsabilidade de cada módulo

- **`shared/`**: tipos de domínio (`Category`, `VaultFolder`, `MediaAsset`, `MediaPlatform`, `DownloadFormat`, `TrimRange`, `CropRect`, `SplitSegment`), autenticação PBKDF2 (`alex`/`alex123`), cálculo de segmentos de 60 segundos, formatação de tamanho em disco e validação de URLs por plataforma.
- **`desktop/`**: executável nativo Windows (`gpui-kit` + `laravel-rust` + SQLite). Inclui player de frames inline via FFmpeg, abertura em player completo/navegador, gerenciador de pastas reais do PC, download automático de `yt-dlp.exe` e servidor HTTP LAN opcional para o app Android.
- **`web/`**: servidor `laravel-rust` com Inertia.js, React, TypeScript e Tailwind CSS v4 (compilado com Vite + Bun). Oferece streaming HTTP `206 Partial Content` (`/media/{id}`) para preview completo de vídeos e áudios em HTML5 `<video>`/`<audio>`, upload de arquivos, editor visual com caixa de crop e corte em 60 segundos.
- **`mobile/`**: APK Android nativo (`slint` + `slint-kit` + `laravel-rust` + SQLite + `cargo apk2`). Inclui `MemeVaultActivity.java` com `VideoView` nativo em modal fullscreen para assistir vídeos completos com áudio, seletor de vídeos da galeria (`ACTION_OPEN_DOCUMENT`), trim e corte de 60 segundos nativos via `MediaExtractor`/`MediaMuxer`, recebimento de links via Compartilhar (`ACTION_SEND`) e ponte LAN opcional para o servidor PC.
