use app::auth;
use app::domain::{DEFAULT_CATEGORIES, DEFAULT_VAULTS, MediaPlatform};
use app::store::{self, NewAssetRecord, VaultDeleteMode};
use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _};
use serde_json::json;

#[tokio::test]
async fn seeds_default_user_categories_and_vaults_and_serves_inertia_and_api() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("doclip-test.sqlite");
    let vault_root = tmp.path().join("vaults");
    let db_url = store::sqlite_url_for_path(&db_path);

    let application = app::app::configure_for_sqlite(&db_url, &db_path).create();
    application.boot().await.expect("boot app");

    let migrate = application.command("migrate --force").await;
    assert_eq!(
        migrate.exit_code(),
        0,
        "migrate failed: {}",
        migrate.error_output()
    );

    application
        .scope(async || {
            store::configure_sqlite_pragmas().await?;
            store::ensure_seeded(&vault_root).await?;

            // 1. No account comes with the app
            let users = store::list_users().await?;
            assert!(users.is_empty(), "no ready-made account");
            assert!(
                auth::authenticate_with_users("alex", auth::OLD_PUBLIC_PASSWORD, &users).is_none()
            );
            store::register_user_account("web_owner", "Web#Owner2026").await?;

            // 2. Exact 6 initial categories + 7 snake_case default vaults with video/ and audio/
            let snap = store::load_snapshot().await?;
            let cat_names: Vec<&str> = snap.categories.iter().map(|c| c.name.as_str()).collect();
            for (expected, _, _) in DEFAULT_CATEGORIES {
                assert!(
                    cat_names.contains(expected),
                    "missing default category {expected}"
                );
            }
            for (expected_vault, _) in DEFAULT_VAULTS {
                let vault = snap
                    .vaults
                    .iter()
                    .find(|v| v.name == *expected_vault)
                    .unwrap_or_else(|| panic!("missing default vault {expected_vault}"));
                assert!(
                    std::path::Path::new(&vault.folder_path)
                        .join("video")
                        .is_dir()
                );
                assert!(
                    std::path::Path::new(&vault.folder_path)
                        .join("audio")
                        .is_dir()
                );
            }

            // 3. Vault CRUD (snake_case, no auto-created categories) & Move asset between folders
            let v1 = store::create_vault("Memes Zap", None, "Grupo", &vault_root).await?;
            assert_eq!(v1.name, "memes_zap");
            let v2 = store::create_vault("Edicao YT", None, "Cortes", &vault_root).await?;
            assert_eq!(v2.name, "edicao_yt");
            let snap_after_vaults = store::load_snapshot().await?;
            assert!(
                snap_after_vaults.categories.is_empty(),
                "creating playlists must not auto-create categories"
            );
            let _ = store::create_category("MEMES ZAP").await?;
            let _ = store::create_category("EDICAO YT").await?;
            let snap_linked = store::load_snapshot().await?;
            assert!(snap_linked.categories.iter().any(|c| c.name == "MEMES ZAP"));
            assert!(snap_linked.categories.iter().any(|c| c.name == "EDICAO YT"));

            let fake_mp4 = std::path::Path::new(&v1.folder_path)
                .join("video")
                .join("risada_epica.mp4");
            std::fs::write(&fake_mp4, vec![0u8; 4096]).expect("write fake mp4");

            let asset_id = store::create_asset(&NewAssetRecord {
                vault_id: v1.id,
                category_id: Some(snap_linked.categories[0].id),
                title: "risada_epica".into(),
                file_name: "risada_epica.mp4".into(),
                file_path: fake_mp4.to_string_lossy().to_string(),
                format: "mp4".into(),
                platform: MediaPlatform::YouTube.as_str().into(),
                source_url: "https://youtube.com/shorts/abc".into(),
                duration_secs: 15.0,
                width: 1080,
                height: 1920,
                size_bytes: 4096,
                thumbnail_path: String::new(),
            })
            .await?;

            // Global duplicate asset name across different vaults/categories must be blocked
            let dup_res = store::create_asset(&NewAssetRecord {
                vault_id: v2.id,
                category_id: Some(snap_linked.categories[1].id),
                title: "risada_epica".into(),
                file_name: "risada_epica.mp4".into(),
                file_path: fake_mp4.to_string_lossy().to_string(),
                format: "mp4".into(),
                platform: MediaPlatform::YouTube.as_str().into(),
                source_url: String::new(),
                duration_secs: 15.0,
                width: 1080,
                height: 1920,
                size_bytes: 4096,
                thumbnail_path: String::new(),
            })
            .await;
            assert!(dup_res.is_err(), "duplicate asset name must be rejected");

            store::move_asset(asset_id, v2.id).await?;
            let moved = store::find_asset(asset_id)
                .await?
                .expect("asset after move");
            assert_eq!(moved.vault_id, v2.id);
            assert!(std::path::Path::new(&moved.file_path).is_file());
            assert_eq!(moved.size_bytes, 4096);

            let snap_after = store::load_snapshot().await?;
            let v2_after = snap_after
                .vaults
                .iter()
                .find(|v| v.id == v2.id)
                .expect("v2");
            assert!(v2_after.size_bytes >= 4096);

            store::delete_vault(v1.id, VaultDeleteMode::AlsoRemoveDiskFiles).await?;
            Ok::<(), laravel::Error>(())
        })
        .await
        .expect("store checks");

    // 4. HTTP checks: embedded assets, login page, and API state
    let session = json!({ "auth_user": { "username": "web_owner", "is_admin": true } });
    let js_resp = application.get("/assets/app.js").await;
    js_resp.assert_ok();

    let css_resp = application.get("/assets/app.css").await;
    css_resp.assert_ok();

    let login_resp = application.get("/login").await;
    login_resp.assert_ok();

    let state_resp = application
        .get("/api/v1/state")
        .with_session(&session)
        .await;
    state_resp.assert_ok();
    let state_json: serde_json::Value = state_resp.json();
    assert!(
        state_json["categories"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0)
            >= 2
    );

    let png_resp = application.get("/logo.png").await;
    png_resp.assert_ok();

    let fav_resp = application.get("/favicon.ico").await;
    fav_resp.assert_ok();

    // Category API: UPPERCASE alphanumeric, rejects special chars and duplicates
    let cat_ok = application
        .post("/api/v1/categories")
        .with_session(&session)
        .json(json!({ "name": "novos memes 2026" }))
        .await;
    cat_ok.assert_created();
    let cat_json: serde_json::Value = cat_ok.json();
    assert_eq!(cat_json["category"]["name"], "NOVOS MEMES 2026");

    let cat_bad = application
        .post("/api/v1/categories")
        .with_session(&session)
        .json(json!({ "name": "invalido@2026!" }))
        .await;
    cat_bad.assert_unprocessable();

    let cat_dup = application
        .post("/api/v1/categories")
        .with_session(&session)
        .json(json!({ "name": "NOVOS MEMES 2026" }))
        .await;
    cat_dup.assert_unprocessable();

    // 5. Rejects invalid platform URL via API
    let valid_vault_id = state_json["vaults"][0]["id"]
        .as_i64()
        .expect("at least one vault exists");
    let bad_dl = application
        .post("/api/v1/downloads")
        .with_session(&session)
        .json(json!({
            "platform": "youtube",
            "url": "https://tiktok.com/@x/video/1",
            "custom_name": "teste",
            "format": "mp4",
            "vault_id": valid_vault_id
        }))
        .await;
    bad_dl.assert_unprocessable();

    // Without a named site the link tells it, and a link of no supported site is refused
    for route in [
        "/api/v1/downloads",
        "/api/v1/downloads/start",
        "/api/v1/downloads/probe",
    ] {
        application
            .post(route)
            .with_session(&session)
            .json(json!({
                "url": "https://127.0.0.1/watch?v=1",
                "custom_name": "teste",
                "format": "mp4",
                "vault_id": valid_vault_id
            }))
            .await
            .assert_unprocessable();
    }
    let known_site = application
        .post("/api/v1/downloads")
        .with_session(&session)
        .json(json!({
            "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "custom_name": "   ",
            "vault_id": valid_vault_id
        }))
        .await;
    known_site.assert_unprocessable();
    assert!(
        !known_site.json().to_string().contains("YouTube"),
        "the site was recognised, so only the name is refused: {}",
        known_site.json()
    );

    // Saved links to the page of each site lead to the single download page, query and all
    application
        .get("/download/tiktok?url=https%3A%2F%2Fexample.com")
        .with_session(&session)
        .await
        .assert_redirect()
        .assert_header("location", "/download?url=https%3A%2F%2Fexample.com");

    // 6. Rejects empty custom_name (filename is mandatory)
    let missing_name = application
        .post("/api/v1/downloads")
        .with_session(&session)
        .json(json!({
            "platform": "youtube",
            "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "custom_name": "   ",
            "format": "mp4",
            "vault_id": valid_vault_id
        }))
        .await;
    missing_name.assert_unprocessable();

    // 7. Persists zoom, fullscreen, auto_upgrade and lang via /api/v1/prefs
    let prefs_put = application
        .put("/api/v1/prefs")
        .with_session(&session)
        .json(json!({
            "zoom_pct": 120,
            "fullscreen": true,
            "auto_upgrade": false,
            "lang": "pt",
            "volume_pct": 180,
            "repeat": true,
            "accent": "purple"
        }))
        .await;
    prefs_put.assert_ok();
    let prefs_json: serde_json::Value = prefs_put.json();
    assert_eq!(prefs_json["prefs"]["zoom_pct"], 120);
    assert_eq!(prefs_json["prefs"]["fullscreen"], true);
    assert_eq!(prefs_json["prefs"]["auto_upgrade"], false);
    assert_eq!(prefs_json["prefs"]["lang"], "pt");
    assert_eq!(prefs_json["prefs"]["volume_pct"], 100);
    assert_eq!(prefs_json["prefs"]["accent"], "purple");

    // An update that changes nothing answers with what was stored.
    let prefs_stored = application
        .put("/api/v1/prefs")
        .with_session(&session)
        .json(json!({}))
        .await;
    prefs_stored.assert_ok();
    let stored_json: serde_json::Value = prefs_stored.json();
    assert_eq!(stored_json["prefs"]["repeat"], true);

    // 8. Subfolder creation (max 2 levels) + History API
    let games_create = application
        .post("/api/v1/vaults")
        .with_session(&session)
        .json(json!({
            "name": "games",
            "description": "Games parent folder"
        }))
        .await;
    games_create.assert_created();
    let games_json: serde_json::Value = games_create.json();
    let games_id = games_json["vault"]["id"].as_i64().expect("games vault id");

    let sub_ok = application
        .post("/api/v1/vaults")
        .with_session(&session)
        .json(json!({
            "name": "gta6",
            "parent_vault_id": games_id,
            "description": "GTA 6 subfolder"
        }))
        .await;
    sub_ok.assert_created();
    let sub_json: serde_json::Value = sub_ok.json();
    assert_eq!(sub_json["vault"]["name"], "games/gta6");
    let sub_id = sub_json["vault"]["id"].as_i64().expect("subfolder id");

    // Level 3 must be rejected
    let sub_too_deep = application
        .post("/api/v1/vaults")
        .with_session(&session)
        .json(json!({
            "name": "trailer",
            "parent_vault_id": sub_id,
            "description": "depth 3 not allowed"
        }))
        .await;
    sub_too_deep.assert_unprocessable();

    // History API returns recorded actions
    let hist_resp = application
        .get("/api/v1/history")
        .with_session(&session)
        .await;
    hist_resp.assert_ok();
    let hist_json: serde_json::Value = hist_resp.json();
    let entries = hist_json["entries"].as_array().expect("entries array");
    assert!(
        entries
            .iter()
            .any(|e| e["action"] == "vault_created" && e["title"] == "games/gta6")
    );

    // 9. History preserves download source_url and accurately tracks live asset existence
    let dl_url = "https://www.youtube.com/shorts/abc12345678";
    let dl_asset_id = application
        .scope(async || {
            let sub_vault = store::find_vault(sub_id).await?.expect("sub vault");
            let video_dir = std::path::Path::new(&sub_vault.folder_path).join("video");
            std::fs::create_dir_all(&video_dir).expect("create video dir");
            let media_file = video_dir.join("hist_clip_test.mp4");
            std::fs::write(&media_file, vec![0u8; 2048]).expect("write test clip");
            let aid = store::create_asset(&NewAssetRecord {
                vault_id: sub_id,
                category_id: None,
                title: "hist_clip_test".into(),
                file_name: "hist_clip_test.mp4".into(),
                file_path: media_file.to_string_lossy().to_string(),
                format: "mp4".into(),
                platform: "youtube".into(),
                source_url: dl_url.into(),
                duration_secs: 15.0,
                width: 1080,
                height: 1920,
                size_bytes: 2048,
                thumbnail_path: String::new(),
            })
            .await?;

            let before_del = store::list_history(50, Some("download_completed")).await?;
            let dl_entry = before_del
                .iter()
                .find(|h| h.title == "hist_clip_test.mp4")
                .expect("download history entry");
            assert_eq!(dl_entry.source_url, dl_url);
            assert_eq!(dl_entry.asset_id, Some(aid));
            assert_eq!(dl_entry.vault_id, Some(sub_id));
            assert!(dl_entry.asset_exists);

            store::delete_asset(aid).await?;

            let after_del = store::list_history(50, Some("download_completed")).await?;
            let dl_entry_after = after_del
                .iter()
                .find(|h| h.title == "hist_clip_test.mp4")
                .expect("download history entry remains after delete");
            assert_eq!(dl_entry_after.source_url, dl_url);
            assert!(!dl_entry_after.asset_exists);
            Ok::<i64, laravel::Error>(aid)
        })
        .await
        .expect("history source_url & existence checks");
    assert!(dl_asset_id > 0);

    // 7. Library route & Playlists/Categories rename + bulk-move + transfer-delete API endpoints
    let lib_redirect = application.get("/biblioteca").await;
    assert!(
        lib_redirect.status().is_redirection() || lib_redirect.status().is_success(),
        "GET /biblioteca should redirect unauthenticated or render Inertia"
    );

    let pl_src_resp = application
        .post("/api/v1/vaults")
        .with_session(&session)
        .json(json!({ "name": "pl_origem", "description": "Origem" }))
        .await;
    pl_src_resp.assert_created();
    let pl_src_id = pl_src_resp.json()["vault"]["id"]
        .as_i64()
        .expect("pl_src_id");

    let pl_dst_resp = application
        .post("/api/v1/vaults")
        .with_session(&session)
        .json(json!({ "name": "pl_destino", "description": "Destino" }))
        .await;
    pl_dst_resp.assert_created();
    let pl_dst_id = pl_dst_resp.json()["vault"]["id"]
        .as_i64()
        .expect("pl_dst_id");

    let cat_src_resp = application
        .post("/api/v1/categories")
        .with_session(&session)
        .json(json!({ "name": "cat origem" }))
        .await;
    cat_src_resp.assert_created();
    let cat_src_id = cat_src_resp.json()["category"]["id"]
        .as_i64()
        .expect("cat_src_id");

    let cat_dst_resp = application
        .post("/api/v1/categories")
        .with_session(&session)
        .json(json!({ "name": "cat destino" }))
        .await;
    cat_dst_resp.assert_created();
    let cat_dst_id = cat_dst_resp.json()["category"]["id"]
        .as_i64()
        .expect("cat_dst_id");

    let cat_ren_resp = application
        .put(format!("/api/v1/categories/{cat_src_id}"))
        .with_session(&session)
        .json(json!({ "name": "cat renomeada" }))
        .await;
    cat_ren_resp.assert_ok();
    assert_eq!(cat_ren_resp.json()["category"]["name"], "CAT RENOMEADA");

    // Seed an audio track inside pl_origem + cat_src_id, then transfer-delete both
    let transferred_aid = application
        .scope(async || {
            let v_src = store::find_vault(pl_src_id).await?.expect("pl_src");
            let mp3 = std::path::Path::new(&v_src.folder_path)
                .join("audio")
                .join("audio_biblioteca_api.mp3");
            std::fs::write(&mp3, vec![0u8; 1024]).expect("write mp3");
            store::create_asset(&NewAssetRecord {
                vault_id: pl_src_id,
                category_id: Some(cat_src_id),
                title: "audio_biblioteca_api".into(),
                file_name: "audio_biblioteca_api.mp3".into(),
                file_path: mp3.to_string_lossy().to_string(),
                format: "mp3".into(),
                platform: "local".into(),
                source_url: String::new(),
                duration_secs: 12.0,
                width: 0,
                height: 0,
                size_bytes: 1024,
                thumbnail_path: String::new(),
            })
            .await
        })
        .await
        .expect("seed audio asset");

    let del_cat_resp = application
        .delete(format!(
            "/api/v1/categories/{cat_src_id}?target_category_id={cat_dst_id}"
        ))
        .with_session(&session)
        .await;
    del_cat_resp.assert_ok();
    assert_eq!(del_cat_resp.json()["moved"], 1);

    let del_vault_resp = application
        .delete(format!(
            "/api/v1/vaults/{pl_src_id}?delete_disk=true&target_vault_id={pl_dst_id}"
        ))
        .with_session(&session)
        .await;
    del_vault_resp.assert_ok();
    assert_eq!(del_vault_resp.json()["moved"], 1);

    application
        .scope(async || {
            let survived = store::find_asset(transferred_aid)
                .await?
                .expect("asset survived transfer-delete");
            assert_eq!(survived.vault_id, pl_dst_id);
            assert_eq!(survived.category_id, Some(cat_dst_id));
            assert!(std::path::Path::new(&survived.file_path).is_file());

            // Verify playlist cover import + validation
            let mut png_512 = Vec::with_capacity(32);
            png_512.extend_from_slice(b"\x89PNG\r\n\x1a\n");
            png_512.extend_from_slice(&13u32.to_be_bytes());
            png_512.extend_from_slice(b"IHDR");
            png_512.extend_from_slice(&512u32.to_be_bytes());
            png_512.extend_from_slice(&512u32.to_be_bytes());
            png_512.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
            let (with_cover, info) = store::set_vault_cover_from_bytes(pl_dst_id, &png_512).await?;
            assert_eq!((info.width, info.height), (512, 512));
            assert!(std::path::Path::new(&with_cover.cover_image_path).is_file());
            Ok::<(), laravel::Error>(())
        })
        .await
        .expect("verify transferred asset and cover");

    let cover_resp = application
        .get(format!("/vault-cover/{pl_dst_id}"))
        .with_session(&session)
        .await;
    cover_resp.assert_ok();

    let clear_cover_resp = application
        .delete(format!("/api/v1/vaults/{pl_dst_id}/cover"))
        .with_session(&session)
        .await;
    clear_cover_resp.assert_ok();

    // 8. Auto-logout default (30 min) & API persistence + Register (strong password + 5 backup codes) + Backup Code Recovery
    let prefs_get = application
        .get("/api/v1/prefs")
        .with_session(&session)
        .await;
    prefs_get.assert_ok();
    assert_eq!(prefs_get.json()["prefs"]["auto_logout_mins"], 30);

    let prefs_put = application
        .put("/api/v1/prefs")
        .with_session(&session)
        .json(json!({ "auto_logout_mins": 60 }))
        .await;
    prefs_put.assert_ok();
    assert_eq!(prefs_put.json()["prefs"]["auto_logout_mins"], 60);

    // Reject weak password on POST /register
    let weak_reg = application
        .post("/register")
        .json(json!({ "username": "webuser", "password": "simplepassword" }))
        .await;
    assert_eq!(weak_reg.status().as_u16(), 422);

    // Accept strong password and issue 5 backup codes
    let good_reg = application
        .post("/register")
        .json(json!({ "username": "WebUser_1", "password": "ClipVault#99" }))
        .await;
    good_reg.assert_created();
    let reg_json: serde_json::Value = good_reg.json();
    assert_eq!(reg_json["session"]["username"], "webuser_1");
    let codes = reg_json["backup_codes"].as_array().expect("5 backup codes");
    assert_eq!(codes.len(), 5);
    let code_1 = codes[0].as_str().expect("first code").to_string();

    // Recover password using code #1 (single-use)
    let rec_ok = application
        .post("/recover-password")
        .json(json!({
            "username": "webuser_1",
            "backup_code": code_1,
            "new_password": "NewVault@2026"
        }))
        .await;
    rec_ok.assert_ok();

    // Reusing code #1 must fail with 422
    let rec_reuse = application
        .post("/recover-password")
        .json(json!({
            "username": "webuser_1",
            "backup_code": code_1,
            "new_password": "ThirdVault!2027"
        }))
        .await;
    assert_eq!(rec_reuse.status().as_u16(), 422);

    // History exports: all 5 formats (.txt, .csv, .json, .xlsx, .pdf) work with session; unknown fails 422
    for (fmt, prefix) in [
        ("txt", "DoClip"),
        ("csv", "\u{feff}Date/Time"),
        ("json", "{"),
        ("xlsx", "PK"),
        ("pdf", "%PDF-1.4"),
    ] {
        let res = application
            .get(format!("/api/v1/history/export?format={fmt}"))
            .with_session(&session)
            .await;
        res.assert_ok();
        assert!(
            res.text().starts_with(prefix),
            "history export {fmt} must start with {prefix:?}"
        );
    }
    application
        .get("/api/v1/history/export?format=docx")
        .with_session(&session)
        .await
        .assert_unprocessable();

    // Playlist archive export: .zip returns a valid ZIP archive, invalid format returns 422
    let zip_res = application
        .get(format!("/api/v1/vaults/{valid_vault_id}/export?format=zip"))
        .with_session(&session)
        .await;
    zip_res.assert_ok();
    assert!(
        zip_res.text().starts_with("PK"),
        "vault zip export must start with PK signature"
    );
    application
        .get(format!("/api/v1/vaults/{valid_vault_id}/export?format=7z"))
        .with_session(&session)
        .await
        .assert_unprocessable();
}
