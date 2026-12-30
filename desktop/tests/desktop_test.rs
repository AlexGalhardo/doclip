use std::process::Command;

use app::auth;
use app::domain::{
    CropRect, DEFAULT_CATEGORIES, DEFAULT_VAULTS, MediaPlatform, TrimRange, plan_60s_splits,
    validate_duration,
};
use app::services::backend::DesktopBackend;
use app::store::VaultDeleteMode;

#[test]
fn desktop_backend_boots_seeds_auth_categories_and_manages_vaults() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("desktop-test.sqlite");

    let backend = DesktopBackend::boot(db_path).expect("desktop backend boot");
    let users = backend.list_users().expect("list users");
    assert!(users.is_empty(), "no ready-made account");
    assert!(auth::authenticate_with_users("alex", auth::OLD_PUBLIC_PASSWORD, &users).is_none());

    let snap = backend.load_snapshot().expect("snapshot");
    assert_eq!(snap.categories.len(), DEFAULT_CATEGORIES.len());
    for (expected_vault, _) in DEFAULT_VAULTS {
        assert!(
            snap.vaults.iter().any(|v| v.name == *expected_vault),
            "missing default vault {expected_vault}"
        );
    }

    let created = backend
        .create_vault("Memes Reels", None, "Reels curtos")
        .expect("create vault");
    assert_eq!(created.name, "memes_reels");
    assert!(
        std::path::Path::new(&created.folder_path)
            .join("video")
            .is_dir()
    );
    assert!(
        std::path::Path::new(&created.folder_path)
            .join("audio")
            .is_dir()
    );

    let tools = backend.discover_tools();
    let sample_video = std::path::Path::new(&created.folder_path)
        .join("video")
        .join("clip_teste.mp4");

    if let Some(ffmpeg) = &tools.ffmpeg {
        // Pick first available H.264/MP4 encoder across Windows, Linux, and macOS FFmpeg builds
        let encoders = Command::new(ffmpeg)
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
        // Generate a real 2-second 320x240 MP4 clip WITH audio using FFmpeg
        let status = Command::new(ffmpeg)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "color=c=blue:s=320x240:d=2",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2",
                "-c:v",
                vcodec,
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&sample_video)
            .status()
            .expect("run ffmpeg to generate sample clip");
        assert!(status.success(), "ffmpeg sample generation failed");

        let extra_cat = backend
            .create_category("Cortes")
            .expect("create second category");
        let snap_cats = backend.load_snapshot().expect("snapshot with categories");
        let first_cat_id = snap_cats.categories[0].id;

        let scanned = backend
            .scan_vault_folder(created.id, Some(first_cat_id))
            .expect("scan vault");
        assert_eq!(scanned, 1);

        let snap2 = backend.load_snapshot().expect("snapshot after scan");
        let vault_after = snap2
            .vaults
            .iter()
            .find(|v| v.id == created.id)
            .expect("created vault");
        assert!(vault_after.size_bytes > 0);
        assert_eq!(vault_after.asset_count, 1);

        let asset = snap2
            .assets
            .iter()
            .find(|a| a.vault_id == created.id)
            .expect("scanned asset");
        assert_eq!(asset.width, 320);
        assert_eq!(asset.height, 240);

        // End-to-end FFmpeg Trim + Crop test
        let edited = backend
            .edit_video(
                sample_video.clone(),
                "clip_cortado".into(),
                created.id,
                Some(extra_cat.id),
                Some(TrimRange::try_new(0.0, 1.0, asset.duration_secs).expect("valid trim")),
                Some(
                    CropRect::try_new(10, 10, 160, 160, Some(320), Some(240)).expect("valid crop"),
                ),
            )
            .expect("real ffmpeg edit_video must succeed");
        assert_eq!(edited.width, 160);
        assert_eq!(edited.height, 160);
        assert!(edited.size_bytes > 0);
        assert!(edited.file_path.contains("video"));

        // Extract MP3 audio from the video into <vault>/audio/
        let audio = backend
            .extract_asset_audio_mp3(asset.id)
            .expect("extract mp3 must succeed");
        assert_eq!(audio.format, "mp3");
        assert!(audio.size_bytes > 0);
        assert!(audio.file_path.contains("audio"));
        assert!(std::path::Path::new(&audio.file_path).is_file());

        // Extracting the same MP3 audio a 2nd time must be blocked
        assert!(
            backend.extract_asset_audio_mp3(asset.id).is_err(),
            "extracting the same video audio twice must be blocked"
        );

        // Move asset to another vault
        let target_vault = backend
            .create_vault("Destino Teste", None, "Target vault")
            .expect("create target vault");
        backend
            .move_asset(asset.id, target_vault.id)
            .expect("move asset");

        let snap3 = backend.load_snapshot().expect("snapshot after move");
        let moved = snap3
            .assets
            .iter()
            .find(|a| a.id == asset.id)
            .expect("moved");
        assert_eq!(moved.vault_id, target_vault.id);
        assert!(std::path::Path::new(&moved.file_path).is_file());
    }

    backend
        .delete_vault(created.id, VaultDeleteMode::AlsoRemoveDiskFiles)
        .expect("delete vault");
}

