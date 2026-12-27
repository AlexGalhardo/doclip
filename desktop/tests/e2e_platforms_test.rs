use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use app::domain::{
    CropRect, DEFAULT_VAULTS, DownloadFormat, MediaPlatform, TrimRange, sanitize_vault_folder_name,
};
use app::media;
use app::services::backend::DesktopBackend;

const DEFAULT_YOUTUBE_URL: &str = "https://www.youtube.com/watch?v=jNQXAC9IVRw";
const DEFAULT_X_URL: &str = "https://x.com/SpaceX/status/1845442658397049011";
const DEFAULT_REDDIT_URL: &str = "https://v.redd.it/zv89llsvexdz/HLSPlaylist.m3u8";
const DEFAULT_INSTAGRAM_URL: &str = "https://instagram.com/p/aye83DjauH/";
const DEFAULT_TIKTOK_URL: &str = "https://www.tiktok.com/@scout2015/video/6718335390845095173";

fn env_or(key: &str, default_val: &str) -> String {
    std::env::var(key)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default_val.to_string())
}

fn find_vault_id(backend: &DesktopBackend, name: &str) -> i64 {
    if let Some(existing) = backend
        .load_snapshot()
        .expect("load snapshot")
        .vaults
        .into_iter()
        .find(|v| v.name == name)
    {
        return existing.id;
    }
    backend
        .create_vault(name, None, &format!("E2E vault {name}"))
        .unwrap_or_else(|err| panic!("failed to create test vault '{name}': {err}"))
        .id
}

