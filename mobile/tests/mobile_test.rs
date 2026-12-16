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
