//! CLI handlers for `get`, `info`, `formats`, `batch list`, and `batch get`.

use std::io::{self, BufRead as _};
use std::path::Path;
use std::time::Duration;

use serde_json::json;

use crate::cli::args::{BatchGetArgs, GetArgs, GlobalOpts};
use crate::cli::{
    print_json, print_ndjson, resolve_category_id, resolve_default_vault_id, resolve_vault_id,
};
use crate::domain::{
    DownloadFormat, MAX_DURATION_SECS, MediaPlatform, SubtitleFormat, estimate_audio_size_bytes,
    format_bytes, format_duration, sanitize_filename, validate_asset_name,
};
use crate::media::{self, CollectionItems, DownloadExtraOptions};
use crate::services::backend::{
    DesktopBackend, DownloadOptions, DownloadOutcome, MediaToolsOverride,
};
use crate::services::playlist_jobs::{self, JobRequest, THROTTLE_PAUSE};

pub(crate) fn cmd_info(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    target: &str,
    cookies: &MediaToolsOverride,
) -> Result<(), String> {
    let as_path = Path::new(target);
    if as_path.is_file() && !target.starts_with("http://") && !target.starts_with("https://") {
        let tools = backend.discover_tools();
        let probe = media::probe_local_media(&tools, as_path)?;
        if global.json {
            print_json(&json!({
                "kind": "local",
                "path": as_path.display().to_string(),
                "duration_secs": probe.duration_secs,
                "duration_formatted": format_duration(probe.duration_secs),
                "width": probe.width,
                "height": probe.height,
                "size_bytes": probe.size_bytes,
                "size_formatted": format_bytes(probe.size_bytes),
                "video_codec": probe.video_codec,
                "audio_codec": probe.audio_codec,
                "container": probe.container,
                "bitrate_kbps": probe.bitrate_kbps,
                "within_duration_limit": probe.duration_secs <= MAX_DURATION_SECS,
            }));
        } else {
            println!("File      : {}", as_path.display());
            println!("Duration  : {}", format_duration(probe.duration_secs));
            if probe.width > 0 && probe.height > 0 {
                println!("Resolution: {}x{}", probe.width, probe.height);
            }
            println!(
                "Codecs    : video={} audio={} container={}",
                probe.video_codec, probe.audio_codec, probe.container
            );
            println!(
                "Size      : {} ({} kbps)",
                format_bytes(probe.size_bytes),
                probe.bitrate_kbps
            );
        }
        return Ok(());
    }

    let platform = MediaPlatform::detect_from_url(target).ok_or_else(|| {
        "Target is neither an existing file nor a valid public media URL.".to_string()
    })?;
    let probe = backend.probe_remote_url_with_override(platform, target, cookies)?;
    let audio_sizes: serde_json::Map<String, serde_json::Value> = DownloadFormat::ALL_AUDIO
        .into_iter()
        .filter_map(|fmt| {
            let bytes = estimate_audio_size_bytes(probe.duration_secs, fmt)?;
            Some((
                fmt.extension().to_string(),
                json!({
                    "estimated_bytes": bytes,
                    "estimated_formatted": format_bytes(bytes),
                }),
            ))
        })
        .collect();
    if global.json {
        print_json(&json!({
            "kind": "remote",
            "url": target,
            "platform": platform.as_str(),
            "site": platform.display_name(),
            "title": probe.title,
            "uploader": probe.uploader,
            "duration_secs": probe.duration_secs,
            "duration_formatted": format_duration(probe.duration_secs),
            "width": probe.width,
            "height": probe.height,
            "thumbnail_url": probe.thumbnail_url,
            "available_qualities": probe.available_qualities,
            "estimated_audio_sizes": audio_sizes,
            "subtitles": probe.subtitles,
            "within_duration_limit": probe.duration_secs <= MAX_DURATION_SECS,
        }));
    } else {
        println!("Site      : {}", platform.display_name());
        println!("Title     : {}", probe.title);
        if !probe.uploader.is_empty() {
            println!("Uploader  : {}", probe.uploader);
        }
        println!("Duration  : {}", format_duration(probe.duration_secs));
        if probe.width > 0 && probe.height > 0 {
            println!("Resolution: {}x{}", probe.width, probe.height);
        }
        if !probe.available_qualities.is_empty() {
            let qs = probe
                .available_qualities
                .iter()
                .map(|q| match q.estimated_bytes {
                    Some(b) => format!("{} (~{})", q.label, format_bytes(b)),
                    None => q.label.clone(),
                })
                .collect::<Vec<_>>()
                .join(", ");
            println!("Qualities : {qs}");
        }
        if probe.duration_secs > 0.0 {
            let aud = DownloadFormat::ALL_AUDIO
                .into_iter()
                .filter_map(|fmt| {
                    let b = estimate_audio_size_bytes(probe.duration_secs, fmt)?;
                    Some(format!(
                        "{} (~{})",
                        fmt.extension().to_ascii_uppercase(),
                        format_bytes(b)
                    ))
                })
                .collect::<Vec<_>>()
                .join(", ");
            println!("Audio est.: {aud}");
        }
        if !probe.subtitles.is_empty() {
            let subs = probe
                .subtitles
                .iter()
                .take(12)
                .map(|s| s.lang.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            println!("Subtitles : {subs}");
        }
    }
    Ok(())
}

pub(crate) fn cmd_formats(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    url: &str,
    cookies: &MediaToolsOverride,
) -> Result<(), String> {
    let platform = MediaPlatform::detect_from_url(url)
        .ok_or_else(|| "URL is not a supported public media link.".to_string())?;
    let probe = backend.probe_remote_url_with_override(platform, url, cookies)?;
    let video_formats: Vec<&str> = DownloadFormat::ALL_VIDEO
        .iter()
        .map(|f| f.extension())
        .collect();
    let audio_formats: Vec<&str> = DownloadFormat::ALL_AUDIO
        .iter()
        .map(|f| f.extension())
        .collect();
    let sub_formats: Vec<&str> = SubtitleFormat::ALL.iter().map(|f| f.extension()).collect();

    if global.json {
        print_json(&json!({
            "url": url,
            "site": platform.display_name(),
            "title": probe.title,
            "available_qualities": probe.available_qualities,
            "video_formats": video_formats,
            "audio_formats": audio_formats,
            "subtitle_formats": sub_formats,
            "subtitles": probe.subtitles,
        }));
    } else {
        println!("{} — {}", platform.display_name(), probe.title);
        println!("\nAvailable qualities:");
        if probe.available_qualities.is_empty() {
            println!("  best (auto)");
        } else {
            for q in &probe.available_qualities {
                let sz = q
                    .estimated_bytes
                    .map_or_else(String::new, |b| format!(" (~{})", format_bytes(b)));
                println!("  {:>6}{sz}", q.label);
            }
        }
        println!("\nVideo formats   : {}", video_formats.join(", "));
        println!("Audio formats   : {}", audio_formats.join(", "));
        println!("Subtitle formats: {}", sub_formats.join(", "));
        if !probe.subtitles.is_empty() {
            println!("\nAvailable subtitles ({}):", probe.subtitles.len());
            for s in probe.subtitles.iter().take(20) {
                let kind = if s.auto_generated { "auto" } else { "manual" };
                println!("  {:<10} {:<24} ({kind})", s.lang, s.label);
            }
        }
    }
    Ok(())
}

fn read_urls_from_input(input: &str) -> Result<Vec<String>, String> {
    let mut urls = Vec::new();
    if input == "-" {
        for line in io::stdin().lock().lines() {
            let line = line.map_err(|err| format!("Failed reading stdin: {err}"))?;
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                urls.push(trimmed.to_string());
            }
        }
    } else {
        let content = std::fs::read_to_string(input)
            .map_err(|err| format!("Failed reading URL list '{input}': {err}"))?;
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                urls.push(trimmed.to_string());
            }
        }
    }
    Ok(urls)
}

