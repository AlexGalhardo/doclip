//! CLI handlers for `list`, `asset`, `playlist`, `category`, `history`, `settings`, `stats`, `tools`.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::archive_export;
use crate::cli::args::{AssetCmd, CategoryCmd, GlobalOpts, HistoryArgs, ListArgs, PlaylistCmd};
use crate::cli::{print_json, resolve_category_id, resolve_vault_id};
use crate::domain::{
    AccentColor, format_bytes, format_duration, normalize_auto_logout_mins, normalize_zoom_pct,
    vault_scope_ids,
};
use crate::history_export;
use crate::media;
use crate::services::backend::DesktopBackend;
use crate::store::VaultDeleteMode;

pub(crate) fn cmd_list(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: &ListArgs,
) -> Result<(), String> {
    let snap = backend.load_snapshot()?;
    let scope_vaults = match args.playlist.as_deref() {
        Some(spec) => {
            let vid = resolve_vault_id(backend, spec)?;
            Some(vault_scope_ids(&snap.vaults, vid))
        }
        None => None,
    };
    let cat_id = args
        .category
        .as_deref()
        .map(|spec| resolve_category_id(backend, spec))
        .transpose()?;
    let q = args.query.as_deref().map(|s| s.trim().to_ascii_lowercase());

    let matched: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| {
            scope_vaults
                .as_ref()
                .is_none_or(|ids| ids.contains(&a.vault_id))
                && cat_id.is_none_or(|cid| a.category_id == Some(cid))
                && args
                    .format
                    .is_none_or(|f| a.format.eq_ignore_ascii_case(f.extension()))
                && args.compressed.is_none_or(|c| a.compressed == c)
                && q.as_deref().is_none_or(|needle| {
                    a.title.to_ascii_lowercase().contains(needle)
                        || a.file_name.to_ascii_lowercase().contains(needle)
                        || a.category_name.to_ascii_lowercase().contains(needle)
                        || a.vault_name.to_ascii_lowercase().contains(needle)
                })
        })
        .collect();

    if global.json {
        print_json(&json!({
            "count": matched.len(),
            "assets": matched,
        }));
    } else if global.quiet {
        for a in matched {
            println!("{}", a.file_path);
        }
    } else if matched.is_empty() {
        println!("No clips matched.");
    } else {
        println!(
            "{:<6} {:<8} {:<10} {:<10} {:<20} TITLE",
            "ID", "FORMAT", "DURATION", "SIZE", "PLAYLIST"
        );
        for a in matched {
            println!(
                "{:<6} {:<8} {:<10} {:<10} {:<20} {}",
                a.id,
                a.format.to_ascii_uppercase(),
                format_duration(a.duration_secs),
                format_bytes(a.size_bytes),
                a.vault_name,
                a.title
            );
        }
    }
    Ok(())
}

pub(crate) fn cmd_asset(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    cmd: AssetCmd,
) -> Result<(), String> {
    match cmd {
        AssetCmd::Show { id } => {
            let asset = backend.find_asset(id)?;
            let subtitles = media::list_clip_subtitles(std::path::Path::new(&asset.file_path));
            if global.json {
                print_json(&json!({ "asset": asset, "subtitles": subtitles }));
            } else {
                println!("ID       : {}", asset.id);
                println!("Title    : {}", asset.title);
                println!("File     : {}", asset.file_name);
                println!("Path     : {}", asset.file_path);
                println!("Playlist : {} (#{})", asset.vault_name, asset.vault_id);
                if !asset.category_name.is_empty() {
                    println!("Category : {}", asset.category_name);
                }
                println!(
                    "Media    : {} · {} · {}x{} · {}",
                    asset.format.to_ascii_uppercase(),
                    format_duration(asset.duration_secs),
                    asset.width,
                    asset.height,
                    format_bytes(asset.size_bytes)
                );
                if !asset.source_url.is_empty() {
                    println!("URL      : {}", asset.source_url);
                }
                if !subtitles.is_empty() {
                    println!("Subtitles: {}", subtitles.len());
                }
            }
            Ok(())
        }
        AssetCmd::Rename { id, new_name } => {
            let current = backend.find_asset(id)?;
            backend.edit_asset_full(id, &new_name, Some(&new_name), current.category_id, None)?;
            let updated = backend.find_asset(id)?;
            if global.json {
                print_json(&json!({ "asset": updated }));
            } else if global.quiet {
                println!("{}", updated.file_path);
            } else {
                println!(
                    "Renamed #{} -> '{}' ({})",
                    updated.id, updated.title, updated.file_path
                );
            }
            Ok(())
        }
        AssetCmd::Move {
            id,
            playlist,
            category,
        } => {
            let current = backend.find_asset(id)?;
            let target_vault = playlist
                .as_deref()
                .map(|spec| resolve_vault_id(backend, spec))
                .transpose()?;
            let target_cat = match category {
                None => current.category_id,
                Some(None) => None,
                Some(Some(spec)) => Some(resolve_category_id(backend, &spec)?),
            };
            backend.edit_asset_full(id, &current.title, None, target_cat, target_vault)?;
            let updated = backend.find_asset(id)?;
            if global.json {
                print_json(&json!({ "asset": updated }));
            } else if global.quiet {
                println!("{}", updated.file_path);
            } else {
                println!(
                    "Moved #{} '{}' -> playlist '{}' ({})",
                    updated.id, updated.title, updated.vault_name, updated.file_path
                );
            }
            Ok(())
        }
        AssetCmd::Delete { id, yes } => {
            if !yes {
                return Err("Refusing to delete asset without --yes.".into());
            }
            backend.delete_asset(id)?;
            if global.json {
                print_json(&json!({ "deleted": true, "asset_id": id }));
            } else if !global.quiet {
                println!("Deleted asset #{id}.");
            }
            Ok(())
        }
    }
}

