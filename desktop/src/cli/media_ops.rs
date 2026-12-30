//! CLI handlers for `edit`, `split60`, `audio`, `gif`, `compress`, and `import`.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::cli::args::{AudioArgs, EditArgs, GifArgs, GlobalOpts, ImportArgs, Split60Args};
use crate::cli::{print_json, resolve_category_id, resolve_default_vault_id, resolve_vault_id};
use crate::domain::{
    GifRequest, TrimRange, format_bytes, format_duration, sanitize_filename, validate_asset_name,
};
use crate::media;
use crate::services::backend::DesktopBackend;

/// Resolves `<asset-id|file>` into `(file_path, optional_asset_id, default_vault_id, default_stem)`.
fn resolve_media_target(
    backend: &DesktopBackend,
    target: &str,
) -> Result<(PathBuf, Option<i64>, Option<i64>, String), String> {
    if let Ok(id) = target.trim().parse::<i64>()
        && let Ok(asset) = backend.find_asset(id)
    {
        let path = PathBuf::from(&asset.file_path);
        return Ok((path, Some(asset.id), Some(asset.vault_id), asset.title));
    }
    let path = PathBuf::from(target);
    if !path.is_file() {
        return Err(format!(
            "Target '{target}' is neither a library asset ID nor an existing local file."
        ));
    }
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("clip")
        .to_string();
    Ok((path, None, None, stem))
}

pub(crate) fn cmd_edit(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: EditArgs,
) -> Result<(), String> {
    let (input_path, _asset_id, src_vault_id, src_stem) =
        resolve_media_target(backend, &args.target)?;
    let vault_id = match args.playlist.as_deref() {
        Some(spec) => resolve_vault_id(backend, spec)?,
        None => match src_vault_id {
            Some(id) => id,
            None => resolve_default_vault_id(backend)?,
        },
    };
    let category_id = args
        .category
        .as_deref()
        .map(|spec| resolve_category_id(backend, spec))
        .transpose()?;

    let tools = backend.discover_tools();
    let probe = media::probe_local_media(&tools, &input_path)?;
    let trim = if args.start_secs.is_some() || args.end_secs.is_some() {
        let start = args.start_secs.unwrap_or(0.0);
        let end = args.end_secs.unwrap_or(probe.duration_secs);
        Some(TrimRange {
            start_secs: start,
            end_secs: end,
        })
    } else {
        None
    };

    let output_name = match args.name {
        Some(custom) => validate_asset_name(&custom)?,
        None => {
            let base = sanitize_filename(&format!("{src_stem}_edit"), "clip_edit");
            let snap = backend.load_snapshot()?;
            let vault = snap
                .vaults
                .iter()
                .find(|v| v.id == vault_id)
                .ok_or_else(|| format!("Playlist #{vault_id} not found."))?;
            let dir = crate::domain::vault_media_subdir(Path::new(&vault.folder_path), "mp4");
            backend.first_free_asset_name(&base, &dir, "mp4", &std::collections::HashSet::new())?
        }
    };

    let saved = backend.edit_video(
        input_path,
        output_name,
        vault_id,
        category_id,
        trim,
        args.crop,
    )?;

    let mut final_path = saved.file_path.clone();
    if let Some(out) = &args.output {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("Failed creating output directory: {err}"))?;
        }
        std::fs::copy(&saved.file_path, out)
            .map_err(|err| format!("Failed copying edited clip to '{}': {err}", out.display()))?;
        final_path = out.display().to_string();
    }

    if global.json {
        print_json(&json!({
            "asset_id": saved.id,
            "title": saved.title,
            "path": final_path,
            "vault_path": saved.file_path,
            "duration_secs": saved.duration_secs,
            "width": saved.width,
            "height": saved.height,
            "size_bytes": saved.size_bytes,
        }));
    } else if global.quiet {
        println!("{final_path}");
    } else {
        println!(
            "Edited clip #{} '{}' ({}, {}x{}, {}) -> {final_path}",
            saved.id,
            saved.title,
            format_duration(saved.duration_secs),
            saved.width,
            saved.height,
            format_bytes(saved.size_bytes)
        );
    }
    Ok(())
}