fn derive_unique_name(
    backend: &DesktopBackend,
    raw_name: Option<&str>,
    fallback_title: &str,
    vault_id: i64,
    ext: &str,
) -> Result<String, String> {
    let snap = backend.load_snapshot()?;
    let vault = snap
        .vaults
        .iter()
        .find(|v| v.id == vault_id)
        .ok_or_else(|| format!("Playlist #{vault_id} not found."))?;
    let dir = crate::domain::vault_media_subdir(Path::new(&vault.folder_path), ext);
    let wanted = match raw_name {
        Some(custom) => return validate_asset_name(custom),
        None => {
            let clean = sanitize_filename(fallback_title, "clip");
            if clean.chars().count() < 4 {
                format!("clip_{}", media::unique_token())
            } else {
                clean
            }
        }
    };
    backend.first_free_asset_name(&wanted, &dir, ext, &std::collections::HashSet::new())
}

#[allow(clippy::too_many_lines)]
pub(crate) fn cmd_get(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: GetArgs,
) -> Result<(), String> {
    let mut urls = args.urls;
    if let Some(input_file) = &args.input_file {
        urls.extend(read_urls_from_input(input_file)?);
    }
    if urls.is_empty() {
        return Err("No URLs provided.".into());
    }
    if urls.len() > 1 && args.name.is_some() {
        return Err("--name can only be used when downloading a single URL.".into());
    }

    let vault_id = match args.playlist.as_deref() {
        Some(spec) => resolve_vault_id(backend, spec)?,
        None => resolve_default_vault_id(backend)?,
    };
    let category_id = args
        .category
        .as_deref()
        .map(|spec| resolve_category_id(backend, spec))
        .transpose()?;

    let mut had_error = false;
    let total = urls.len();

    for (idx, url) in urls.iter().enumerate() {
        if global.json {
            print_ndjson(
                &json!({ "event": "start", "url": url, "index": idx + 1, "total": total }),
            );
        }

        // URL deduplication unless --force or --subs-only
        if !args.force
            && !args.subtitles_only
            && let Ok(Some(existing)) = backend.find_existing_by_url(url)
        {
            if global.json {
                print_ndjson(&json!({
                    "event": "done",
                    "skipped": true,
                    "asset_id": existing.id,
                    "title": existing.title,
                    "path": existing.file_path,
                }));
            } else if global.quiet {
                println!("{}", existing.file_path);
            } else {
                println!(
                    "Already downloaded (use --force to download again): {}",
                    existing.file_path
                );
            }
            continue;
        }

        let platform = match args.platform {
            Some(p) => p,
            None => match MediaPlatform::detect_from_url(url) {
                Some(p) => p,
                None => {
                    let msg = format!("Unsupported or blocked URL: {url}");
                    if global.json {
                        print_ndjson(&json!({ "event": "error", "url": url, "error": msg }));
                    } else {
                        eprintln!("error: {msg}");
                    }
                    had_error = true;
                    continue;
                }
            },
        };

        let probe = match backend.probe_remote_url_with_override(platform, url, &args.cookies) {
            Ok(p) => p,
            Err(err) => {
                if global.json {
                    print_ndjson(&json!({ "event": "error", "url": url, "error": err }));
                } else {
                    eprintln!("error ({url}): {err}");
                }
                had_error = true;
                continue;
            }
        };

        let chosen_name = match derive_unique_name(
            backend,
            args.name.as_deref(),
            &probe.title,
            vault_id,
            args.format.extension(),
        ) {
            Ok(n) => n,
            Err(err) => {
                if global.json {
                    print_ndjson(&json!({ "event": "error", "url": url, "error": err }));
                } else {
                    eprintln!("error ({url}): {err}");
                }
                had_error = true;
                continue;
            }
        };

        if global.json {
            print_ndjson(&json!({
                "event": "info",
                "url": url,
                "site": platform.display_name(),
                "title": chosen_name,
                "format": args.format.extension(),
                "duration_secs": probe.duration_secs,
            }));
        } else if !global.quiet {
            eprintln!(
                "[{}/{}] Downloading {} ({}) as {}...",
                idx + 1,
                total,
                chosen_name,
                platform.display_name(),
                args.format.extension()
            );
        }

        let options = DownloadOptions {
            max_height: if args.format.is_video() {
                args.max_height
            } else {
                None
            },
            subtitle_lang: args.subtitle_lang.clone(),
            subtitle_format: args.subtitle_format,
            subtitle_auto: args.subtitle_auto,
            subtitles_only: args.subtitles_only,
            cancel: None,
            extra: DownloadExtraOptions {
                section: args.section,
                sponsors_remove: args.sponsors_remove.clone(),
                sponsors_mark: args.sponsors_mark.clone(),
                rate_limit: args.rate_limit.clone(),
                proxy: args.proxy.clone(),
            },
            tools_override: args.cookies.clone(),
        };

        let mut last_bucket = 0u32;
        let outcome = backend.download_media_cancellable(
            platform,
            url,
            &chosen_name,
            args.format,
            vault_id,
            category_id,
            Some(probe),
            options,
            |pct| {
                let bucket = (pct.clamp(0.0, 100.0) as u32) / 10;
                if global.json && bucket > last_bucket {
                    last_bucket = bucket;
                    print_ndjson(&json!({
                        "event": "progress",
                        "url": url,
                        "percent": (pct * 10.0).round() / 10.0,
                    }));
                }
            },
        );

        match outcome {
            Ok(DownloadOutcome::Asset { asset, subtitles }) => {
                let mut final_path = asset.file_path.clone();
                if let Some(out_dir) = &args.output_dir {
                    std::fs::create_dir_all(out_dir)
                        .map_err(|err| format!("Failed creating output dir: {err}"))?;
                    let copied = out_dir.join(&asset.file_name);
                    std::fs::copy(&asset.file_path, &copied).map_err(|err| {
                        format!("Failed copying output to {}: {err}", copied.display())
                    })?;
                    final_path = copied.display().to_string();
                }
                if global.json {
                    print_ndjson(&json!({
                        "event": "done",
                        "skipped": false,
                        "asset_id": asset.id,
                        "title": asset.title,
                        "format": asset.format,
                        "size_bytes": asset.size_bytes,
                        "duration_secs": asset.duration_secs,
                        "path": final_path,
                        "vault_path": asset.file_path,
                        "subtitles": subtitles,
                    }));
                } else if global.quiet {
                    println!("{final_path}");
                } else {
                    println!(
                        "Saved #{} '{}' ({}, {}) -> {final_path}",
                        asset.id,
                        asset.title,
                        format_duration(asset.duration_secs),
                        format_bytes(asset.size_bytes)
                    );
                }
            }
            Ok(DownloadOutcome::SubtitlesOnly { subtitles }) => {
                if global.json {
                    print_ndjson(
                        &json!({ "event": "done", "subtitles_only": true, "subtitles": subtitles }),
                    );
                } else {
                    for s in &subtitles {
                        println!("{}", s.file_path);
                    }
                }
            }
            Err(err) => {
                if global.json {
                    print_ndjson(&json!({ "event": "error", "url": url, "error": err }));
                } else {
                    eprintln!("error ({url}): {err}");
                }
                had_error = true;
            }
        }
    }

    if had_error {
        Err("One or more downloads failed.".into())
    } else {
        Ok(())
    }
}

