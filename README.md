# MemeVault

Hub pessoal multiplataforma para baixar, organizar, visualizar e editar vídeos curtos e memes (YouTube Shorts, X.com, Reddit, Instagram Reels e TikTok) em pastas locais organizadas para edição e compartilhamento em redes sociais, Reels, Stories, Shorts, WhatsApp e Telegram.

Construído em **Rust** sobre **Laravel Rust + SQLite**, sincronizado em **3 plataformas** com o mesmo carimbo de versão (`MEMEVAULT_BUILD_STAMP`):

- **`desktop/`** — Aplicativo nativo Windows 10 (Rust + GPUI Kit + Laravel Rust + SQLite + player de vídeo inline + servidor LAN opcional).
- **`web/`** — Aplicativo Web full-stack (Laravel Rust + React + Inertia.js + Tailwind CSS v4 + SQLite + streaming HTTP Range 206).
- **`mobile/`** — Aplicativo nativo Android (Rust + Slint + Slint Kit + Laravel Rust + SQLite + `VideoView` nativo + `MediaMuxer` trim/60s + ponte LAN opcional para PC, empacotado via `cargo apk2`).

---

## Estrutura do Repositório

```text
meme-vault/
├── shared/                  # Domínio compartilhado, auth PBKDF2 e utilitários puros em Rust
├── desktop/                 # App Windows (Rust + GPUI Kit + Laravel Rust + SQLite)
├── web/                     # App Web (Laravel Rust + React + Inertia.js + Tailwind CSS v4)
├── mobile/                  # App Android (Rust + Slint Kit + Laravel Rust + SQLite + JNI)
├── docs/                    # Documentação técnica para humanos e agentes de IA
├── .agents/                 # Regras (.agents/rules/), skills (.agents/skills/) e workflows
├── .githooks/               # Hooks Git versionados (pre-commit e pre-push)
├── .editorconfig            # Formatação padrão: 1 tab = 4 espaços
├── build-all-release.bat    # Build sincronizado (Web + Desktop + Mobile) com --publish
├── CHANGELOG.md             # Histórico de versões (Keep a Changelog + SemVer)
├── STATUS.md                # Estado atual do projeto (horário de Brasília)
├── AGENTS.md                # Guia canônico para agentes de IA
├── CLAUDE.md                # Diretrizes para Claude Code
├── GEMINI.md                # Diretrizes para Antigravity / Gemini
└── README.md                # Este arquivo
```

---

## Principais Funcionalidades

- **Login local seguro (PBKDF2-HMAC-SHA256):** usuário padrão já semeado no banco inicial — **`alex`** / senha **`alex123`** (pode ser desativado em builds de recuperação com `AUTH_ENABLED=false`).
- **6 Categorias iniciais:** `Risadas`, `Danças`, `Não Acredito`, `Games`, `Filmes`, `Chorando` (classificação individual por asset e filtro rápido).
- **8 Seções principais na Sidebar:**
    1. **Vault:** gerenciamento completo de pastas (criar, editar/renomear, excluir, vincular pasta local, escanear arquivos), mover vídeos/áudios entre pastas, trocar categoria, ver espaço ocupado em disco por cada vault e por cada arquivo individual, e assistir ao preview completo do vídeo.
    2. **YouTube:** download de vídeos e YouTube Shorts em `.mp4` ou `.mp3`, escolha do nome do arquivo, pasta de destino e categoria, com preview completo.
    3. **X.com:** download de vídeos do X/Twitter em `.mp4` ou `.mp3` com nome, vault, categoria e preview.
    4. **Reddit:** download de vídeos do Reddit em `.mp4` ou `.mp3` com nome, vault, categoria e preview.
    5. **Instagram:** download de Instagram Reels em `.mp4` ou `.mp3` com nome, vault, categoria e preview.
    6. **TikTok:** download de vídeos curtos do TikTok em `.mp4` ou `.mp3` com nome, vault, categoria e preview.
    7. **Edit Video:** escolher vídeo do Vault ou fazer upload local, visualizar o vídeo completo, cortar de `início` até `fim` (`MM:SS` ou segundos) e aplicar crop de dimensões (`x, y, largura, altura`) com presets (9:16, 1:1, 16:9).
    8. **60 seconds:** escolher vídeo do Vault ou fazer upload (> 1 min e <= 10 min) e, com **1 único botão**, gerar automaticamente todos os cortes de 60 segundos prontos para Instagram Reels (ex.: 2m25s → 3 vídeos: 60s, 60s e 25s) salvos na pasta escolhida.
- **Limite de 10 minutos (`600s`):** validação automática antes de baixar, importar, editar ou dividir vídeos.
- **Motor de mídia:** suporte nativo a `yt-dlp` / `youtube-dl` (com botão para baixar `yt-dlp.exe` automaticamente no Windows) e `ffmpeg` / `ffprobe` com autodetecção no PC.

---

## Como Compilar e Testar

### 1. Ativar Git Hooks
```powershell
git config core.hooksPath .githooks
```

### 2. Executar testes (sequencial no Windows, `-j 1`)
```powershell
# Desktop
cd desktop
cargo test -j 1

# Web (frontend + backend)
cd ..\web
bun install
bun run build
cargo test -j 1

# Mobile (host tests)
cd ..\mobile
cargo test -j 1
```

### 3. Executar a versão Web localmente
```powershell
cd web
bun run build
cargo run -- serve
# Acesse http://127.0.0.1:8080 (login: alex / alex123)
```

### 4. Build sincronizado e publicação no GitHub Releases
```powershell
# Gera memevault-desktop_<STAMP>.exe, memevault-web_<STAMP>.exe e memevault-mobile_<STAMP>.apk
.\build-all-release.bat

# Compila os 3 alvos e publica no GitHub Releases
.\build-all-release.bat --publish
```

---

## Documentação Adicional

- [docs/architecture.md](docs/architecture.md)
- [docs/database-schema.md](docs/database-schema.md)
- [docs/domain-memevault.md](docs/domain-memevault.md)
- [docs/media-tools.md](docs/media-tools.md)
- [docs/release-workflow.md](docs/release-workflow.md)
- [docs/testing-and-debugging.md](docs/testing-and-debugging.md)