pub(crate) fn cmd_playlist(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    cmd: PlaylistCmd,
) -> Result<(), String> {
    match cmd {
        PlaylistCmd::List => {
            let snap = backend.load_snapshot()?;
            if global.json {
                print_json(&json!({ "count": snap.vaults.len(), "playlists": snap.vaults }));
            } else {
                println!(
                    "{:<6} {:<30} {:<8} {:<12} PATH",
                    "ID", "NAME", "CLIPS", "SIZE"
                );
                for v in &snap.vaults {
                    println!(
                        "{:<6} {:<30} {:<8} {:<12} {}",
                        v.id,
                        v.name,
                        v.asset_count,
                        format_bytes(v.size_bytes),
                        v.folder_path
                    );
                }
            }
            Ok(())
        }
        PlaylistCmd::Create {
            name,
            parent,
            description,
        } => {
            let parent_id = parent
                .as_deref()
                .map(|spec| resolve_vault_id(backend, spec))
                .transpose()?;
            let created = backend.create_vault_in_parent(
                &name,
                parent_id,
                description.as_deref().unwrap_or(""),
            )?;
            if global.json {
                print_json(&json!({ "playlist": created }));
            } else if global.quiet {
                println!("{}", created.folder_path);
            } else {
                println!(
                    "Created playlist #{} '{}' -> {}",
                    created.id, created.name, created.folder_path
                );
            }
            Ok(())
        }
        PlaylistCmd::Rename {
            target,
            new_name,
            description,
        } => {
            let id = resolve_vault_id(backend, &target)?;
            let current = backend
                .load_snapshot()?
                .vaults
                .into_iter()
                .find(|v| v.id == id)
                .ok_or_else(|| format!("Playlist #{id} not found."))?;
            let desc = description.as_deref().unwrap_or(&current.description);
            backend.update_vault(id, &new_name, None, desc)?;
            let updated = backend
                .load_snapshot()?
                .vaults
                .into_iter()
                .find(|v| v.id == id);
            if global.json {
                print_json(&json!({ "playlist": updated }));
            } else if !global.quiet {
                let final_name = updated
                    .as_ref()
                    .map_or(new_name.as_str(), |v| v.name.as_str());
                println!("Renamed playlist #{id} -> '{final_name}'");
            }
            Ok(())
        }
        PlaylistCmd::MoveAll { source, target } => {
            let src = resolve_vault_id(backend, &source)?;
            let dst = resolve_vault_id(backend, &target)?;
            let moved = backend.move_all_assets_between_vaults(src, dst)?;
            if global.json {
                print_json(
                    &json!({ "moved": moved, "source_vault_id": src, "target_vault_id": dst }),
                );
            } else if !global.quiet {
                println!("Moved {moved} clips from playlist #{src} to #{dst}.");
            }
            Ok(())
        }
        PlaylistCmd::Cover {
            target,
            image,
            clear,
        } => {
            let id = resolve_vault_id(backend, &target)?;
            if clear {
                backend.clear_vault_cover(id)?;
                if global.json {
                    print_json(&json!({ "cleared": true, "vault_id": id }));
                } else if !global.quiet {
                    println!("Cleared cover for playlist #{id}.");
                }
            } else if let Some(img) = image {
                let (updated, info) = backend.set_vault_cover_from_file(id, &img)?;
                if global.json {
                    print_json(&json!({ "playlist": updated, "cover": info }));
                } else if !global.quiet {
                    println!(
                        "Updated cover for playlist #{} '{}'.",
                        updated.id, updated.name
                    );
                }
            }
            Ok(())
        }
        PlaylistCmd::Export {
            target,
            format,
            output,
        } => {
            let id = resolve_vault_id(backend, &target)?;
            let snap = backend.load_snapshot()?;
            let vault = snap
                .vaults
                .iter()
                .find(|v| v.id == id)
                .ok_or_else(|| format!("Playlist #{id} not found."))?;
            let dest =
                output.unwrap_or_else(|| PathBuf::from(format.default_filename(&vault.name)));
            let summary = archive_export::export_vault_archive(
                id,
                &snap.vaults,
                &snap.assets,
                format,
                &dest,
            )?;
            if global.json {
                print_json(&json!(summary));
            } else if global.quiet {
                println!("{}", summary.archive_path);
            } else {
                println!(
                    "Exported '{}' ({} playlists, {} clips, {} files, {}) -> {}",
                    summary.root_name,
                    summary.vault_count,
                    summary.asset_count,
                    summary.file_count,
                    format_bytes(summary.total_bytes),
                    summary.archive_path
                );
            }
            Ok(())
        }
        PlaylistCmd::Delete {
            target,
            transfer_to,
            remove_files,
            yes,
        } => {
            if !yes {
                return Err("Refusing to delete playlist without --yes.".into());
            }
            let id = resolve_vault_id(backend, &target)?;
            let dst = transfer_to
                .as_deref()
                .map(|spec| resolve_vault_id(backend, spec))
                .transpose()?;
            let mode = if remove_files {
                VaultDeleteMode::AlsoRemoveDiskFiles
            } else {
                VaultDeleteMode::DatabaseOnly
            };
            let moved = backend.delete_vault_with_transfer(id, dst, mode)?;
            if global.json {
                print_json(&json!({ "deleted": true, "vault_id": id, "transferred": moved }));
            } else if !global.quiet {
                println!("Deleted playlist #{id} (transferred {moved} clips).");
            }
            Ok(())
        }
    }
}

