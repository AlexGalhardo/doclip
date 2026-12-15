#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;

use app::services::backend::DesktopBackend;
use app::store::resolve_default_db_path;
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

    let mut db_override: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--db"
            && let Some(val) = args.get(i + 1)
        {
            db_override = Some(PathBuf::from(val));
            i += 1;
        }
        i += 1;
    }

    let db_path = db_override.unwrap_or_else(resolve_default_db_path);
    let backend = match DesktopBackend::boot(db_path) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("Erro ao inicializar MemeVault Desktop: {err}");
            return ExitCode::FAILURE;
        }
    };

    gpui_kit::application()
        .with_assets(AppAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            let bounds = Bounds::centered(None, size(px(1360.), px(860.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..WindowOptions::default()
            };
            let backend = backend.clone();
            gpui_kit::open_window(options, cx, move |window, cx| {
                window.set_window_title(&format!("MemeVault · {}", app::BUILD_DISPLAY));
                let root_view = cx.new(|cx| DesktopRoot::new(backend, window, cx));
                cx.new(|cx| Root::new(root_view, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });

    ExitCode::SUCCESS
}
