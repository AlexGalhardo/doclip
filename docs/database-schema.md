# Esquema do Banco de Dados (SQLite)

Todas as plataformas compartilham exatamente a mesma migração SQLite via `laravel-rust` (`2026_12_15_000001_create_memevault_tables.rs`), com `PRAGMA journal_mode = WAL` e `PRAGMA foreign_keys = ON`.

## Tabelas

### `users`
Armazena contas locais com hash PBKDF2-HMAC-SHA256 (100.000 iterações, salt aleatório de 16 bytes, digest de 32 bytes).
- **Seed inicial obrigatório:** `username = "alex"`, senha `"alex123"`.

### `categories`
Classificação individual de cada asset.
- **Seed inicial obrigatório (6 categorias):**
    1. `Risadas` (`risadas`)
    2. `Danças` (`dancas`)
    3. `Não Acredito` (`nao-acredito`)
    4. `Games` (`games`)
    5. `Filmes` (`filmes`)
    6. `Chorando` (`chorando`)

### `vaults`
Pastas gerenciadas pelo usuário (`id`, `name`, `folder_path`, `description`, `created_at`, `updated_at`).
- Cada vault aponta para um diretório real no sistema de arquivos.
- O espaço ocupado em disco (`size_bytes`) é calculado dinamicamente somando os arquivos do vault.

### `assets`
Vídeos `.mp4` e áudios `.mp3` salvos nos vaults (`id`, `vault_id`, `category_id`, `title`, `file_name`, `file_path`, `format`, `platform`, `source_url`, `duration_secs`, `width`, `height`, `size_bytes`, `thumbnail_path`, `created_at`, `updated_at`).

### `app_prefs`
Preferências persistidas chave-valor (`theme`, `side_min`, `yt_dlp_path`, `ffmpeg_path`, `ffprobe_path`, `default_vault_root`, `server_url`).