pub(crate) fn cmd_category(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    cmd: CategoryCmd,
) -> Result<(), String> {
    match cmd {
        CategoryCmd::List => {
            let snap = backend.load_snapshot()?;
            if global.json {
                print_json(
                    &json!({ "count": snap.categories.len(), "categories": snap.categories }),
                );
            } else {
                println!("{:<6} {:<24} COLOR", "ID", "NAME");
                for c in &snap.categories {
                    println!("{:<6} {:<24} {}", c.id, c.name, c.color);
                }
            }
            Ok(())
        }
        CategoryCmd::Create { name } => {
            let created = backend.create_category(&name)?;
            if global.json {
                print_json(&json!({ "category": created }));
            } else if !global.quiet {
                println!("Created category #{} '{}'.", created.id, created.name);
            }
            Ok(())
        }
        CategoryCmd::Rename { target, new_name } => {
            let id = resolve_category_id(backend, &target)?;
            let updated = backend.update_category(id, &new_name)?;
            if global.json {
                print_json(&json!({ "category": updated }));
            } else if !global.quiet {
                println!("Renamed category #{} -> '{}'.", updated.id, updated.name);
            }
            Ok(())
        }
        CategoryCmd::MoveAll { source, target } => {
            let src = resolve_category_id(backend, &source)?;
            let dst = target
                .as_deref()
                .map(|spec| resolve_category_id(backend, spec))
                .transpose()?;
            let moved = backend.move_all_assets_between_categories(src, dst)?;
            if global.json {
                print_json(
                    &json!({ "moved": moved, "source_category_id": src, "target_category_id": dst }),
                );
            } else if !global.quiet {
                println!("Reassigned {moved} clips from category #{src}.");
            }
            Ok(())
        }
        CategoryCmd::Delete {
            target,
            transfer_to,
            yes,
        } => {
            if !yes {
                return Err("Refusing to delete category without --yes.".into());
            }
            let id = resolve_category_id(backend, &target)?;
            let dst = transfer_to
                .as_deref()
                .map(|spec| resolve_category_id(backend, spec))
                .transpose()?;
            let moved = backend.delete_category(id, dst)?;
            if global.json {
                print_json(&json!({ "deleted": true, "category_id": id, "transferred": moved }));
            } else if !global.quiet {
                println!("Deleted category #{id} (reassigned {moved} clips).");
            }
            Ok(())
        }
    }
}