pub(crate) fn cmd_split60(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: Split60Args,
) -> Result<(), String> {
    let (input_path, _asset_id, src_vault_id, src_stem) =
        resolve_media_target(backend, &args.target)?;
    let vault_id = match args.playlist.as_deref() {
        Some(spec) => resolve_vault_id(backend, spec)?,
        None => match src_vault_id {
            Some(id) => id,
            None => resolve_default_vault_id(backend)?,
        },
    };
    let category_id = args
        .category
        .as_deref()
        .map(|spec| resolve_category_id(backend, spec))
        .transpose()?;
    let base_name = args.base_name.unwrap_or(src_stem);

    let created =
        backend.split_video_60s(input_path, base_name, vault_id, category_id, args.parts)?;

    if global.json {
        print_json(&json!({
            "count": created.len(),
            "parts": created.iter().map(|a| json!({
                "asset_id": a.id,
                "title": a.title,
                "duration_secs": a.duration_secs,
                "size_bytes": a.size_bytes,
                "path": a.file_path,
            })).collect::<Vec<_>>(),
        }));
    } else if global.quiet {
        for part in &created {
            println!("{}", part.file_path);
        }
    } else {
        println!("Created {} Reels parts:", created.len());
        for part in &created {
            println!(
                "  #{} '{}' ({}, {}) -> {}",
                part.id,
                part.title,
                format_duration(part.duration_secs),
                format_bytes(part.size_bytes),
                part.file_path
            );
        }
    }
    Ok(())
}

pub(crate) fn cmd_audio(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: AudioArgs,
) -> Result<(), String> {
    let (input_path, asset_id, src_vault_id, src_stem) =
        resolve_media_target(backend, &args.target)?;

    let saved = if let Some(id) = asset_id {
        let custom_name = args.name.as_deref().map(validate_asset_name).transpose()?;
        let target_vault_id = args
            .playlist
            .as_deref()
            .map(|spec| resolve_vault_id(backend, spec))
            .transpose()?;
        let target_category_id = args
            .category
            .as_deref()
            .map(|spec| resolve_category_id(backend, spec))
            .transpose()?;
        let extracted = backend.extract_asset_audio_mp3(id)?;
        if custom_name.is_some() || target_vault_id.is_some() || target_category_id.is_some() {
            let final_name = custom_name.as_deref().unwrap_or(&extracted.title);
            let final_category = target_category_id.or(extracted.category_id);
            backend.edit_asset_full(
                extracted.id,
                final_name,
                Some(final_name),
                final_category,
                target_vault_id,
            )?;
            backend.find_asset(extracted.id)?
        } else {
            extracted
        }
    } else {
        let vault_id = match args.playlist.as_deref() {
            Some(spec) => resolve_vault_id(backend, spec)?,
            None => match src_vault_id {
                Some(id) => id,
                None => resolve_default_vault_id(backend)?,
            },
        };
        let category_id = args
            .category
            .as_deref()
            .map(|spec| resolve_category_id(backend, spec))
            .transpose()?;
        let snap = backend.load_snapshot()?;
        let vault = snap
            .vaults
            .iter()
            .find(|v| v.id == vault_id)
            .ok_or_else(|| format!("Playlist #{vault_id} not found."))?;
        let tools = backend.discover_tools();
        let stem = match args.name {
            Some(custom) => validate_asset_name(&custom)?,
            None => {
                let wanted = sanitize_filename(&format!("{src_stem}_audio"), "clip_audio");
                let dir = crate::domain::vault_media_subdir(Path::new(&vault.folder_path), "mp3");
                backend.first_free_asset_name(
                    &wanted,
                    &dir,
                    "mp3",
                    &std::collections::HashSet::new(),
                )?
            }
        };
        let processed =
            media::extract_audio_mp3(&tools, &input_path, Path::new(&vault.folder_path), &stem)?;
        let id = backend.save_output(
            &processed,
            vault_id,
            category_id,
            crate::domain::MediaPlatform::Local.as_str(),
            String::new(),
        )?;
        backend.find_asset(id)?
    };

    if global.json {
        print_json(&json!({
            "asset_id": saved.id,
            "title": saved.title,
            "format": saved.format,
            "duration_secs": saved.duration_secs,
            "size_bytes": saved.size_bytes,
            "path": saved.file_path,
        }));
    } else if global.quiet {
        println!("{}", saved.file_path);
    } else {
        println!(
            "Extracted MP3 #{} '{}' ({}, {}) -> {}",
            saved.id,
            saved.title,
            format_duration(saved.duration_secs),
            format_bytes(saved.size_bytes),
            saved.file_path
        );
    }
    Ok(())
}

