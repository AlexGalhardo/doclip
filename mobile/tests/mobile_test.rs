use app::auth;
use app::domain::{
    DEFAULT_CATEGORIES, DEFAULT_VAULTS, MediaPlatform, plan_60s_splits, validate_duration,
};
use app::mobile::{MobileBackend, build_split_part_rows, matches_history_filter};

#[test]
fn mobile_backend_boots_seeds_default_user_categories_and_vaults() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("mobile-test.sqlite");
    let backend = MobileBackend::boot(db_path).expect("mobile backend boot");

    let users = backend.list_users().expect("users");
    assert!(
        auth::authenticate_with_users("alex", "alex123", &users).is_some(),
        "default user alex / alex123 must authenticate on mobile"
    );

    let snap = backend.load_snapshot().expect("snapshot");
    assert_eq!(snap.categories.len(), DEFAULT_CATEGORIES.len());
    for (expected_vault, _) in DEFAULT_VAULTS {
        assert!(
            snap.vaults.iter().any(|v| v.name == *expected_vault),
            "missing default vault {expected_vault}"
        );
    }

    backend.create_vault("Reels Celular").expect("create vault");
    let snap2 = backend.load_snapshot().expect("snapshot after create");
    assert!(snap2.vaults.iter().any(|v| v.name == "reels_celular"));
    assert!(snap2.categories.iter().any(|c| c.name == "REELS CELULAR"));

    let created_cat = backend
        .create_category("cortes top 2026")
        .expect("create category");
    assert_eq!(created_cat, "CORTES TOP 2026");
    assert!(backend.create_category("bad@cat!").is_err());

    assert!(validate_duration(600.0).is_ok());
    assert!(validate_duration(601.0).is_err());
    assert_eq!(plan_60s_splits(145.0).expect("split 2m25s").len(), 3);
    assert_eq!(
        MediaPlatform::detect_from_url("https://www.tiktok.com/@user/video/123"),
        Some(MediaPlatform::TikTok)
    );
}

#[test]
fn mobile_history_filters_and_60s_split_rows_match_domain_rules() {
    assert!(matches_history_filter("download_completed", "all"));
    assert!(matches_history_filter("download_completed", "download"));
    assert!(!matches_history_filter("download_completed", "delete"));
    assert!(matches_history_filter("video_edited", "edit"));
    assert!(matches_history_filter("asset_renamed", "edit"));
    assert!(matches_history_filter("video_split_60s", "split60"));
    assert!(matches_history_filter("vault_created", "vault"));
    assert!(matches_history_filter("asset_deleted", "delete"));

    let rows = build_split_part_rows("podcast_best_moments", 252.0);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0].index_label.as_str(), "1/5");
    assert_eq!(
        rows[0].file_name.as_str(),
        "podcast_best_moments_parte01.mp4"
    );
    assert_eq!(rows[4].index_label.as_str(), "5/5");
    assert!(build_split_part_rows("too_short", 45.0).is_empty());
}

