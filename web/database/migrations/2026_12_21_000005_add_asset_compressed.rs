use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE assets ADD COLUMN compressed INTEGER NOT NULL DEFAULT 0"
    )
    .statement()
    .await?;

    Ok(())
}