pub(crate) fn cmd_batch_list(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    url: &str,
) -> Result<(), String> {
    let listing = media::list_collection(&backend.discover_tools(), url)?;
    if global.json {
        let items = match &listing.items {
            CollectionItems::Videos(vs) => json!({
                "kind": "playlist",
                "count": vs.len(),
                "items": vs.iter().enumerate().map(|(i, v)| json!({
                    "index": i + 1,
                    "id": v.id,
                    "title": v.title,
                    "url": v.url,
                    "duration_secs": v.duration_secs,
                })).collect::<Vec<_>>(),
            }),
            CollectionItems::Playlists(pls) => json!({
                "kind": "playlists",
                "count": pls.len(),
                "items": pls.iter().enumerate().map(|(i, p)| json!({
                    "index": i + 1,
                    "title": p.title,
                    "url": p.url,
                })).collect::<Vec<_>>(),
            }),
        };
        print_json(&json!({
            "title": listing.title,
            "owner": listing.owner,
            "unavailable": listing.unavailable,
            "collection": items,
        }));
        return Ok(());
    }

    println!("{} (by {})", listing.title, listing.owner);
    match listing.items {
        CollectionItems::Videos(vs) => {
            println!(
                "Items: {} (unavailable: {})\n",
                vs.len(),
                listing.unavailable
            );
            for (i, v) in vs.iter().enumerate() {
                println!(
                    "  {:>4}. {} [{}]",
                    i + 1,
                    v.title,
                    format_duration(v.duration_secs)
                );
            }
        }
        CollectionItems::Playlists(pls) => {
            println!(
                "Playlists: {} (unavailable: {})\n",
                pls.len(),
                listing.unavailable
            );
            for (i, p) in pls.iter().enumerate() {
                println!("  {:>4}. {} — {}", i + 1, p.title, p.url);
            }
        }
    }
    Ok(())
}

