use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use app::store;
use app::telemetry::{self, ErrorReport, ProcessTransport, ReportTarget, Reporter};
use laravel::testing::MakesConsoleRequests as _;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!(
            "{} v{} ({})",
            app::BUILD_TAG,
            app::VERSION,
            app::BUILD_DISPLAY
        );
        return ExitCode::SUCCESS;
    }

    let mut host = std::env::var("DOCLIP_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let mut port: u16 = std::env::var("DOCLIP_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);
    let mut db_override: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" => {
                if let Some(v) = args.get(i + 1) {
                    host = v.clone();
                    i += 1;
                }
            }
            "--port" => {
                if let Some(v) = args.get(i + 1)
                    && let Ok(p) = v.parse::<u16>()
                {
                    port = p;
                    i += 1;
                }
            }
            "--db" => {
                if let Some(v) = args.get(i + 1) {
                    db_override = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let db_path = db_override.unwrap_or_else(store::resolve_default_db_path);
    if let Some(parent) = db_path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }

    let state_dir = telemetry::state_dir_for(&db_path);
    telemetry::install(Reporter::new(
        state_dir.clone(),
        ReportTarget::Web,
        Box::new(ProcessTransport),
    ));
    let db_url = store::sqlite_url_for_path(&db_path);
    let default_vault_root = store::resolve_default_vault_root(&db_path);
    let application = app::app::configure_for_sqlite(&db_url, &db_path).create();

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("Erro ao iniciar runtime Tokio: {err}");
            return ExitCode::FAILURE;
        }
    };

    let result = rt.block_on(async move {
        application.boot().await?;
        let migrate = application.command("migrate --force").await;
        if migrate.exit_code() != 0 {
            return Err(laravel::Error::msg(format!(
                "Migrações SQLite falharam: {}",
                migrate.error_output()
            )));
        }
        application
            .scope(async || {
                store::configure_sqlite_pragmas().await?;
                store::ensure_seeded(&default_vault_root).await?;
                // Loading the preferences applies the "error reports" switch.
                store::load_prefs().await?;
                Ok::<(), laravel::Error>(())
            })
            .await?;
        telemetry::send_pending_crash();

        // An unusable host is an error, never a silent fallback to every interface.
        let listener = tokio::net::TcpListener::bind((host.as_str(), port)).await?;
        let local = listener.local_addr()?;
        let url = if local.ip().is_unspecified() {
            SocketAddr::from(([127, 0, 0, 1], local.port()))
        } else {
            local
        };
        println!("DoClip Web ({}) ativo em http://{url}", app::BUILD_TAG);
        if !local.ip().is_loopback() {
            println!(
                "Atenção: escutando em {local}. A rede alcança o servidor, mas navegadores só são aceitos por localhost/127.0.0.1."
            );
        }
        println!("Banco SQLite: {}", db_path.display());
        println!("Login inicial: alex / alex123");

        // The peer address decides what only this computer may do.
        let router = application.into_router();
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await?;
        Ok::<(), laravel::Error>(())
    });

    if let Err(err) = result {
        let report = ErrorReport::new(ReportTarget::Web, "startup", &err.to_string());
        telemetry::store_pending_crash(&state_dir, &report);
        eprintln!("Erro no servidor DoClip Web: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
