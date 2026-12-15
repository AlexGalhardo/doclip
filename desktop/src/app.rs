use std::path::Path;

use laravel::Application;
use laravel::config::Env;
use laravel::crypt::{Cipher, Encrypter};
use laravel::foundation::ApplicationBuilder;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Configures the MemeVault Desktop Laravel Rust application with SQLite migrations.
pub fn configure() -> ApplicationBuilder {
    Application::configure().with_migrations(migrations())
}

/// Configures a self-contained offline SQLite Laravel Rust instance targeting `db_path`.
pub fn configure_for_sqlite(db_url: &str, db_path: &Path) -> ApplicationBuilder {
    let app_key = Encrypter::generate_key(Cipher::Aes256Cbc);
    let db_path_str = db_path.display().to_string();
    let env = Env::from_iter([
        ("APP_NAME", "MemeVault"),
        ("APP_ENV", "production"),
        ("APP_DEBUG", "false"),
        ("APP_KEY", app_key.as_str()),
        ("DB_CONNECTION", "sqlite"),
        ("DATABASE_URL", db_url),
        ("CACHE_STORE", "memory"),
        ("SESSION_DRIVER", "memory"),
        ("QUEUE_CONNECTION", "sync"),
        ("BROADCAST_CONNECTION", "discard"),
        ("MAIL_MAILER", "log"),
        ("LOG_CHANNEL", "stderr"),
        ("LOG_LEVEL", "warn"),
        ("MEMEVAULT_DB_PATH", db_path_str.as_str()),
    ]);

    configure().replace_env(env)
}