pub(crate) fn cmd_history(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: HistoryArgs,
) -> Result<(), String> {
    let snap = backend.load_snapshot()?;
    let limit = if args.export_format.is_some() {
        5_000
    } else {
        args.limit
    };
    let entries = backend.list_history(limit, args.action.as_deref())?;
    let needle = args.query.as_deref().map(|q| q.trim().to_ascii_lowercase());
    let filtered: Vec<_> = entries
        .into_iter()
        .filter(|e| {
            needle.as_deref().is_none_or(|n| {
                n.is_empty()
                    || [&e.title, &e.details, &e.source_url]
                        .iter()
                        .any(|f| f.to_ascii_lowercase().contains(n))
            })
        })
        .collect();

    if let Some(fmt) = args.export_format {
        let rows = history_export::build_export_rows(&filtered, &snap.assets);
        let now = chrono::Local::now();
        let exported_at = now.format("%d/%m/%Y %H:%M").to_string();
        let stamp = now.format("%Y%m%d-%H%M%S").to_string();
        let dest = args
            .output
            .unwrap_or_else(|| PathBuf::from(fmt.default_filename(&stamp)));
        if let Some(parent) = dest.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("Failed creating export directory: {err}"))?;
        }
        let bytes = history_export::export_history_bytes(&rows, fmt, &exported_at);
        let size = bytes.len();
        std::fs::write(&dest, bytes)
            .map_err(|err| format!("Failed writing history export '{}': {err}", dest.display()))?;
        if global.json {
            print_json(&json!({
                "format": fmt.extension(),
                "entries": rows.len(),
                "size_bytes": size,
                "path": dest.display().to_string(),
            }));
        } else if global.quiet {
            println!("{}", dest.display());
        } else {
            println!(
                "Exported {} history entries ({}) -> {}",
                rows.len(),
                fmt.label(),
                dest.display()
            );
        }
        return Ok(());
    }

    if global.json {
        print_json(&json!({ "count": filtered.len(), "entries": filtered }));
    } else if filtered.is_empty() {
        println!("No history entries.");
    } else {
        for e in &filtered {
            let link = if e.source_url.is_empty() {
                String::new()
            } else {
                format!(" | {}", e.source_url)
            };
            println!("{}  {:<22} {}{link}", e.created_at, e.action, e.title);
        }
    }
    Ok(())
}

pub(crate) fn cmd_settings(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    key: Option<&str>,
    value: Option<&str>,
) -> Result<(), String> {
    let mut prefs = backend.load_prefs()?;
    if let Some(k) = key {
        if let Some(v) = value {
            match k {
                "lang" => match v {
                    "en" | "pt" | "es" => prefs.lang = v.to_string(),
                    _ => return Err("lang must be 'en', 'pt', or 'es'.".into()),
                },
                "theme" => match v {
                    "dark" | "light" => prefs.theme = v.to_string(),
                    _ => return Err("theme must be 'dark' or 'light'.".into()),
                },
                "zoom_pct" => {
                    let n: u16 = v
                        .parse()
                        .map_err(|_| "zoom_pct must be an integer (80..=150).")?;
                    prefs.zoom_pct = normalize_zoom_pct(n);
                }
                "accent" => {
                    let parsed = AccentColor::parse(v).ok_or_else(|| {
                        "accent must be green, blue, red, orange, mono, or purple.".to_string()
                    })?;
                    prefs.accent = parsed;
                }
                "auto_upgrade" => prefs.auto_upgrade = parse_setting_bool(v, "auto_upgrade")?,
                "auto_logout_mins" => {
                    let n: u32 = v
                        .parse()
                        .map_err(|_| "auto_logout_mins must be 0, 5, 15, 30, or 60.")?;
                    prefs.auto_logout_mins = normalize_auto_logout_mins(n);
                }
                "error_reports" => prefs.error_reports = parse_setting_bool(v, "error_reports")?,
                "cookies_browser" => prefs.yt_dlp_cookies_browser = v.to_string(),
                "cookies_file" => prefs.yt_dlp_cookies_file = v.to_string(),
                other => {
                    return Err(format!(
                        "Unknown setting '{other}'. Supported: lang, theme, zoom_pct, accent, auto_upgrade, auto_logout_mins, error_reports, cookies_browser, cookies_file."
                    ));
                }
            }
            backend.save_prefs(&prefs)?;
        } else {
            let val: Value = match k {
                "lang" => json!(prefs.lang),
                "theme" => json!(prefs.theme),
                "zoom_pct" => json!(prefs.zoom_pct),
                "accent" => json!(prefs.accent),
                "auto_upgrade" => json!(prefs.auto_upgrade),
                "auto_logout_mins" => json!(prefs.auto_logout_mins),
                "error_reports" => json!(prefs.error_reports),
                "cookies_browser" => json!(prefs.yt_dlp_cookies_browser),
                "cookies_file" => json!(prefs.yt_dlp_cookies_file),
                other => return Err(format!("Unknown setting '{other}'.")),
            };
            if global.json {
                print_json(&json!({ "key": k, "value": val }));
            } else {
                println!("{k} = {val}");
            }
            return Ok(());
        }
    }

    let payload = json!({
        "lang": prefs.lang,
        "theme": prefs.theme,
        "zoom_pct": prefs.zoom_pct,
        "accent": prefs.accent,
        "auto_upgrade": prefs.auto_upgrade,
        "auto_logout_mins": prefs.auto_logout_mins,
        "error_reports": prefs.error_reports,
        "cookies_browser": prefs.yt_dlp_cookies_browser,
        "cookies_file": prefs.yt_dlp_cookies_file,
    });
    if global.json {
        print_json(&payload);
    } else if let Some(obj) = payload.as_object() {
        for (k, v) in obj {
            println!("{k:<18} = {v}");
        }
    }
    Ok(())
}