pub(crate) fn cmd_batch_get(
    backend: &DesktopBackend,
    global: &GlobalOpts,
    args: BatchGetArgs,
) -> Result<(), String> {
    let category_id = args
        .category
        .as_deref()
        .map(|spec| resolve_category_id(backend, spec))
        .transpose()?;
    let request = JobRequest {
        url: args.url,
        format: args.format,
        parent_name: args.parent,
        category_id,
        parallel: args.parallel,
        items: args.items,
        throttle_pause: THROTTLE_PAUSE,
    };
    let started = playlist_jobs::start(backend, request)?;
    if global.json {
        print_ndjson(&json!({ "event": "start", "job": started }));
    } else if !global.quiet {
        eprintln!(
            "Started batch job #{} -> exports/{} ({} workers)",
            started.job_id, started.parent_folder, started.workers
        );
    }

    loop {
        let status = backend
            .playlist_jobs()
            .status(Some(started.job_id), Duration::from_secs(2))?;
        if global.json {
            print_ndjson(&json!({ "event": "progress", "status": status }));
        } else if !global.quiet {
            eprintln!(
                "  state={:?} videos={}/{} skipped={} failed={}",
                status.state,
                status.videos.done,
                status.videos.total,
                status.videos.skipped,
                status.videos.failed
            );
        }
        if status.state.is_over() {
            if global.json {
                print_ndjson(&json!({ "event": "done", "status": status }));
            } else if !global.quiet {
                println!(
                    "Batch job #{} {:?}: {} done, {} skipped, {} copied, {} failed ({})",
                    status.job_id,
                    status.state,
                    status.videos.done,
                    status.videos.skipped,
                    status.videos.copied,
                    status.videos.failed,
                    format_bytes(status.bytes)
                );
            }
            if let Some(err) = status.error {
                return Err(err);
            }
            if status.videos.failed > 0 {
                return Err(format!(
                    "{} videos failed during batch download.",
                    status.videos.failed
                ));
            }
            return Ok(());
        }
    }
}
