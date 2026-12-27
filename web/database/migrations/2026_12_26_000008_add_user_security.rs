use laravel::db::{self, Transaction};

/// One row per account that has signed in or changed something. A missing row means all zeros.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS user_security (
            user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
            session_version INTEGER NOT NULL DEFAULT 0,
            last_totp_step INTEGER NOT NULL DEFAULT 0,
            failed_attempts INTEGER NOT NULL DEFAULT 0,
            retry_after INTEGER NOT NULL DEFAULT 0
        )"
    )
    .statement()
    .await?;

    Ok(())
}
