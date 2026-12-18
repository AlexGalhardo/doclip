use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE activity_history ADD COLUMN source_url TEXT NOT NULL DEFAULT ''"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "ALTER TABLE activity_history ADD COLUMN asset_id INTEGER"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "ALTER TABLE activity_history ADD COLUMN file_path TEXT NOT NULL DEFAULT ''"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_activity_history_asset_id ON activity_history(asset_id)"
    )
    .statement()
    .await?;

    Ok(())
}