fn parse_setting_bool(raw: &str, name: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(format!("{name} must be true or false.")),
    }
}

pub(crate) fn cmd_stats(backend: &DesktopBackend, global: &GlobalOpts) -> Result<(), String> {
    let snap = backend.load_snapshot()?;
    let videos = snap.assets.iter().filter(|a| a.is_video()).count();
    let audios = snap.assets.iter().filter(|a| a.is_audio()).count();
    let compressed = snap.assets.iter().filter(|a| a.compressed).count();
    let duration_secs: f64 = snap.assets.iter().map(|a| a.duration_secs.max(0.0)).sum();

    if global.json {
        print_json(&json!({
            "playlists": snap.vaults.len(),
            "categories": snap.categories.len(),
            "assets": snap.assets.len(),
            "videos": videos,
            "audios": audios,
            "compressed": compressed,
            "uncompressed": snap.assets.len().saturating_sub(compressed),
            "duration_secs": duration_secs,
            "duration_formatted": format_duration(duration_secs),
            "total_size_bytes": snap.total_size_bytes,
            "total_size_formatted": format_bytes(snap.total_size_bytes),
            "db_path": backend.db_path().display().to_string(),
            "exports_dir": backend.default_vault_root().display().to_string(),
        }));
    } else {
        println!("Playlists  : {}", snap.vaults.len());
        println!("Categories : {}", snap.categories.len());
        println!(
            "Clips      : {} ({} video, {} audio)",
            snap.assets.len(),
            videos,
            audios
        );
        println!("Compressed : {}/{}", compressed, snap.assets.len());
        println!("Duration   : {}", format_duration(duration_secs));
        println!("Disk usage : {}", format_bytes(snap.total_size_bytes));
        println!("Library DB : {}", backend.db_path().display());
    }
    Ok(())
}

pub(crate) fn cmd_tools(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    install_ytdlp: bool,
) -> Result<(), String> {
    if install_ytdlp {
        let installed = media::install_yt_dlp_windows()?;
        if global.json {
            print_json(&json!({ "installed": true, "yt_dlp": installed.display().to_string() }));
        } else {
            println!("Installed yt-dlp -> {}", installed.display());
        }
        return Ok(());
    }
    let tools = backend.discover_tools();
    let rar = archive_export::find_rar_executable();
    if global.json {
        print_json(&json!({
            "yt_dlp": tools.yt_dlp.map(|p| p.display().to_string()),
            "ffmpeg": tools.ffmpeg.map(|p| p.display().to_string()),
            "ffprobe": tools.ffprobe.map(|p| p.display().to_string()),
            "rar": rar.map(|p| p.display().to_string()),
        }));
    } else {
        let show = |label: &str, p: Option<PathBuf>| {
            println!(
                "{label:<10}: {}",
                p.map_or_else(|| "(not found)".to_string(), |x| x.display().to_string())
            );
        };
        show("yt-dlp", tools.yt_dlp);
        show("ffmpeg", tools.ffmpeg);
        show("ffprobe", tools.ffprobe);
        show("rar", rar);
    }
    Ok(())
}