#[test]
fn mobile_library_playlist_and_category_rename_move_and_transfer_delete() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("mobile-library-test.sqlite");
    let backend = MobileBackend::boot(db_path).expect("mobile backend boot");

    backend.create_vault("pl_one").expect("create pl_one");
    backend.create_vault("pl_two").expect("create pl_two");
    let cat1 = backend.create_category("mob cat one").expect("cat1");
    let cat2 = backend.create_category("mob cat two").expect("cat2");
    assert_eq!(cat1, "MOB CAT ONE");
    assert_eq!(cat2, "MOB CAT TWO");

    let snap = backend.load_snapshot().expect("snap");
    let v1 = snap
        .vaults
        .iter()
        .find(|v| v.name == "pl_one")
        .expect("pl_one")
        .clone();
    let v2 = snap
        .vaults
        .iter()
        .find(|v| v.name == "pl_two")
        .expect("pl_two")
        .clone();
    let c1 = snap
        .categories
        .iter()
        .find(|c| c.name == "MOB CAT ONE")
        .expect("c1")
        .clone();
    let c2 = snap
        .categories
        .iter()
        .find(|c| c.name == "MOB CAT TWO")
        .expect("c2")
        .clone();

    backend
        .update_vault(v1.id, "pl_one_renamed", "Playlist renomeada")
        .expect("rename playlist");
    let renamed_c = backend
        .update_category(c1.id, "mob cat renamed")
        .expect("rename category");
    assert_eq!(renamed_c, "MOB CAT RENAMED");

    let snap2 = backend.load_snapshot().expect("snap2");
    let v1_after = snap2
        .vaults
        .iter()
        .find(|v| v.id == v1.id)
        .expect("v1_after");
    assert_eq!(v1_after.name, "pl_one_renamed");

    let mp3 = std::path::Path::new(&v1_after.folder_path)
        .join("audio")
        .join("mobile_song_test.mp3");
    std::fs::write(&mp3, vec![0u8; 512]).expect("write mp3");
    let aid = backend
        .create_asset(&app::store::NewAssetRecord {
            vault_id: v1.id,
            category_id: Some(c1.id),
            title: "mobile_song_test".into(),
            file_name: "mobile_song_test.mp3".into(),
            file_path: mp3.to_string_lossy().to_string(),
            format: "mp3".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 18.0,
            width: 0,
            height: 0,
            size_bytes: 512,
            thumbnail_path: String::new(),
        })
        .expect("create mobile asset");

    let moved_c = backend
        .delete_category(c1.id, Some(c2.id))
        .expect("transfer & delete category");
    assert_eq!(moved_c, 1);

    let moved_v = backend
        .delete_vault_with_transfer(v1.id, Some(v2.id))
        .expect("transfer & delete playlist");
    assert_eq!(moved_v, 1);

    let final_snap = backend.load_snapshot().expect("final_snap");
    let asset = final_snap
        .assets
        .iter()
        .find(|a| a.id == aid)
        .expect("asset survived");
    assert_eq!(asset.vault_id, v2.id);
    assert_eq!(asset.category_id, Some(c2.id));
    assert!(std::path::Path::new(&asset.file_path).is_file());

    // Verify playlist cover validation, import, and removal on MobileBackend
    let mut png_512 = Vec::with_capacity(32);
    png_512.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    png_512.extend_from_slice(&13u32.to_be_bytes());
    png_512.extend_from_slice(b"IHDR");
    png_512.extend_from_slice(&512u32.to_be_bytes());
    png_512.extend_from_slice(&512u32.to_be_bytes());
    png_512.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    let (v2_cover, info) = backend
        .set_vault_cover_from_bytes(v2.id, &png_512)
        .expect("512x512 cover accepted");
    assert_eq!((info.width, info.height), (512, 512));
    assert!(std::path::Path::new(&v2_cover.cover_image_path).is_file());
    backend.clear_vault_cover(v2.id).expect("clear cover");

    // Verify Auto-logout default (30 min) + persistence + strong account creation + 5 backup codes
    let prefs = backend.load_prefs().expect("load prefs");
    assert_eq!(prefs.auto_logout_mins, 30);
    let mut updated_prefs = prefs;
    updated_prefs.auto_logout_mins = 5;
    backend.save_prefs(&updated_prefs).expect("save prefs");
    assert_eq!(
        backend
            .load_prefs()
            .expect("reloaded prefs")
            .auto_logout_mins,
        5
    );

    assert!(backend.register_user_account("ab", "Strong1!").is_err());
    assert!(
        backend
            .register_user_account("mobuser", "onlylower1")
            .is_err()
    );
    let created = backend
        .register_user_account("MobUser_7", "Mobile#2026")
        .expect("register mobile account");
    assert_eq!(created.session.username, "mobuser_7");
    assert_eq!(created.backup_codes.len(), 5);

    let first_code = &created.backup_codes[0];
    let recovered = backend
        .reset_password_with_backup_code("mobuser_7", first_code, "ResetMob$2027")
        .expect("recover password");
    assert_eq!(recovered.username, "mobuser_7");
    assert!(
        backend
            .reset_password_with_backup_code("mobuser_7", first_code, "ReuseFail!2028")
            .is_err()
    );
}
