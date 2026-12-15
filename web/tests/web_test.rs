use app::auth;
use app::domain::{DEFAULT_CATEGORIES, DEFAULT_VAULTS, MediaPlatform};
use app::store::{self, NewAssetRecord, VaultDeleteMode};
use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _};
use serde_json::json;

#[tokio::test]
async fn seeds_default_user_categories_and_vaults_and_serves_inertia_and_api() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("memevault-test.sqlite");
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

            // 1. Default user alex / alex123
            let users = store::list_users().await?;
            assert!(
                auth::authenticate_with_users("alex", "alex123", &users).is_some(),
                "seeded user alex/alex123 must authenticate"
            );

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

            // 3. Vault CRUD (snake_case enforcement) & Move asset between folders
            let v1 = store::create_vault("Memes Zap", None, "Grupo", &vault_root).await?;
            assert_eq!(v1.name, "memes_zap");
            let v2 = store::create_vault("Edicao YT", None, "Cortes", &vault_root).await?;
            assert_eq!(v2.name, "edicao_yt");

            let fake_mp4 = std::path::Path::new(&v1.folder_path)
                .join("video")
                .join("risada.mp4");
            std::fs::write(&fake_mp4, vec![0u8; 4096]).expect("write fake mp4");

            let asset_id = store::create_asset(&NewAssetRecord {
                vault_id: v1.id,
                category_id: Some(snap.categories[0].id),
                title: "Risada Epica".into(),
                file_name: "risada.mp4".into(),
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
    let js_resp = application.get("/assets/app.js").await;
    js_resp.assert_ok();

    let css_resp = application.get("/assets/app.css").await;
    css_resp.assert_ok();

    let login_resp = application.get("/login").await;
    login_resp.assert_ok();

    let state_resp = application.get("/api/v1/state").await;
    state_resp.assert_ok();
    let state_json: serde_json::Value = state_resp.json();
    assert_eq!(state_json["categories"].as_array().map(Vec::len), Some(6));

    let svg_resp = application.get("/logo.svg").await;
    svg_resp.assert_ok();

    // 5. Rejects invalid platform URL via API
    let bad_dl = application
        .post("/api/v1/downloads")
        .json(json!({
            "platform": "youtube",
            "url": "https://tiktok.com/@x/video/1",
            "custom_name": "teste",
            "format": "mp4",
            "vault_id": 1
        }))
        .await;
    bad_dl.assert_unprocessable();

    // 6. Rejects empty custom_name (filename is mandatory)
    let missing_name = application
        .post("/api/v1/downloads")
        .json(json!({
            "platform": "youtube",
            "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "custom_name": "   ",
            "format": "mp4",
            "vault_id": 1
        }))
        .await;
    missing_name.assert_unprocessable();

    // 7. Persists zoom, fullscreen, auto_upgrade and lang via /api/v1/prefs
    let prefs_put = application
        .put("/api/v1/prefs")
        .json(json!({
            "zoom_pct": 120,
            "fullscreen": true,
            "auto_upgrade": false,
            "lang": "pt"
        }))
        .await;
    prefs_put.assert_ok();
    let prefs_json: serde_json::Value = prefs_put.json();
    assert_eq!(prefs_json["prefs"]["zoom_pct"], 120);
    assert_eq!(prefs_json["prefs"]["fullscreen"], true);
    assert_eq!(prefs_json["prefs"]["auto_upgrade"], false);
    assert_eq!(prefs_json["prefs"]["lang"], "pt");
}
