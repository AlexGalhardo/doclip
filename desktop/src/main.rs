#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;

use app::services::backend::DesktopBackend;
use app::services::self_update;
use app::services::updater::{self, UpdateCheckResult};
use app::store::resolve_default_db_path;
use app::telemetry::{self, ErrorReport, ProcessTransport, ReportTarget, Reporter};
use app::ui::assets::AppAssets;
use app::ui::login::DesktopRoot;
use gpui_kit::component::Root;
use gpui_kit::{AppContext as _, Bounds, TaskExt as _, WindowBounds, WindowOptions, px, size};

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

    let mut no_auto_upgrade = false;
    let mut mcp_stdio = false;
    let mut db_override: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--no-auto-upgrade" => no_auto_upgrade = true,
            "--mcp" => {
                mcp_stdio = true;
                no_auto_upgrade = true;
            }
            "--db" => {
                if let Some(val) = args.get(i + 1) {
                    db_override = Some(PathBuf::from(val));
                    i += 1;
                }
            }
            other if other.starts_with("--db=") => {
                db_override = Some(PathBuf::from(&other["--db=".len()..]));
            }
            _ => {}
        }
        i += 1;
    }

    let db_path = db_override.clone().unwrap_or_else(resolve_default_db_path);
    let state_dir = telemetry::state_dir_for(&db_path);
    telemetry::install(Reporter::new(
        state_dir.clone(),
        ReportTarget::Desktop,
        Box::new(ProcessTransport),
    ));
    let backend = match DesktopBackend::boot(db_path) {
        Ok(b) => b,
        Err(err) => {
            let report = ErrorReport::new(ReportTarget::Desktop, "database", &err);
            telemetry::store_pending_crash(&state_dir, &report);
            eprintln!("Erro ao inicializar DoClip Desktop: {err}");
            return ExitCode::FAILURE;
        }
    };

    // Loading the preferences applies the "error reports" switch before anything is sent.
    let auto_upgrade = backend.load_prefs().is_ok_and(|prefs| prefs.auto_upgrade);
    telemetry::send_pending_crash();

    if mcp_stdio {
        app::services::mcp::run_stdio_server(backend);
        return ExitCode::SUCCESS;
    }

    self_update::cleanup_in_background();
    std::thread::spawn({
        let backend = backend.clone();
        move || backend.remove_stale_compressions()
    });

    if !no_auto_upgrade
        && auto_upgrade
        && let Ok(UpdateCheckResult::Available(update)) = updater::check_for_update()
        && telemetry::watch(
            "update",
            updater::launch_upgrade(&update, db_override.as_deref()),
        )
        .is_ok()
    {
        return ExitCode::SUCCESS;
    }

    gpui_kit::application()
        .with_assets(AppAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            let monitor = app::services::display::detect_primary_monitor();
            let (win_w, win_h) = app::domain::DisplayProfile::initial_window_size(
                monitor.work_width,
                monitor.work_height,
            );
            let bounds = Bounds::centered(None, size(px(win_w), px(win_h)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(
                    px(app::domain::MIN_WINDOW_WIDTH),
                    px(app::domain::MIN_WINDOW_HEIGHT),
                )),
                ..WindowOptions::default()
            };
            let backend = backend.clone();
            gpui_kit::open_window(options, cx, move |window, cx| {
                window.set_window_title(&format!("DoClip {}", app::VERSION));
                let root_view = cx.new(|cx| DesktopRoot::new(backend, window, cx));
                cx.new(|cx| Root::new(root_view, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });

    // Closing the window mid-update must not leave a partial download behind.
    self_update::cancel_and_wait();
    ExitCode::SUCCESS
}