#[test]
fn desktop_enforces_three_hour_limit_and_60s_reels_split() {
    assert!(validate_duration(10_800.0).is_ok());
    assert!(validate_duration(10_801.0).is_err());

    let parts = plan_60s_splits(145.0).expect("2m25s splits into 3 parts");
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[2].duration_secs, 25.0);

    let trim = TrimRange::try_new(5.0, 25.0, 90.0).expect("valid trim");
    assert_eq!(trim.duration_secs(), 20.0);

    let crop = CropRect::try_new(0, 0, 720, 1280, Some(1080), Some(1920)).expect("valid crop");
    assert_eq!(crop.ffmpeg_filter(), "crop=720:1280:0:0");

    assert!(
        MediaPlatform::Instagram
            .validate_url("https://www.instagram.com/reel/XYZ/")
            .is_ok()
    );
}

#[test]
fn desktop_subfolders_depth_two_history_and_mcp_server() {
    let temp_dir = std::env::temp_dir().join(format!(
        "doclip_mcp_hist_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::create_dir_all(&temp_dir);
    let db_path = temp_dir.join("doclip_mcp.sqlite");
    let backend = DesktopBackend::boot(db_path).expect("boot desktop backend");

    // 1. Create parent vault 'games' and Level-2 subfolder inside it (max depth = 2)
    let games = backend
        .create_vault("games", None, "Games clips")
        .expect("create games vault");
    let gta6 = backend
        .create_vault_in_parent("gta6", Some(games.id), "GTA VI clips")
        .expect("create level-2 subfolder exports/games/gta6");
    assert_eq!(gta6.name, "games/gta6");
    assert!(
        std::path::Path::new(&gta6.folder_path)
            .join("video")
            .is_dir()
    );
    assert!(
        std::path::Path::new(&gta6.folder_path)
            .join("audio")
            .is_dir()
    );

    // Depth 3 must be rejected
    assert!(
        backend
            .create_vault_in_parent("trailer1", Some(gta6.id), "too deep")
            .is_err(),
        "level-3 nested folder must be rejected"
    );

    // 2. Activity History records vault_created automatically
    let hist = backend.list_history(50, None).expect("list history");
    assert!(
        hist.iter()
            .any(|h| h.action == "vault_created" && h.title == "games/gta6"),
        "expected vault_created history entry for games/gta6"
    );

    // 3. MCP JSON-RPC 2.0 protocol: initialize, tools/list, tools/call, resources/read
    let init_resp = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }),
    )
    .expect("initialize response");
    assert_eq!(init_resp["result"]["serverInfo"]["name"], "doclip-mcp");

    let list_resp = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        }),
    )
    .expect("tools/list response");
    let tools = list_resp["result"]["tools"]
        .as_array()
        .expect("tools array");
    assert_eq!(tools.len(), 29, "expected all 29 MCP tools");

    let res_list = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 20,
            "method": "resources/list",
            "params": {}
        }),
    )
    .expect("resources/list response");
    assert_eq!(
        res_list["result"]["resources"]
            .as_array()
            .expect("resources array")
            .len(),
        4,
        "expected 4 live MCP resources"
    );

    let call_create_cat = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "create_category",
                "arguments": { "name": "mcp tests 2026" }
            }
        }),
    )
    .expect("create_category call");
    assert_eq!(call_create_cat["result"]["isError"], false);
    let created_cat_json: serde_json::Value = serde_json::from_str(
        call_create_cat["result"]["content"][0]["text"]
            .as_str()
            .expect("cat text"),
    )
    .expect("parse cat json");
    let created_cat_id = created_cat_json["category"]["id"]
        .as_i64()
        .expect("created category id");

    // Rename category & create second vault + rename + set/clear cover via MCP
    let call_rename_cat = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 31,
            "method": "tools/call",
            "params": {
                "name": "rename_category",
                "arguments": { "category_id": created_cat_id, "new_name": "MCP RENAMED" }
            }
        }),
    )
    .expect("rename_category call");
    assert_eq!(call_rename_cat["result"]["isError"], false);

    let call_create_v2 = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 32,
            "method": "tools/call",
            "params": {
                "name": "create_vault",
                "arguments": { "name": "mcp_playlist", "description": "Created by MCP" }
            }
        }),
    )
    .expect("create_vault call");
    assert_eq!(call_create_v2["result"]["isError"], false);
    let v2_json: serde_json::Value = serde_json::from_str(
        call_create_v2["result"]["content"][0]["text"]
            .as_str()
            .expect("v2 text"),
    )
    .expect("parse v2 json");
    let v2_id = v2_json["vault"]["id"].as_i64().expect("v2 id");

    let call_rename_v2 = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 33,
            "method": "tools/call",
            "params": {
                "name": "rename_vault",
                "arguments": { "vault_id": v2_id, "new_name": "mcp_playlist_v2", "description": "Updated by MCP" }
            }
        }),
    )
    .expect("rename_vault call");
    assert_eq!(call_rename_v2["result"]["isError"], false);

    // Settings read + update + auto_logout_mins persistence via MCP
    let call_upd_cfg = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 34,
            "method": "tools/call",
            "params": {
                "name": "update_settings",
                "arguments": { "lang": "pt", "theme": "light", "auto_logout_mins": 15, "zoom_pct": 110 }
            }
        }),
    )
    .expect("update_settings call");
    assert_eq!(call_upd_cfg["result"]["isError"], false);
    let cfg_res = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 35,
            "method": "resources/read",
            "params": { "uri": "doclip://settings" }
        }),
    )
    .expect("read doclip://settings");
    let cfg_text = cfg_res["result"]["contents"][0]["text"]
        .as_str()
        .expect("settings text");
    assert!(cfg_text.contains("\"auto_logout_mins\": 15"));
    assert!(cfg_text.contains("\"display_profile\""));

    // Read doclip://stats live resource
    let stats_res = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 36,
            "method": "resources/read",
            "params": { "uri": "doclip://stats" }
        }),
    )
    .expect("read doclip://stats");
    let stats_text = stats_res["result"]["contents"][0]["text"]
        .as_str()
        .expect("stats text");
    assert!(stats_text.contains("\"playlists_count\""));
    assert!(stats_text.contains("\"compressed_count\""));

    // Delete asset guard must reject when confirm != true
    let blocked_del = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 37,
            "method": "tools/call",
            "params": {
                "name": "delete_asset",
                "arguments": { "asset_id": 999, "confirm": false }
            }
        }),
    )
    .expect("delete_asset blocked call");
    assert_eq!(blocked_del["result"]["isError"], true);

    // Delete vault & category via MCP
    let del_v2 = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 38,
            "method": "tools/call",
            "params": {
                "name": "delete_vault",
                "arguments": { "vault_id": v2_id, "transfer_to_vault_id": games.id, "remove_disk_files": true, "confirm": true }
            }
        }),
    )
    .expect("delete_vault call");
    assert_eq!(del_v2["result"]["isError"], false);

    let del_cat = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 39,
            "method": "tools/call",
            "params": {
                "name": "delete_category",
                "arguments": { "category_id": created_cat_id }
            }
        }),
    )
    .expect("delete_category call");
    assert_eq!(del_cat["result"]["isError"], false);

    let call_hist = app::services::mcp::handle_jsonrpc_request(
        &backend,
        &serde_json::json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "get_history",
                "arguments": { "limit": 20 }
            }
        }),
    )
    .expect("get_history call");
    let hist_text = call_hist["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert!(hist_text.contains("MCP TESTS 2026"));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn desktop_library_playlist_and_category_rename_move_and_transfer_delete() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("library-transfer-test.sqlite");
    let backend = DesktopBackend::boot(db_path).expect("boot backend");

    // 1. Create two playlists (vaults) and two custom categories
    let pl_a = backend
        .create_vault("playlist_alpha", None, "Alpha playlist")
        .expect("create playlist alpha");
    let pl_b = backend
        .create_vault("playlist_beta", None, "Beta playlist")
        .expect("create playlist beta");
    let cat_a = backend
        .create_category("clips alpha")
        .expect("create category alpha");
    let cat_b = backend
        .create_category("clips beta")
        .expect("create category beta");
    assert_eq!(cat_a.name, "CLIPS ALPHA");
    assert_eq!(cat_b.name, "CLIPS BETA");

    // 2. Rename playlist_alpha -> playlist_alpha_v2 and rename category CLIPS ALPHA -> CLIPS ALPHA V2
    backend
        .update_vault(pl_a.id, "playlist_alpha_v2", None, "Renamed alpha")
        .expect("rename playlist");
    let renamed_cat = backend
        .update_category(cat_a.id, "clips alpha v2")
        .expect("rename category");
    assert_eq!(renamed_cat.name, "CLIPS ALPHA V2");

    let snap_after_rename = backend.load_snapshot().expect("snapshot after rename");
    let pl_a_renamed = snap_after_rename
        .vaults
        .iter()
        .find(|v| v.id == pl_a.id)
        .expect("renamed playlist");
    assert_eq!(pl_a_renamed.name, "playlist_alpha_v2");

    // 3. Seed a real MP3 file inside playlist_alpha_v2/audio/ and scan it in
    let tools = backend.discover_tools();
    if let Some(ffmpeg) = &tools.ffmpeg {
        let sample_mp3 = std::path::Path::new(&pl_a_renamed.folder_path)
            .join("audio")
            .join("track_alpha_one.mp3");
        let status = Command::new(ffmpeg)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2",
                "-c:a",
                "libmp3lame",
            ])
            .arg(&sample_mp3)
            .status()
            .expect("generate sample mp3");
        assert!(status.success(), "ffmpeg mp3 generation failed");

        let scanned = backend
            .scan_vault_folder(pl_a.id, Some(cat_a.id))
            .expect("scan playlist_alpha_v2");
        assert_eq!(scanned, 1);

        // 4. Delete category CLIPS ALPHA V2 while transferring its item to CLIPS BETA
        let moved_cat = backend
            .delete_category(cat_a.id, Some(cat_b.id))
            .expect("transfer & delete category");
        assert_eq!(moved_cat, 1);

        // 5. Delete playlist_alpha_v2 while transferring its item to playlist_beta
        let moved_pl = backend
            .delete_vault_with_transfer(
                pl_a.id,
                Some(pl_b.id),
                VaultDeleteMode::AlsoRemoveDiskFiles,
            )
            .expect("transfer & delete playlist");
        assert_eq!(moved_pl, 1);

        let final_snap = backend.load_snapshot().expect("final snapshot");
        assert!(
            !final_snap.vaults.iter().any(|v| v.id == pl_a.id),
            "source playlist must be deleted"
        );
        assert!(
            !final_snap.categories.iter().any(|c| c.id == cat_a.id),
            "source category must be deleted"
        );
        let transferred = final_snap
            .assets
            .iter()
            .find(|a| a.title == "track_alpha_one")
            .expect("transferred track must survive deletion");
        assert_eq!(transferred.vault_id, pl_b.id);
        assert_eq!(transferred.category_id, Some(cat_b.id));
        assert!(
            std::path::Path::new(&transferred.file_path).is_file(),
            "transferred file must physically exist in destination playlist audio/ dir"
        );
    } else {
        // Without ffmpeg, still verify transfer-delete works cleanly on empty playlist/category
        backend
            .delete_category(cat_a.id, Some(cat_b.id))
            .expect("delete empty category");
        backend
            .delete_vault_with_transfer(
                pl_a.id,
                Some(pl_b.id),
                VaultDeleteMode::AlsoRemoveDiskFiles,
            )
            .expect("delete empty playlist");
    }

    // 6. Playlist cover image validation, import, persistence, and removal
    let mut png_512 = Vec::with_capacity(32);
    png_512.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    png_512.extend_from_slice(&13u32.to_be_bytes());
    png_512.extend_from_slice(b"IHDR");
    png_512.extend_from_slice(&512u32.to_be_bytes());
    png_512.extend_from_slice(&512u32.to_be_bytes());
    png_512.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);

    let (updated_v, info) = backend
        .set_vault_cover_from_bytes(pl_b.id, &png_512)
        .expect("512x512 PNG cover accepted");
    assert_eq!((info.width, info.height), (512, 512));
    assert!(std::path::Path::new(&updated_v.cover_image_path).is_file());

    // Reject too-small 128x128 cover
    let mut png_small = png_512.clone();
    png_small[16..20].copy_from_slice(&128u32.to_be_bytes());
    png_small[20..24].copy_from_slice(&128u32.to_be_bytes());
    assert!(
        backend
            .set_vault_cover_from_bytes(pl_b.id, &png_small)
            .is_err()
    );

    backend
        .clear_vault_cover(pl_b.id)
        .expect("clear playlist cover");
    let snap_after_clear = backend.load_snapshot().expect("snap after clear");
    let pl_b_after = snap_after_clear
        .vaults
        .iter()
        .find(|v| v.id == pl_b.id)
        .expect("pl_b present");
    assert!(pl_b_after.cover_image_path.is_empty());

    // 7. Upload without playlist (falls back to exports/outros/) + auto-compress + batch skip already-compressed
    if let Some(ffmpeg) = backend.discover_tools().ffmpeg {
        let upload_src = tmp.path().join("sample_upload_clip.mkv");
        let st = std::process::Command::new(&ffmpeg)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=2:size=320x240:rate=15",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2",
                "-c:v",
                "libopenh264",
                "-c:a",
                "aac",
            ])
            .arg(&upload_src)
            .status()
            .expect("generate mkv sample");
        if st.success() && upload_src.is_file() {
            let uploaded = backend
                .import_local_media(&upload_src, Some("uploaded_no_playlist"), None, None)
                .expect("upload mkv without playlist -> outros");
            assert_eq!(uploaded.vault_name, "outros");
            assert_eq!(uploaded.format, "mp4");
            assert!(
                uploaded.compressed,
                "uploaded video must be marked compressed"
            );

            // Batch compress must skip already-compressed assets!
            let batch = backend
                .compress_uncompressed_assets(Some(uploaded.vault_id))
                .expect("batch compress outros");
            assert!(batch.skipped_already_compressed >= 1);
            assert_eq!(batch.compressed_count, 0);
        }
    }

    // 8. Auto-logout default (30 min) + persistence + First-time setup account creation + 5 backup codes
    let prefs = backend.load_prefs().expect("load default prefs");
    assert_eq!(prefs.auto_logout_mins, 30);
    assert_eq!(prefs.volume_pct, 85);
    let mut updated_prefs = prefs;
    updated_prefs.auto_logout_mins = 15;
    updated_prefs.volume_pct = 130;
    updated_prefs.accent = app::domain::AccentColor::Orange;
    backend
        .save_prefs(&updated_prefs)
        .expect("save auto_logout_mins");
    let reloaded = backend.load_prefs().expect("reload prefs");
    assert_eq!(reloaded.auto_logout_mins, 15);
    assert_eq!(reloaded.volume_pct, 100);
    assert_eq!(reloaded.accent, app::domain::AccentColor::Orange);

    // Reject weak password & short username
    assert!(backend.register_user_account("abc", "Strong1!").is_err());
    assert!(
        backend
            .register_user_account("joao_dev", "weakpass")
            .is_err()
    );

    let created = backend
        .register_user_account("Joao_Dev", "MyClip#2026")
        .expect("register strong user");
    assert_eq!(created.session.username, "joao_dev");
    assert_eq!(created.backup_codes.len(), 5);
    assert!(
        backend
            .load_prefs()
            .expect("setup completed")
            .setup_completed
    );

    // Recover password using 1 of the 5 backup codes (single-use)
    let first_code = &created.backup_codes[0];
    let recovered = backend
        .reset_password_with_backup_code("joao_dev", first_code, "NewClip$2027")
        .expect("recover password with valid backup code");
    assert_eq!(recovered.username, "joao_dev");

    // Reusing the exact same backup code must be rejected
    assert!(
        backend
            .reset_password_with_backup_code("joao_dev", first_code, "Another$2028")
            .is_err()
    );

    // New password authenticates cleanly
    let users = backend.list_users().expect("list users");
    assert!(app::auth::authenticate_with_users("joao_dev", "NewClip$2027", &users).is_some());

    // 9. Fresh install starts with NO saved login; Remember credentials encrypts/clears cleanly
    assert!(backend.load_saved_login().is_none());
    backend
        .save_saved_login("joao_dev", "NewClip$2027")
        .expect("save remembered credentials");
    let saved = backend
        .load_saved_login()
        .expect("load remembered credentials");
    assert_eq!(saved.username, "joao_dev");
    assert_eq!(saved.password, "NewClip$2027");
    backend.clear_saved_login().expect("clear saved login");
    assert!(backend.load_saved_login().is_none());

    // 10. 100% Offline 2FA (Google Authenticator TOTP + QR + Backup Code fallback)
    assert!(
        !backend
            .is_totp_enabled("joao_dev")
            .expect("totp disabled initially")
    );
    let setup = app::auth::build_totp_setup("joao_dev").expect("build offline 2fa setup");
    assert!(setup.qr_svg.contains("<svg "));
    // Invalid verification code must not activate 2FA
    assert!(
        backend
            .enable_user_totp("joao_dev", &setup.secret_base32, "000000")
            .is_err()
    );
    assert!(!backend.is_totp_enabled("joao_dev").expect("still disabled"));

    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_secs();
    let live_code = app::auth::totp_code_at(&setup.secret_base32, now_secs).expect("live totp");
    backend
        .enable_user_totp("joao_dev", &setup.secret_base32, &live_code)
        .expect("enable offline 2fa");
    assert!(backend.is_totp_enabled("joao_dev").expect("totp enabled"));

    // The code that turned 2FA on is used: the sign-in takes the next one and rejects an invalid one
    assert!(
        !backend
            .verify_user_totp_or_backup("joao_dev", &live_code)
            .expect("reject the used code")
    );
    let next_code = app::auth::totp_code_at(&setup.secret_base32, now_secs + 30).expect("next");
    assert!(
        backend
            .verify_user_totp_or_backup("joao_dev", &next_code)
            .expect("verify live code")
    );
    assert!(
        !backend
            .verify_user_totp_or_backup("joao_dev", "999999")
            .expect("reject invalid code")
    );
    // Backup code fallback also works if the authenticator phone is lost
    let second_backup = &created.backup_codes[1];
    assert!(
        backend
            .verify_user_totp_or_backup("joao_dev", second_backup)
            .expect("backup fallback succeeds")
    );
    assert!(
        !backend
            .verify_user_totp_or_backup("joao_dev", second_backup)
            .expect("consumed backup code cannot be reused")
    );

    // Disabling 2FA rejects wrong credentials and succeeds with valid password
    assert!(backend.disable_user_totp("joao_dev", "wrongpass").is_err());
    backend
        .disable_user_totp("joao_dev", "NewClip$2027")
        .expect("disable 2fa with password");
    assert!(!backend.is_totp_enabled("joao_dev").expect("totp disabled"));

    // 11. 1366x768 monitor window harmony and the fit of the video screens
    let (win_w, win_h) = app::domain::DisplayProfile::initial_window_size(1366, 728);
    assert!(
        win_w <= 1338.0 && win_h <= 676.0,
        "window ({win_w}x{win_h}) must leave room for OS frame on 1366x728"
    );
    // Edit and 60 Seconds keep their form beside the video, even at 120% zoom.
    let view = app::domain::DisplayProfile::for_window(1366, 728, 1366, 768).view(120, false);
    let form = view.aside.clamp(300.0, 420.0);
    assert!(
        view.width - view.side - view.pad * 3.0 - form >= 560.0,
        "{view:?}"
    );
}
