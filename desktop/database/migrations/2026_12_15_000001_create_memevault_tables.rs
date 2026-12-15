use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            iterations INTEGER NOT NULL,
            salt TEXT NOT NULL,
            digest TEXT NOT NULL,
            is_admin INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL DEFAULT ''
        )"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            slug TEXT NOT NULL UNIQUE,
            color TEXT NOT NULL DEFAULT '#6366f1',
            sort_order INTEGER NOT NULL DEFAULT 0
        )"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS vaults (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            folder_path TEXT NOT NULL UNIQUE,
            description TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL DEFAULT ''
        )"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS assets (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            vault_id INTEGER NOT NULL REFERENCES vaults(id) ON DELETE CASCADE,
            category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
            title TEXT NOT NULL,
            file_name TEXT NOT NULL,
            file_path TEXT NOT NULL UNIQUE,
            format TEXT NOT NULL DEFAULT 'mp4',
            platform TEXT NOT NULL DEFAULT 'local',
            source_url TEXT NOT NULL DEFAULT '',
            duration_secs REAL NOT NULL DEFAULT 0.0,
            width INTEGER NOT NULL DEFAULT 0,
            height INTEGER NOT NULL DEFAULT 0,
            size_bytes INTEGER NOT NULL DEFAULT 0,
            thumbnail_path TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL DEFAULT ''
        )"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_assets_vault_id ON assets(vault_id)"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_assets_category_id ON assets(category_id)"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS app_prefs (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )"
    )
    .statement()
    .await?;

    Ok(())
}
