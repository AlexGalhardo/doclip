//! Complete `doclip` command-line interface shared by `doclip` (console binary) and
//! `doclip-desktop` (when invoked with CLI arguments).

pub mod args;
mod download;
mod library;
mod media_ops;

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value, json};

use crate::cli::args::{Command, GlobalOpts, help_text, parse_args};
use crate::domain::{MediaPlatform, SiteCategory};
use crate::services::backend::DesktopBackend;
use crate::store::resolve_usable_db_path;
use crate::telemetry::{self, ProcessTransport, ReportTarget, Reporter};

/// Exit code `2` signals bad CLI usage / invalid arguments (matching POSIX & Downbit).
pub const EXIT_USAGE: u8 = 2;

/// Entry point invoked by `src/bin/doclip.rs`.
pub fn run_from_env() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    run_from_args(&raw)
}

/// Executes a CLI invocation against `raw` arguments (excluding `argv[0]`).
pub fn run_from_args(raw: &[String]) -> ExitCode {
    let parsed = match parse_args(raw) {
        Ok(p) => p,
        Err(msg) => {
            if raw.iter().any(|a| a == "--json") {
                println!("{}", json!({ "event": "error", "error": msg, "code": 2 }));
            } else {
                eprintln!("error: {msg}");
            }
            return ExitCode::from(EXIT_USAGE);
        }
    };

    // Commands that do not need SQLite
    match &parsed.command {
        Command::Help(topic) => {
            print!("{}", help_text(topic.as_deref()));
            return ExitCode::SUCCESS;
        }
        Command::Version => {
            if parsed.global.json {
                println!(
                    "{}",
                    json!({
                        "version": crate::VERSION,
                        "build_tag": crate::BUILD_TAG,
                        "build": crate::BUILD_DISPLAY,
                    })
                );
            } else {
                println!(
                    "{} v{} ({})",
                    crate::BUILD_TAG,
                    crate::VERSION,
                    crate::BUILD_DISPLAY
                );
            }
            return ExitCode::SUCCESS;
        }
        Command::Sites => {
            print_sites(&parsed.global);
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    let backend = match boot_backend(parsed.global.db.as_ref()) {
        Ok(b) => b,
        Err(err) => return emit_error(&parsed.global, &err),
    };

    let result = match parsed.command {
        Command::Help(_) | Command::Version | Command::Sites => Ok(()),
        Command::Tools { install_ytdlp } => {
            library::cmd_tools(&backend, &parsed.global, install_ytdlp)
        }
        Command::Stats => library::cmd_stats(&backend, &parsed.global),
        Command::Info { target, cookies } => {
            download::cmd_info(&backend, &parsed.global, &target, &cookies)
        }
        Command::Formats { url, cookies } => {
            download::cmd_formats(&backend, &parsed.global, &url, &cookies)
        }
        Command::Get(args) => download::cmd_get(&backend, &parsed.global, *args),
        Command::BatchList { url } => download::cmd_batch_list(&backend, &parsed.global, &url),
        Command::BatchGet(args) => download::cmd_batch_get(&backend, &parsed.global, args),
        Command::Edit(args) => media_ops::cmd_edit(&backend, &parsed.global, args),
        Command::Split60(args) => media_ops::cmd_split60(&backend, &parsed.global, args),
        Command::Audio(args) => media_ops::cmd_audio(&backend, &parsed.global, args),
        Command::Gif(args) => media_ops::cmd_gif(&backend, &parsed.global, args),
        Command::Compress { playlist } => {
            media_ops::cmd_compress(&backend, &parsed.global, playlist.as_deref())
        }
        Command::Import(args) => media_ops::cmd_import(&backend, &parsed.global, args),
        Command::List(args) => library::cmd_list(&backend, &parsed.global, &args),
        Command::Asset(cmd) => library::cmd_asset(&backend, &parsed.global, cmd),
        Command::Playlist(cmd) => library::cmd_playlist(&backend, &parsed.global, cmd),
        Command::Category(cmd) => library::cmd_category(&backend, &parsed.global, cmd),
        Command::History(args) => library::cmd_history(&backend, &parsed.global, args),
        Command::Settings { key, value } => {
            library::cmd_settings(&backend, &parsed.global, key.as_deref(), value.as_deref())
        }
        Command::Mcp => {
            crate::services::mcp::run_stdio_server(backend);
            Ok(())
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => emit_error(&parsed.global, &err),
    }
}

fn boot_backend(db_override: Option<&PathBuf>) -> Result<DesktopBackend, String> {
    let db_path = match db_override {
        Some(path) => path.clone(),
        None => resolve_usable_db_path()?,
    };
    let state_dir = telemetry::state_dir_for(&db_path);
    telemetry::install(Reporter::new(
        state_dir,
        ReportTarget::Desktop,
        Box::new(ProcessTransport),
    ));
    let backend = DesktopBackend::boot(db_path)?;
    let _ = backend.load_prefs();
    Ok(backend)
}

pub(crate) fn emit_error(global: &GlobalOpts, message: &str) -> ExitCode {
    if global.json {
        println!(
            "{}",
            json!({ "event": "error", "error": message, "code": 1 })
        );
    } else {
        eprintln!("error: {message}");
    }
    ExitCode::FAILURE
}

pub(crate) fn print_json(value: &Value) {
    match serde_json::to_string_pretty(value) {
        Ok(s) => println!("{s}"),
        Err(_) => println!("{value}"),
    }
}

pub(crate) fn print_ndjson(value: &Value) {
    println!("{value}");
}

/// Resolves a playlist/vault argument by numeric ID or exact/case-insensitive name (`games`, `artist/album`).
pub(crate) fn resolve_vault_id(backend: &DesktopBackend, spec: &str) -> Result<i64, String> {
    let snap = backend.load_snapshot()?;
    let trimmed = spec.trim();
    if let Ok(id) = trimmed.parse::<i64>()
        && snap.vaults.iter().any(|v| v.id == id)
    {
        return Ok(id);
    }
    if let Some(v) = snap
        .vaults
        .iter()
        .find(|v| v.name.eq_ignore_ascii_case(trimmed))
    {
        return Ok(v.id);
    }
    Err(format!(
        "Playlist '{trimmed}' not found. Run 'doclip playlist list' to see available playlists."
    ))
}

/// Resolves the default playlist (`outros` if present, otherwise first playlist).
pub(crate) fn resolve_default_vault_id(backend: &DesktopBackend) -> Result<i64, String> {
    let snap = backend.load_snapshot()?;
    if let Some(v) = snap.vaults.iter().find(|v| v.name == "outros") {
        return Ok(v.id);
    }
    snap.vaults.first().map(|v| v.id).ok_or_else(|| {
        "No playlists exist yet. Create one with 'doclip playlist create <name>'.".into()
    })
}

/// Resolves a category argument by numeric ID or case-insensitive name (`GAMES`).
pub(crate) fn resolve_category_id(backend: &DesktopBackend, spec: &str) -> Result<i64, String> {
    let snap = backend.load_snapshot()?;
    let trimmed = spec.trim();
    if let Ok(id) = trimmed.parse::<i64>()
        && snap.categories.iter().any(|c| c.id == id)
    {
        return Ok(id);
    }
    if let Some(c) = snap
        .categories
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(trimmed))
    {
        return Ok(c.id);
    }
    Err(format!(
        "Category '{trimmed}' not found. Run 'doclip category list' to see available categories."
    ))
}

fn print_sites(global: &GlobalOpts) {
    let sites = MediaPlatform::all_remote_platforms();
    if global.json {
        let rows: Vec<Value> = sites
            .iter()
            .map(|p| {
                json!({
                    "slug": p.as_str(),
                    "name": p.display_name(),
                    "category": p.site_category().map(SiteCategory::label).unwrap_or("Other"),
                    "example": p.url_placeholder(),
                })
            })
            .collect();
        print_json(&json!({
            "named_sites_count": MediaPlatform::supported_sites().len(),
            "total_remote_targets": sites.len(),
            "sites": rows,
        }));
        return;
    }

    println!(
        "DoClip Supported Sites ({} named sites + HLS/DASH streams + any public video webpage)\n",
        MediaPlatform::supported_sites().len()
    );
    for cat in [
        SiteCategory::Video,
        SiteCategory::Social,
        SiteCategory::Audio,
        SiteCategory::Stream,
    ] {
        println!("[{}]", cat.label());
        for site in sites.iter().filter(|s| s.site_category() == Some(cat)) {
            println!(
                "  {:<18} {:<18} {}",
                site.display_name(),
                site.as_str(),
                site.url_placeholder()
            );
        }
        println!();
    }
}
