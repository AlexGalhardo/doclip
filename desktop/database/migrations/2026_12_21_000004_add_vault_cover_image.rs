use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vaults ADD COLUMN cover_image_path TEXT NOT NULL DEFAULT ''"
    )
    .statement()
    .await?;

    Ok(())
}
