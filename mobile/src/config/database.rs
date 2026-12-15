use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    database.default = env
        .get::<String>("DB_CONNECTION")
        .unwrap_or_else(|| "sqlite".into());

    let default_url = env
        .get::<String>("DATABASE_URL")
        .unwrap_or_else(|| "sqlite:memevault.sqlite?mode=rwc".into());

    let mut sqlite = ConnectionConfig::new(default_url);
    sqlite.max_connections = 5;

    database.add_connection("sqlite", sqlite).apply_env(env);
    database
}
