use std::process::Command;

use app::auth;
use app::domain::{
    CropRect, DEFAULT_CATEGORIES, MediaPlatform, TrimRange, plan_60s_splits, validate_duration,
};
use app::services::backend::DesktopBackend;
use app::store::VaultDeleteMode;

#[test]
fn desktop_backend_boots_seeds_auth_categories_and_manages_vaults() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("desktop-test.sqlite");

    let backend = DesktopBackend::boot(db_path).expect("desktop backend boot");
    let users = backend.list_users().expect("list users");
    assert!(
        auth::authenticate_with_users("alex", "alex123", &users).is_some(),
        "default user alex / alex123 must exist in SQLite"
    );

    let snap = backend.load_snapshot().expect("snapshot");
    assert_eq!(snap.categories.len(), DEFAULT_CATEGORIES.len());
    assert!(!snap.vaults.is_empty());

    let custom_dir = tmp.path().join("Memes_Reels");
    let custom_dir_str = custom_dir.to_string_lossy().to_string();
    let created = backend
        .create_vault("Memes Reels", Some(&custom_dir_str), "Reels curtos")
        .expect("create vault");
    assert!(std::path::Path::new(&created.folder_path).is_dir());

    let tools = backend.discover_tools();
    let sample_video = std::path::Path::new(&created.folder_path).join("clip_teste.mp4");

    if let Some(ffmpeg) = &tools.ffmpeg {
        // Generate a real 2-second 320x240 MP4 clip using FFmpeg
        let status = Command::new(ffmpeg)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "color=c=blue:s=320x240:d=2",
                "-c:v",
                "libopenh264",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&sample_video)
            .status()
            .expect("run ffmpeg to generate sample clip");
        assert!(status.success(), "ffmpeg sample generation failed");

        let scanned = backend
            .scan_vault_folder(created.id, Some(snap.categories[0].id))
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
                Some(snap.categories[1].id),
                Some(TrimRange::try_new(0.0, 1.0, asset.duration_secs).expect("valid trim")),
                Some(
                    CropRect::try_new(10, 10, 160, 160, Some(320), Some(240)).expect("valid crop"),
                ),
            )
            .expect("real ffmpeg edit_video must succeed");
        assert_eq!(edited.width, 160);
        assert_eq!(edited.height, 160);
        assert!(edited.size_bytes > 0);

        // Move asset to another vault
        let target_vault = snap2
            .vaults
            .iter()
            .find(|v| v.id != created.id)
            .expect("other vault");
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
fn desktop_enforces_ten_minute_limit_and_60s_reels_split() {
    assert!(validate_duration(599.0).is_ok());
    assert!(validate_duration(601.0).is_err());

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