pub(crate) fn cmd_gif(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: GifArgs,
) -> Result<(), String> {
    let (input_path, _asset_id, _vault_id, src_stem) = resolve_media_target(backend, &args.target)?;
    let output_path = args.output.unwrap_or_else(|| {
        let name = format!("{src_stem}.gif");
        input_path
            .parent()
            .map_or_else(|| PathBuf::from(&name), |p| p.join(&name))
    });
    let res = backend.convert_video_to_gif(&GifRequest {
        input_path,
        output_path,
        start_secs: args.start_secs,
        end_secs: args.end_secs,
        width: args.width,
        fps: args.fps,
    })?;
    if global.json {
        print_json(&json!(res));
    } else if global.quiet {
        println!("{}", res.output_path);
    } else {
        println!(
            "Created GIF ({}px @ {}fps, {:.1}s, {}) -> {}",
            res.width,
            res.fps,
            res.duration_secs,
            format_bytes(res.size_bytes),
            res.output_path
        );
    }
    Ok(())
}

pub(crate) fn cmd_compress(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    playlist: Option<&str>,
) -> Result<(), String> {
    let vault_id = playlist
        .map(|spec| resolve_vault_id(backend, spec))
        .transpose()?;
    let summary = backend.compress_uncompressed_assets(vault_id)?;
    if global.json {
        print_json(&json!({
            "compressed_count": summary.compressed_count,
            "skipped_already_compressed": summary.skipped_already_compressed,
            "failed_count": summary.failed_count,
            "saved_bytes": summary.saved_bytes,
            "saved_formatted": format_bytes(summary.saved_bytes),
        }));
    } else if !global.quiet {
        println!(
            "Compressed {} clips (skipped {}, failed {}, saved {})",
            summary.compressed_count,
            summary.skipped_already_compressed,
            summary.failed_count,
            format_bytes(summary.saved_bytes)
        );
    }
    Ok(())
}

pub(crate) fn cmd_import(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: ImportArgs,
) -> Result<(), String> {
    if args.files.len() > 1 && args.name.is_some() {
        return Err("--name can only be used when importing a single file.".into());
    }
    let vault_id = args
        .playlist
        .as_deref()
        .map(|spec| resolve_vault_id(backend, spec))
        .transpose()?;
    let category_id = args
        .category
        .as_deref()
        .map(|spec| resolve_category_id(backend, spec))
        .transpose()?;

    let mut imported = Vec::new();
    for file in &args.files {
        let asset =
            backend.import_local_media(file, args.name.as_deref(), vault_id, category_id)?;
        if global.quiet && !global.json {
            println!("{}", asset.file_path);
        }
        imported.push(asset);
    }

    if global.json {
        print_json(&json!({
            "count": imported.len(),
            "assets": imported.iter().map(|a| json!({
                "asset_id": a.id,
                "title": a.title,
                "playlist": a.vault_name,
                "format": a.format,
                "size_bytes": a.size_bytes,
                "path": a.file_path,
            })).collect::<Vec<_>>(),
        }));
    } else if !global.quiet {
        for a in &imported {
            println!(
                "Imported #{} '{}' into '{}' ({}) -> {}",
                a.id,
                a.title,
                a.vault_name,
                format_bytes(a.size_bytes),
                a.file_path
            );
        }
    }
    Ok(())
}