/// Complete offline E2E pipeline: shared SQLite layout, 7 snake_case default vaults,
/// local upload archiving into `uploads/`, FFmpeg trim+crop into `exports/<vault>/video/`,
/// MP4 -> MP3 audio extraction into `exports/<vault>/audio/`, 60s auto-split, rename + move,
/// and i18n/preferences persistence.
#[test]
fn e2e_full_local_pipeline_upload_edit_mp3_split60_rename_move() {
    let tmp = tempfile::tempdir().expect("temp workspace");
    let db_path = tmp.path().join("shared").join("doclip.sqlite");
    let backend = DesktopBackend::boot(db_path).expect("boot isolated desktop backend");

    // 1. Verify workspace paths resolve to <workspace>/exports and <workspace>/uploads
    assert_eq!(backend.default_vault_root(), tmp.path().join("exports"));
    assert_eq!(backend.uploads_dir(), tmp.path().join("uploads"));

    // 2. Verify all 7 default snake_case vaults exist with video/ and audio/ subfolders
    let snap = backend.load_snapshot().expect("snapshot");
    for (vault_name, _) in DEFAULT_VAULTS {
        let vault = snap
            .vaults
            .iter()
            .find(|v| v.name == *vault_name)
            .unwrap_or_else(|| panic!("missing default vault {vault_name}"));
        assert!(Path::new(&vault.folder_path).join("video").is_dir());
        assert!(Path::new(&vault.folder_path).join("audio").is_dir());
    }

    // 3. Verify strict snake_case normalization on custom vault creation
    assert_eq!(
        sanitize_vault_folder_name("Clipes Épicos 2026!").expect("valid snake_case"),
        "clipes_epicos_2026"
    );
    let custom_vault = backend
        .create_vault("Clipes Épicos 2026!", None, "E2E custom vault")
        .expect("create custom vault");
    assert_eq!(custom_vault.name, "clipes_epicos_2026");
    assert!(Path::new(&custom_vault.folder_path).join("video").is_dir());
    assert!(Path::new(&custom_vault.folder_path).join("audio").is_dir());

    let tools = backend.discover_tools();
    let Some(ffmpeg) = tools.ffmpeg.clone() else {
        eprintln!("Skipping FFmpeg E2E steps because ffmpeg is not installed on this machine.");
        return;
    };

    // 4. Generate a 125-second (2m05s) test video with 440Hz audio so we can test upload,
    //    trim+crop, MP4->MP3 extraction, AND 60-second splitting!
    let encoders = Command::new(&ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let vcodec = if encoders.contains(" libx264 ") {
        "libx264"
    } else if encoders.contains(" libopenh264 ") {
        "libopenh264"
    } else {
        "mpeg4"
    };
    let raw_upload_src = tmp.path().join("camera_raw_meme.mp4");
    let gen_status = Command::new(&ffmpeg)
        .args([
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=10:duration=125",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=125",
            "-c:v",
            vcodec,
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-shortest",
        ])
        .arg(&raw_upload_src)
        .status()
        .expect("generate 125s sample video with ffmpeg");
    assert!(gen_status.success(), "ffmpeg sample generation failed");

    let games_id = find_vault_id(&backend, "games");
    let risadas_id = find_vault_id(&backend, "risadas");
    let filmes_id = find_vault_id(&backend, "filmes");
    let comemoracao_id = find_vault_id(&backend, "comemoracao");
    let snap = backend.load_snapshot().expect("snapshot after test vaults");
    let first_cat = snap.categories.first().map(|c| c.id);

    // 5. Upload / Archive local video into uploads/ & import into exports/games/video/
    let archived = backend
        .archive_upload(&raw_upload_src)
        .expect("archive upload into uploads/");
    assert!(archived.is_file());
    assert!(archived.starts_with(backend.uploads_dir()));

    let games_vault = snap
        .vaults
        .iter()
        .find(|v| v.id == games_id)
        .expect("games vault");
    let imported_dest = Path::new(&games_vault.folder_path)
        .join("video")
        .join("camera_raw_meme.mp4");
    std::fs::copy(&archived, &imported_dest).expect("copy uploaded video to vault/video");
    let scanned = backend
        .scan_vault_folder(games_id, first_cat)
        .expect("scan vault folder");
    assert_eq!(scanned, 1);

    let snap_imported = backend.load_snapshot().expect("snapshot after scan");
    let imported = snap_imported
        .assets
        .iter()
        .find(|a| a.vault_id == games_id && a.file_name == "camera_raw_meme.mp4")
        .expect("imported asset")
        .clone();
    assert_eq!(imported.format, "mp4");
    assert!(imported.size_bytes > 0);
    assert!(
        !imported.created_at.trim().is_empty(),
        "created_at must be populated"
    );
    assert!(Path::new(&imported.file_path).is_file());

    // 6. Edit Video (Trim 5s..15s + Crop 160x160) -> exports/risadas/video/
    let edited = backend
        .edit_video(
            Path::new(&imported.file_path).to_path_buf(),
            "corte_editado_e2e".into(),
            risadas_id,
            first_cat,
            Some(TrimRange::try_new(5.0, 15.0, imported.duration_secs).expect("valid trim")),
            Some(CropRect::try_new(40, 20, 160, 160, Some(320), Some(240)).expect("valid crop")),
        )
        .expect("edit_video trim+crop");
    assert_eq!(edited.vault_id, risadas_id);
    assert_eq!(edited.width, 160);
    assert_eq!(edited.height, 160);
    assert!(edited.file_path.contains("risadas"));
    assert!(edited.file_path.contains("video"));
    assert!(Path::new(&edited.file_path).is_file());

    // 7. Extract MP4 -> MP3 audio directly into exports/risadas/audio/ (and block 2nd extraction!)
    let extracted_mp3 = backend
        .extract_asset_audio_mp3(edited.id)
        .expect("extract mp3 from edited video");
    assert_eq!(extracted_mp3.vault_id, risadas_id);
    assert_eq!(extracted_mp3.format, "mp3");
    assert!(extracted_mp3.size_bytes > 0);
    assert!(extracted_mp3.file_path.contains("audio"));
    assert!(Path::new(&extracted_mp3.file_path).is_file());
    assert!(
        backend.extract_asset_audio_mp3(edited.id).is_err(),
        "duplicate audio extraction must be blocked"
    );
    if tools.ffprobe.is_some() {
        let mp3_probe = media::probe_local_media(&tools, Path::new(&extracted_mp3.file_path))
            .expect("probe mp3");
        assert!(mp3_probe.duration_secs > 5.0);
    }

    // 8. 60 Seconds auto-split on the 125-second video -> 3 parts in exports/filmes/video/
    let parts = backend
        .split_video_60s(
            Path::new(&imported.file_path).to_path_buf(),
            "reels_e2e".into(),
            filmes_id,
            first_cat,
            None,
        )
        .expect("split 60s");
    assert_eq!(parts.len(), 3, "125s video must produce 3 parts");
    for part in &parts {
        assert_eq!(part.vault_id, filmes_id);
        assert!(part.file_path.contains("filmes"));
        assert!(part.file_path.contains("video"));
        assert!(Path::new(&part.file_path).is_file());
        assert!(part.duration_secs <= 61.5);
    }

    // 9. Rename unified name (title == filename on disk) AND move to another vault (risadas -> comemoracao)
    let old_edited_path = edited.file_path.clone();
    backend
        .edit_asset_full(
            edited.id,
            "meme_renomeado_e2e",
            Some("meme_renomeado_e2e"),
            first_cat,
            Some(comemoracao_id),
        )
        .expect("rename and move asset");
    assert!(
        !Path::new(&old_edited_path).exists(),
        "old file path must be removed after move+rename"
    );
    let snap_after = backend.load_snapshot().expect("snapshot after rename+move");
    let moved = snap_after
        .assets
        .iter()
        .find(|a| a.id == edited.id)
        .expect("moved asset");
    assert_eq!(moved.title, "meme_renomeado_e2e");
    assert_eq!(moved.file_name, "meme_renomeado_e2e.mp4");
    assert_eq!(moved.vault_id, comemoracao_id);
    assert!(moved.file_path.contains("comemoracao"));
    assert!(moved.file_path.contains("video"));
    assert!(Path::new(&moved.file_path).is_file());

    // 10. Persist i18n language and UI preferences
    let mut prefs = backend.load_prefs().expect("load prefs");
    assert_eq!(prefs.lang, "en", "English must be the default language");
    assert!(prefs.auto_upgrade, "automatic updates start on");
    prefs.lang = "pt".into();
    prefs.zoom_pct = 120;
    prefs.fullscreen = true;
    prefs.theme = "light".into();
    prefs.auto_upgrade = false;
    backend.save_prefs(&prefs).expect("save prefs");
    let reloaded = backend.load_prefs().expect("reload prefs");
    assert_eq!(reloaded.lang, "pt");
    assert_eq!(reloaded.zoom_pct, 120);
    assert!(reloaded.fullscreen);
    assert_eq!(reloaded.theme, "light");
    assert!(!reloaded.auto_upgrade);
}

/// Live E2E test with REAL public URLs across all 5 platforms:
/// YouTube, X.com, Reddit, Instagram, and TikTok!
///
/// Run explicitly with:
/// `cargo test -j 1 --test e2e_platforms_test -- --ignored --nocapture`
#[test]
#[ignore = "requires live internet access and yt-dlp; run via run-e2e-real.bat"]
fn e2e_live_downloads_all_five_platforms_and_mp4_to_mp3() {
    let tmp = tempfile::tempdir().expect("temp workspace");
    let db_path = tmp.path().join("shared").join("doclip.sqlite");
    let backend = DesktopBackend::boot(db_path).expect("boot isolated desktop backend");

    let tools = backend.discover_tools();
    assert!(
        tools.yt_dlp.is_some(),
        "yt-dlp must be installed to run live platform E2E tests"
    );
    assert!(
        tools.ffmpeg.is_some(),
        "ffmpeg must be installed to run live platform E2E tests"
    );

    let snap = backend.load_snapshot().expect("snapshot");
    let first_cat = snap.categories.first().map(|c| c.id);

    let cases = [
        (
            MediaPlatform::YouTube,
            env_or("E2E_YOUTUBE_URL", DEFAULT_YOUTUBE_URL),
            "games",
            "e2e_youtube_zoo",
        ),
        (
            MediaPlatform::X,
            env_or("E2E_X_URL", DEFAULT_X_URL),
            "comemoracao",
            "e2e_x_spacex",
        ),
        (
            MediaPlatform::Reddit,
            env_or("E2E_REDDIT_URL", DEFAULT_REDDIT_URL),
            "risadas",
            "e2e_reddit_clip",
        ),
        (
            MediaPlatform::Instagram,
            env_or("E2E_INSTAGRAM_URL", DEFAULT_INSTAGRAM_URL),
            "dancando",
            "e2e_instagram_clip",
        ),
        (
            MediaPlatform::TikTok,
            env_or("E2E_TIKTOK_URL", DEFAULT_TIKTOK_URL),
            "outros",
            "e2e_tiktok_clip",
        ),
    ];

    let mut downloaded_by_platform = Vec::new();

    for (platform, url, vault_name, custom_name) in &cases {
        println!(
            "\n=== [E2E LIVE] {} -> {} (vault={}) ===",
            platform.display_name(),
            url,
            vault_name
        );
        platform.validate_url(url).unwrap_or_else(|e| {
            panic!("URL validation failed for {}: {e}", platform.display_name())
        });

        // Stage 1: Remote metadata probe
        let probe = backend
            .probe_remote_url(*platform, url)
            .unwrap_or_else(|e| {
                panic!("Stage 1 probe failed for {}: {e}", platform.display_name())
            });
        println!(
            "  [Stage 1 OK] title='{}', duration={:.1}s",
            probe.title, probe.duration_secs
        );

        // Stage 2: Full MP4 download into exports/<vault>/video/<custom_name>.mp4
        let vault_id = find_vault_id(&backend, vault_name);
        let progress_events = Arc::new(Mutex::new(Vec::<f32>::new()));
        let events_clone = Arc::clone(&progress_events);

        let asset = backend
            .download_media_with_progress(
                *platform,
                url,
                custom_name,
                DownloadFormat::Mp4,
                vault_id,
                first_cat,
                Some(probe),
                move |pct| {
                    if let Ok(mut guard) = events_clone.lock() {
                        guard.push(pct);
                    }
                },
            )
            .unwrap_or_else(|e| {
                panic!(
                    "Stage 2 download failed for {}: {e}",
                    platform.display_name()
                )
            });

        assert_eq!(asset.vault_id, vault_id);
        assert_eq!(asset.format, "mp4");
        assert!(asset.size_bytes > 1_024, "downloaded file must be > 1 KB");
        assert!(
            asset.file_path.contains(vault_name) && asset.file_path.contains("video"),
            "expected file inside exports/{vault_name}/video/, got {}",
            asset.file_path
        );
        assert!(Path::new(&asset.file_path).is_file());
        assert!(!asset.created_at.trim().is_empty());

        let ticks = progress_events.lock().map(|g| g.len()).unwrap_or(0);
        println!(
            "  [Stage 2 OK] saved='{}' ({} bytes, {:.1}s, {}x{}, {} progress ticks)",
            asset.file_path,
            asset.size_bytes,
            asset.duration_secs,
            asset.width,
            asset.height,
            ticks
        );
        downloaded_by_platform.push((*platform, asset));
    }

    // Extra Live E2E #1: Direct MP3 download from YouTube into exports/games/audio/
    println!("\n=== [E2E LIVE] Direct YouTube MP3 download ===");
    let games_id = find_vault_id(&backend, "games");
    let yt_url = env_or("E2E_YOUTUBE_URL", DEFAULT_YOUTUBE_URL);
    let yt_mp3 = backend
        .download_media(
            MediaPlatform::YouTube,
            &yt_url,
            "e2e_youtube_direct_audio",
            DownloadFormat::Mp3,
            games_id,
            first_cat,
        )
        .expect("direct YouTube MP3 download");
    assert_eq!(yt_mp3.format, "mp3");
    assert!(yt_mp3.file_path.contains("audio"));
    assert!(yt_mp3.size_bytes > 1_024);
    assert!(Path::new(&yt_mp3.file_path).is_file());
    println!(
        "  [Direct MP3 OK] saved='{}' ({} bytes)",
        yt_mp3.file_path, yt_mp3.size_bytes
    );

    // Extra Live E2E #2: Extract MP4 -> MP3 from real downloaded YouTube video
    let (_, yt_asset) = &downloaded_by_platform[0];
    println!("\n=== [E2E LIVE] Extract MP4 -> MP3 from downloaded YouTube clip ===");
    let extracted_audio = backend
        .extract_asset_audio_mp3(yt_asset.id)
        .expect("extract mp3 from real YouTube video");
    assert_eq!(extracted_audio.format, "mp3");
    assert!(extracted_audio.file_path.contains("audio"));
    assert!(extracted_audio.size_bytes > 1_024);
    assert!(Path::new(&extracted_audio.file_path).is_file());
    println!(
        "  [Extract MP3 OK] saved='{}' ({} bytes)",
        extracted_audio.file_path, extracted_audio.size_bytes
    );

    // Extra Live E2E #3: Trim + Visual Crop on real downloaded YouTube video
    println!("\n=== [E2E LIVE] Trim (00:01..00:05) + Crop on real YouTube clip ===");
    let filmes_id = find_vault_id(&backend, "filmes");
    let crop_w = (yt_asset.width / 2).max(64);
    let crop_h = (yt_asset.height / 2).max(64);
    let trimmed = backend
        .edit_video(
            Path::new(&yt_asset.file_path).to_path_buf(),
            "e2e_youtube_trimmed".into(),
            filmes_id,
            first_cat,
            Some(TrimRange::try_new(1.0, 5.0, yt_asset.duration_secs.max(6.0)).expect("trim")),
            Some(
                CropRect::try_new(
                    0,
                    0,
                    crop_w,
                    crop_h,
                    Some(yt_asset.width),
                    Some(yt_asset.height),
                )
                .expect("crop"),
            ),
        )
        .expect("trim+crop real YouTube video");
    assert!(trimmed.file_path.contains("filmes"));
    assert!(trimmed.file_path.contains("video"));
    assert!(trimmed.size_bytes > 1_024);
    println!(
        "  [Trim+Crop OK] saved='{}' ({}x{}, {:.1}s, {} bytes)",
        trimmed.file_path, trimmed.width, trimmed.height, trimmed.duration_secs, trimmed.size_bytes
    );

    // Extra Live E2E #4: Rename + Move real TikTok download from outros -> nao_acredito
    let (_, tiktok_asset) = &downloaded_by_platform[4];
    let nao_acredito_id = find_vault_id(&backend, "nao_acredito");
    println!("\n=== [E2E LIVE] Rename + Move TikTok asset (outros -> nao_acredito) ===");
    backend
        .edit_asset_full(
            tiktok_asset.id,
            "tiktok_e2e_renomeado",
            Some("tiktok_e2e_renomeado"),
            first_cat,
            Some(nao_acredito_id),
        )
        .expect("rename + move TikTok video");
    let final_snap = backend.load_snapshot().expect("final snapshot");
    let moved_tt = final_snap
        .assets
        .iter()
        .find(|a| a.id == tiktok_asset.id)
        .expect("moved tiktok asset");
    assert_eq!(moved_tt.title, "tiktok_e2e_renomeado");
    assert_eq!(moved_tt.file_name, "tiktok_e2e_renomeado.mp4");
    assert_eq!(moved_tt.vault_id, nao_acredito_id);
    assert!(moved_tt.file_path.contains("nao_acredito"));
    assert!(Path::new(&moved_tt.file_path).is_file());
    println!(
        "  [Rename+Move OK] '{}' (total vault size = {} bytes)",
        moved_tt.file_path, final_snap.total_size_bytes
    );
}
