use std::path::Path;

use laravel::Application;
use laravel::config::Env;
use laravel::cookie::EncryptCookies;
use laravel::crypt::{Cipher, Encrypter};
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::PreventRequestForgery;
use laravel::inertia;
use laravel::session::StartSession;

use crate::http::guard::RequireSession;
use crate::http::inertia::HandleInertiaRequests;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Configures the DoClip Laravel Rust web application with SQLite, Inertia, and routes.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_middleware(|middleware, _| {
            // The framework only trusts `localhost`, so the address printed at startup got a 400.
            // Refusing every other name also blocks DNS rebinding.
            middleware.trust_hosts(["localhost", "127.0.0.1"]);
            // The `api` group is stateless by default: give it the session and CSRF of `web`.
            // `RequireSession` comes before the forgery check, so an anonymous call gets a 401.
            middleware.api(|api| {
                api.append(EncryptCookies::default())
                    .append(StartSession)
                    .append(RequireSession)
                    .append(PreventRequestForgery::new());
            });
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .health("/up");
        })
}

/// Configures a self-contained SQLite + Inertia Laravel Rust web instance targeting `db_path`.
pub fn configure_for_sqlite(db_url: &str, db_path: &Path) -> ApplicationBuilder {
    let app_key = Encrypter::generate_key(Cipher::Aes256Cbc);
    let db_path_str = db_path.display().to_string();
    let env = Env::from_iter([
        ("APP_NAME", "DoClip"),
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
        ("DOCLIP_DB_PATH", db_path_str.as_str()),
    ]);

    configure().replace_env(env)
}
