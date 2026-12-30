use app::auth;
use app::domain::{
    DEFAULT_CATEGORIES, DEFAULT_VAULTS, MediaPlatform, plan_60s_splits, validate_duration,
};
use app::media::CompressionBatchSummary;
use app::mobile::screens::{
    PickerFilter, free_asset_name, free_split_base, job_output, media_meta, name_taken,
    output_destination, picker_assets, player_clock, selected_parts_csv,
};
use app::mobile::{
    MobileBackend, build_split_part_rows, compression_message, matches_history_filter,
};

#[test]
fn mobile_backend_boots_seeds_default_user_categories_and_vaults() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("mobile-test.sqlite");
    let backend = MobileBackend::boot(db_path).expect("mobile backend boot");

    let users = backend.list_users().expect("users");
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

    backend.create_vault("Reels Celular").expect("create vault");
    let snap2 = backend.load_snapshot().expect("snapshot after create");
    assert!(snap2.vaults.iter().any(|v| v.name == "reels_celular"));
    assert!(
        !snap2.categories.iter().any(|c| c.name == "REELS CELULAR"),
        "creating a playlist must not auto-create a category"
    );

    let created_cat = backend
        .create_category("cortes top 2026")
        .expect("create category");
    assert_eq!(created_cat, "CORTES TOP 2026");
    assert!(backend.create_category("bad@cat!").is_err());

    assert!(validate_duration(10_800.0).is_ok());
    assert!(validate_duration(10_801.0).is_err());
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

    backend.save_volume(-3).expect("save muted volume");
    assert_eq!(backend.load_prefs().expect("prefs").volume_pct, 0);
    backend.save_volume(42).expect("save volume");
    let options: serde_json::Value =
        serde_json::from_str(&backend.player_options()).expect("player options JSON");
    assert_eq!(options["volume"], 42);
    assert_eq!(options["accent"], "#1db954");
    assert_eq!(options["onAccent"], "#000000");
    for key in [
        "close",
        "mute",
        "fullscreen",
        "exitFullscreen",
        "volumeLabel",
        "repeatLabel",
    ] {
        assert!(
            options[key].as_str().is_some_and(|label| !label.is_empty()),
            "missing player label {key}"
        );
    }

    // Repeat is off until chosen, then saved for the next media without touching the volume.
    assert_eq!(options["repeat"], false);
    backend.save_repeat(true).expect("save repeat");
    let options: serde_json::Value =
        serde_json::from_str(&backend.player_options()).expect("player options JSON");
    assert_eq!(options["repeat"], true);
    assert_eq!(options["volume"], 42);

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

#[test]
fn library_picker_lists_splittable_videos_and_names_never_collide() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let backend = MobileBackend::boot(tmp.path().join("picker.sqlite")).expect("boot");
    backend.create_vault("pl_picker").expect("create vault");
    let vault = backend
        .load_snapshot()
        .expect("snapshot")
        .vaults
        .into_iter()
        .find(|v| v.name == "pl_picker")
        .expect("vault");

    let add = |title: &str, format: &str, duration_secs: f64| {
        let file_name = format!("{title}.{format}");
        backend
            .create_asset(&app::store::NewAssetRecord {
                vault_id: vault.id,
                category_id: None,
                title: title.into(),
                file_name: file_name.clone(),
                file_path: format!("{}/video/{file_name}", vault.folder_path),
                format: format.into(),
                platform: "local".into(),
                source_url: String::new(),
                duration_secs,
                width: 1920,
                height: 1080,
                size_bytes: 1024,
                thumbnail_path: String::new(),
            })
            .expect("create asset")
    };
    add("short_cat", "mp4", 40.0);
    add("long_match", "mp4", 300.0);
    add("long_match_parte01", "mp4", 61.0);
    add("a_song_track", "mp3", 200.0);

    let snap = backend.load_snapshot().expect("snapshot");
    let titles = |filter, search: &str, longer_than| -> Vec<String> {
        picker_assets(&snap.assets, filter, search, longer_than)
            .iter()
            .map(|a| a.title.clone())
            .collect()
    };
    assert_eq!(
        titles(PickerFilter::Recent, "", None),
        ["long_match_parte01", "long_match", "short_cat"]
    );
    assert_eq!(
        titles(PickerFilter::Vault(vault.id), "", Some(60.0)),
        ["long_match_parte01", "long_match"]
    );
    assert_eq!(titles(PickerFilter::All, " CAT ", None), ["short_cat"]);
    assert!(titles(PickerFilter::Vault(vault.id + 1000), "", None).is_empty());

    assert_eq!(PickerFilter::from_chip_id(-1), PickerFilter::Recent);
    assert_eq!(PickerFilter::from_chip_id(0), PickerFilter::All);
    assert_eq!(PickerFilter::from_chip_id(7), PickerFilter::Vault(7));

    assert!(name_taken(&snap.assets, "LONG_MATCH"));
    assert_eq!(free_asset_name(&snap.assets, "short cat"), "short_cat_edit");
    assert_eq!(free_split_base(&snap.assets, "long_match"), "long_match_2");
    assert_eq!(free_split_base(&snap.assets, "short_cat"), "short_cat");

    let error = backend
        .compress_uncompressed_assets_with(None, &app::media::MediaTools::default())
        .expect_err("nothing can be compressed without FFmpeg");
    assert!(error.contains("FFmpeg"));
    let untouched = backend.load_snapshot().expect("snapshot").assets;
    assert!(!untouched.is_empty() && untouched.iter().all(|a| !a.compressed));

    add("short_cat_edit", "mp4", 10.0);
    let snap_after = backend.load_snapshot().expect("snapshot");
    assert_eq!(
        free_asset_name(&snap_after.assets, "short_cat"),
        "short_cat_edit_2"
    );

    let output = std::path::Path::new(&vault.folder_path)
        .join("video")
        .join("trimmed.mp4");
    assert!(
        !snap.categories.iter().any(|c| c.name == "PL PICKER"),
        "creating a playlist must not auto-create a category"
    );
    backend
        .create_category("PL PICKER")
        .expect("explicitly create matching category");
    let snap = backend.load_snapshot().expect("snapshot with category");
    let (vault_id, category_id) =
        output_destination(&snap, &output.to_string_lossy()).expect("output belongs to the vault");
    assert_eq!(vault_id, vault.id);
    let linked = snap
        .categories
        .iter()
        .find(|c| c.name == "PL PICKER")
        .map(|c| c.id);
    assert!(linked.is_some());
    assert_eq!(category_id, linked);
    assert!(output_destination(&snap, "/elsewhere/video/x.mp4").is_none());

    let download = serde_json::json!({ "local_file_path": output.to_string_lossy() });
    let written = job_output(&download).expect("download output");
    assert_eq!(output_destination(&snap, written), Some((vault.id, linked)));
    let split = serde_json::json!({ "clips": [{ "file_path": "/a/video/part.mp4" }] });
    assert_eq!(job_output(&split), Some("/a/video/part.mp4"));
    assert_eq!(job_output(&serde_json::json!({})), None);
}

#[test]
fn compression_failures_are_never_reported_as_already_compressed() {
    let mut summary = CompressionBatchSummary {
        skipped_already_compressed: 3,
        ..CompressionBatchSummary::default()
    };
    assert!(compression_message(&summary, app::i18n::Lang::En).contains("already compressed"));
    summary.failed_count = 2;
    let message = compression_message(&summary, app::i18n::Lang::En);
    assert!(message.starts_with("Files that could not be compressed: 2."));
    assert!(!message.contains("already compressed"));
    summary.failed_count = 0;
    summary.compressed_count = 1;
    assert!(compression_message(&summary, app::i18n::Lang::En).starts_with("Files compressed: 1."));
}

#[test]
fn split_selection_and_player_labels_are_formatted_for_the_native_side() {
    let mut rows = build_split_part_rows("podcast", 200.0);
    assert_eq!(selected_parts_csv(&rows), "1,2,3,4");
    rows[1].selected = false;
    assert_eq!(selected_parts_csv(&rows), "1,3,4");
    for row in &mut rows {
        row.selected = false;
    }
    assert_eq!(selected_parts_csv(&rows), "");

    assert_eq!(player_clock(0, 848_900), "00:00 / 14:08");
    assert_eq!(player_clock(3_725_999, 7_200_000), "01:02:05 / 02:00:00");

    assert_eq!(
        media_meta(1080, 1920, 0, app::i18n::Lang::En),
        "1080p · 0 B"
    );
    assert_eq!(media_meta(0, 0, 0, app::i18n::Lang::En), "0 B");
}

#[test]
fn leftover_picked_copies_are_swept_but_library_and_recent_files_stay() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let backend = MobileBackend::boot(tmp.path().join("sweep.sqlite")).expect("boot");
    backend.create_vault("sweep_list").expect("create vault");
    let vault = backend.load_snapshot().expect("snapshot").vaults.remove(0);
    let uploads = tmp.path().join("uploads");
    std::fs::create_dir_all(&uploads).expect("uploads folder");
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let write = |name: &str, age: Option<std::time::SystemTime>| {
        let path = uploads.join(name);
        let file = std::fs::File::create(&path).expect("picked copy");
        if let Some(time) = age {
            file.set_modified(time).expect("modification time");
        }
        path
    };
    let leftover = write("pick_1.mp4", Some(hour_ago));
    let imported = write("pick_2.mp4", Some(hour_ago));
    let recent = write("pick_3.mp4", None);
    let other = write("cover_4.img", Some(hour_ago));
    backend
        .create_asset(&app::store::NewAssetRecord {
            vault_id: vault.id,
            category_id: None,
            title: "imported_clip".into(),
            file_name: "imported_clip.mp4".into(),
            file_path: "/data/user/0/app/files/uploads/pick_2.mp4".into(),
            format: "mp4".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 30.0,
            width: 0,
            height: 0,
            size_bytes: 1,
            thumbnail_path: String::new(),
        })
        .expect("create asset");

    backend.discard_picked_copies();

    assert!(!leftover.exists());
    assert!(imported.exists() && recent.exists() && other.exists());
}

/// Accepts downloads without doing them, keeping the folder each one was sent to.
#[cfg(windows)]
#[derive(Default)]
struct FakeDownloads {
    folders: std::cell::RefCell<Vec<String>>,
    requests: std::cell::RefCell<Vec<String>>,
    cancellations: std::cell::Cell<usize>,
    player: std::cell::RefCell<Vec<String>>,
    bars: std::cell::RefCell<Vec<(String, String, bool)>>,
}

#[cfg(windows)]
impl app::mobile::PlatformBridge for FakeDownloads {
    fn configure(&self, _: slint::Weak<app::DoClipWindow>) {}
    fn play_video(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn pick_video(&self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn trim_video(&self, _: &str, _: &str, _: f64, _: f64) -> Result<(), String> {
        Ok(())
    }
    fn split_video_60(&self, _: &str, _: &str, _: &str, _: f64, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn local_download(&self, request_json: &str, output_dir: &str) -> Result<(), String> {
        self.requests.borrow_mut().push(request_json.into());
        self.folders.borrow_mut().push(output_dir.into());
        Ok(())
    }
    fn cancel_active_download(&self) -> Result<(), String> {
        self.cancellations.set(self.cancellations.get() + 1);
        Ok(())
    }
    fn update_ytdlp(&self) -> Result<(), String> {
        Ok(())
    }
    fn set_system_bars(&self, status: &str, navigation: &str, light: bool) {
        self.bars
            .borrow_mut()
            .push((status.into(), navigation.into(), light));
    }
    fn player_command(&self, command: &str, _: &str) -> Result<(), String> {
        self.player.borrow_mut().push(command.into());
        Ok(())
    }
}

/// Drives the real callbacks on a window that is never shown. Only on Windows: the Linux CI runner
/// has no display server, and winit allows one event loop per process, so this stays one test.
#[cfg(windows)]
#[test]
fn library_callbacks_apply_the_change_and_keep_the_app_open() {
    use std::rc::Rc;

    use app::DoClipWindow;
    use app::mobile::{PlatformBridge, wire};

    let tmp = tempfile::tempdir().expect("temp dir");
    let backend = MobileBackend::boot(tmp.path().join("callbacks.sqlite")).expect("boot");
    backend.create_vault("first_list").expect("first playlist");
    backend
        .create_vault("second_list")
        .expect("second playlist");
    let vault = |name: &str| {
        let snap = backend.load_snapshot().expect("snapshot");
        snap.vaults.into_iter().find(|v| v.name == name)
    };
    let category = |name: &str| {
        let snap = backend.load_snapshot().expect("snapshot");
        snap.categories.into_iter().find(|c| c.name == name)
    };
    let first = vault("first_list").expect("first playlist");
    let video = std::path::Path::new(&first.folder_path)
        .join("video")
        .join("callback_clip.mp4");
    std::fs::create_dir_all(video.parent().expect("video folder")).expect("video folder");
    std::fs::write(&video, [0_u8; 64]).expect("video file");
    let asset_id = backend
        .create_asset(&app::store::NewAssetRecord {
            vault_id: first.id,
            category_id: None,
            title: "callback_clip".into(),
            file_name: "callback_clip.mp4".into(),
            file_path: video.to_string_lossy().to_string(),
            format: "mp4".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 30.0,
            width: 0,
            height: 0,
            size_bytes: 64,
            thumbnail_path: String::new(),
        })
        .expect("create asset");
    let asset = || {
        let snap = backend.load_snapshot().expect("snapshot");
        snap.assets.into_iter().find(|a| a.id == asset_id)
    };
    let ui_id = |id: i64| i32::try_from(id).expect("small id");

    let window = DoClipWindow::new().expect("hidden window");
    let downloads = Rc::new(FakeDownloads::default());
    let bridge: Rc<dyn PlatformBridge> = Rc::<FakeDownloads>::clone(&downloads);
    let wired = wire(&window, backend.clone(), &bridge);
    {
        use slint::ComponentHandle as _;
        assert!(
            window
                .global::<slint_kit::ui::KitFormValidation>()
                .get_ready(),
            "KitFormValidation must be installed so Enter triggers commit-requested"
        );
        assert!(
            window
                .global::<slint_kit::ui::KitFieldService>()
                .get_ready(),
            "KitFieldService must be installed for text field actions"
        );
    }
    let expect_success = |action: &str| {
        let message = window.app().get_status_message();
        assert!(!window.app().get_status_is_error(), "{action}: {message}");
        assert!(!message.is_empty(), "{action} reports nothing");
        window.app().set_status_message("".into());
    };

    window.app().invoke_create_category("ui category".into());
    expect_success("create category");
    let created = category("UI CATEGORY").expect("created category");

    let row = || {
        use slint::Model as _;
        window
            .app()
            .get_assets()
            .iter()
            .find(|row| row.id == ui_id(asset_id))
            .expect("row of the clip")
    };
    // The line under the title counts the selected playlist, or the whole library.
    let second_id = vault("second_list").expect("second playlist").id;
    window.app().invoke_select_vault(ui_id(second_id));
    assert_eq!(window.app().get_library_summary(), "0 clips · 0 B");
    window.app().invoke_select_vault(0);
    assert_eq!(window.app().get_library_summary(), "1 clip · 64 B");
    assert_eq!(row().row_line, "first_list · 64 B");
    assert!(!row().can_split, "30 seconds cannot be split");
    assert_eq!(
        window.app().get_library_active_id(),
        0,
        "nothing played yet"
    );
    window.app().invoke_play_asset(ui_id(asset_id));
    assert_eq!(window.app().get_library_active_id(), ui_id(asset_id));

    window.app().invoke_save_edit_asset(
        ui_id(asset_id),
        "renamed_clip".into(),
        "renamed_clip".into(),
        ui_id(first.id),
    );
    expect_success("rename asset");
    assert_eq!(asset().expect("asset").title, "renamed_clip");
    assert_eq!(asset().expect("asset").vault_id, first.id);

    let second = vault("second_list").expect("second playlist");
    window.app().invoke_save_edit_asset(
        ui_id(asset_id),
        "renamed_clip".into(),
        "renamed_clip".into(),
        ui_id(second.id),
    );
    expect_success("move asset");
    assert_eq!(asset().expect("asset").vault_id, second.id);

    window
        .app()
        .invoke_set_asset_category(ui_id(asset_id), ui_id(created.id));
    expect_success("change category");
    assert_eq!(asset().expect("asset").category_id, Some(created.id));

    window.app().invoke_select_category(ui_id(created.id));
    window.app().invoke_select_vault(ui_id(first.id));
    window.app().invoke_open_manage_modal("folders".into());
    window
        .app()
        .invoke_manage_rename_vault("renamed_list".into());
    expect_success("rename playlist");
    assert_eq!(vault("renamed_list").expect("renamed").id, first.id);
    window.app().invoke_manage_move_vault_items();
    expect_success("move playlist items");
    window.app().invoke_clear_playlist_cover(ui_id(first.id));
    expect_success("clear cover");

    window.app().invoke_manage_rename_cat("ui renamed".into());
    expect_success("rename category");
    assert_eq!(category("UI RENAMED").expect("renamed").id, created.id);
    window.app().invoke_manage_move_cat_items();
    expect_success("move category items");

    window.app().invoke_toggle_session_delete();
    window.app().invoke_manage_delete_cat(true);
    expect_success("delete category");
    assert!(category("UI RENAMED").is_none());
    window.app().invoke_manage_delete_vault(true);
    expect_success("delete playlist");
    assert!(vault("renamed_list").is_none());

    // A download is saved where it was written, not in the folder selected when it ends.
    let target = vault("second_list").expect("second playlist");
    window
        .app()
        .invoke_create_category("chosen category".into());
    expect_success("create the download category");
    let chosen = category("CHOSEN CATEGORY").expect("chosen category");
    window.app().invoke_select_vault(ui_id(target.id));
    window.app().invoke_select_category(ui_id(chosen.id));
    window.app().set_modal_kind("".into());
    window.app().set_logged_in(true);
    window.app().invoke_select_tab(1);
    // The floating video would cover the buttons of this screen.
    slint::platform::update_timers_and_animations();
    assert_eq!(window.app().get_floating_video(), "hide");
    assert_eq!(
        downloads.player.borrow().last().map(String::as_str),
        Some("hide")
    );
    // What is wrong with the form is said on the screen itself.
    window.app().invoke_start_download();
    assert_eq!(
        window.app().get_download_error_title(),
        "Paste the link first."
    );
    window
        .app()
        .set_download_url("https://127.0.0.1/video".into());
    window.app().invoke_download_inputs_changed();
    assert_eq!(window.app().get_download_error_title(), "");
    window.app().invoke_start_download();
    assert_eq!(
        window.app().get_download_error_title(),
        "Link not recognised"
    );
    window
        .app()
        .set_download_url("https://vimeo.com/76979871".into());
    window.app().invoke_download_inputs_changed();
    assert_eq!(window.app().get_download_site(), "Vimeo");
    window
        .app()
        .set_download_url("https://example.com/video".into());
    window.app().invoke_download_inputs_changed();
    assert_eq!(window.app().get_download_site(), "Web Page");
    window
        .app()
        .set_download_url("https://www.youtube.com/watch?v=aqz-KE-bpKQ".into());
    window.app().invoke_download_inputs_changed();
    assert_eq!(window.app().get_download_site(), "YouTube");
    window.app().set_download_name("late_download".into());
    window.app().invoke_start_download();
    assert_eq!(window.app().get_download_error_title(), "");
    assert!(!window.app().get_status_is_error());
    assert_eq!(window.app().get_download_stage(), 1);
    window.app().invoke_start_download();
    assert!(
        window.app().get_status_is_error(),
        "a second download must wait"
    );
    assert_eq!(downloads.folders.borrow().len(), 1);
    window.app().set_status_is_error(false);
    let folder = downloads.folders.borrow()[0].clone();
    window.app().invoke_select_vault(0);
    window.app().invoke_select_category(0);

    let finish = |name: &str| {
        let file = std::path::Path::new(&folder).join(format!("{name}.mp4"));
        std::fs::write(&file, [0_u8; 32]).expect("downloaded file");
        window.app().set_download_stage(0);
        let payload = serde_json::json!({
            "title": name,
            "file_name": format!("{name}.mp4"),
            "local_file_path": file.to_string_lossy(),
            "format": "mp4",
            "local_size_bytes": 32,
        });
        wired.finish_media_job(&window, "download", &payload.to_string());
        file
    };
    let saved = finish("late_download");
    let done = window.app().get_status_message();
    assert_eq!(done, "late_download saved (32 B).");
    assert_eq!(window.app().get_status_clip_message(), done);
    expect_success("finish download");
    let snap = backend.load_snapshot().expect("snapshot");
    let late = snap.assets.iter().find(|a| a.title == "late_download");
    let late = late.expect("saved download");
    assert_eq!(late.vault_id, target.id);
    assert_eq!(late.category_id, Some(chosen.id));
    assert_eq!(window.app().get_status_clip(), ui_id(late.id));

    // Refused because of its name: the leftover goes away, a library file never does.
    let failed = "The download did not finish";
    let leftover = finish("bad");
    assert_eq!(window.app().get_download_error_title(), failed);
    assert!(window.app().get_download_retry());
    assert!(!leftover.exists());
    finish("late_download");
    assert_eq!(window.app().get_download_error_title(), failed);
    assert!(saved.exists());

    // A failure reported by Java stays on the screen, with the link to try again.
    window.app().invoke_download_inputs_changed();
    window
        .app()
        .set_download_url("https://youtu.be/aqz-KE-bpKQ".into());
    wired.status_from_java(&window, "@mobile.download_failed|Video unavailable", true);
    assert_eq!(window.app().get_download_error_title(), failed);
    assert_eq!(window.app().get_download_error_text(), "Video unavailable");
    window.app().invoke_select_tab(9);
    window.app().invoke_select_tab(1);
    assert_eq!(
        window.app().get_download_url(),
        "https://youtu.be/aqz-KE-bpKQ"
    );
    wired.status_from_java(&window, "@mobile.err_cut", true);
    assert_eq!(
        window.app().get_status_message(),
        "The clip could not be saved."
    );
    window.app().set_status_is_error(false);
    window.app().invoke_confirm_delete_asset(ui_id(late.id));
    expect_success("delete asset");
    assert!(!saved.exists());
    window.app().invoke_confirm_delete_asset(ui_id(late.id));
    assert!(
        window.app().get_status_is_error(),
        "a failed deletion is shown"
    );
    assert!(!window.app().get_status_message().is_empty());
    window.app().set_status_is_error(false);

    // The parts of a long video, every one of them at once or none.
    let long = std::path::Path::new(&folder).join("long_clip.mp4");
    std::fs::write(&long, [0_u8; 64]).expect("video file");
    let long_id = backend
        .create_asset(&app::store::NewAssetRecord {
            vault_id: target.id,
            category_id: None,
            title: "long_clip".into(),
            file_name: "long_clip.mp4".into(),
            file_path: long.to_string_lossy().to_string(),
            format: "mp4".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 200.0,
            width: 0,
            height: 0,
            size_bytes: 64,
            thumbnail_path: String::new(),
        })
        .expect("create asset");
    window.app().invoke_open_history_asset(ui_id(long_id), 7);
    assert_eq!(window.app().get_split_source_label(), "long_clip · 03:20");
    assert_eq!(window.app().get_split_selected_label(), "4 of 4 selected");
    window.app().invoke_set_all_split_parts(false);
    assert_eq!(window.app().get_split_selected_count(), 0);
    assert_eq!(window.app().get_split_selected_label(), "0 of 4 selected");

    // The History names the day and says what happened, without paths.
    window.app().invoke_select_tab(9);
    {
        use slint::Model as _;
        let entries = window.app().get_history_entries();
        let first = entries.row_data(0).expect("an entry");
        assert_eq!(first.day, "Today");
        assert!(
            entries
                .iter()
                .all(|e| !e.note.contains('/') && !e.title.contains('/'))
        );
    }

    // Back closes the open sheet first, then leaves Settings for the tab it was opened from.
    window.app().invoke_select_tab(9);
    window.app().invoke_select_tab(8);
    window.app().set_modal_kind("create-category".into());
    window.app().invoke_back();
    assert_eq!(window.app().get_modal_kind(), "");
    assert_eq!(window.app().get_active_tab(), 8);
    window.app().invoke_back();
    assert_eq!(window.app().get_active_tab(), 9);
    window.app().invoke_back();
    assert_eq!(window.app().get_active_tab(), 0);

    // Back leaves Learn for Settings, and Settings still returns where it was opened from.
    window.app().invoke_select_tab(9);
    window.app().invoke_select_tab(8);
    window.app().invoke_select_tab(11);
    window.app().invoke_back();
    assert_eq!(window.app().get_active_tab(), 8);
    window.app().invoke_back();
    assert_eq!(window.app().get_active_tab(), 9);
    window.app().invoke_back();

    // The Repeat button of a native player reaches the audio bar and is saved.
    for repeat in [true, false] {
        wired.repeat_from_java(&window, repeat);
        assert_eq!(window.app().get_player_repeat(), repeat);
        assert_eq!(backend.load_prefs().expect("prefs").repeat, repeat);
    }

    // The texts of Learn follow the language.
    for lang in [app::i18n::Lang::Pt, app::i18n::Lang::En] {
        window.app().invoke_set_language(lang.code().into());
        assert_eq!(
            window.app().get_learn().entry_hint,
            app::learn::content(lang).entry_hint
        );
    }
    window.app().set_status_message("".into());

    // The system bars take the colors of the screen, and dark icons in the light theme.
    window.app().invoke_toggle_theme();
    slint::platform::update_timers_and_animations();
    let bars = downloads.bars.borrow().last().cloned();
    assert_eq!(bars, Some(("#f4f6f8".into(), "#ffffff".into(), true)));
    window.app().invoke_toggle_theme();
    slint::platform::update_timers_and_animations();
    // Text follows the font size of the phone, within what the screens hold.
    for (percent, scale) in [(85, 1.0), (115, 1.15), (200, 1.3)] {
        wired.font_scale_from_java(&window, percent);
        assert!((window.app().get_font_scale() - scale).abs() < 0.001);
    }

    // Deletion was turned on above; the next session starts protected again.
    assert!(window.app().get_session_delete_enabled());

    // Plans 036/037/038: probe qualities & subtitles, select format/quality/subs, cancel, subtitles-only.
    window.app().invoke_select_tab(1);
    window
        .app()
        .set_download_url("https://cdn.example.com/live/master.m3u8".into());
    window.app().invoke_download_inputs_changed();
    assert_eq!(window.app().get_download_site(), "HLS / DASH");

    let probe_json = serde_json::json!({
        "url": "https://cdn.example.com/live/master.m3u8",
        "title": "Stream Clip",
        "duration_secs": 120.0,
        "width": 1920,
        "height": 1080,
        "available_qualities": [
            { "height": 1080, "label": "1080p", "estimated_bytes": 10_485_760 },
            { "height": 720, "label": "720p" }
        ],
        "subtitles": [
            { "lang": "en", "label": "English", "auto_generated": false }
        ]
    });
    wired.finish_media_job(&window, "probe", &probe_json.to_string());
    {
        use slint::Model as _;
        assert_eq!(window.app().get_dl_qualities().row_count(), 3);
        assert_eq!(window.app().get_dl_subtitles().row_count(), 2);
    }
    window.app().invoke_select_format("mkv".into());
    assert_eq!(window.app().get_dl_format(), "mkv");
    assert!(!window.app().get_dl_format_is_audio());
    window.app().invoke_select_quality("720p".into());
    window.app().invoke_select_subtitle("English [en]".into());
    window.app().invoke_select_subtitle_format("vtt".into());
    window.app().set_download_name("stream_test_clip".into());
    window.app().invoke_start_download();
    assert!(window.app().get_dl_busy());
    {
        let last_req = downloads
            .requests
            .borrow()
            .last()
            .cloned()
            .expect("request");
        let parsed: serde_json::Value = serde_json::from_str(&last_req).expect("req json");
        assert_eq!(parsed["platform"], "stream");
        assert_eq!(parsed["format"], "mkv");
        assert_eq!(parsed["max_height"], 720);
        assert_eq!(parsed["subtitle_lang"], "en");
        assert_eq!(parsed["subtitle_format"], "vtt");
        assert_eq!(parsed["subtitles_only"], false);
    }
    window.app().invoke_cancel_download();
    assert!(window.app().get_dl_cancelling());
    assert_eq!(downloads.cancellations.get(), 1);
    wired.status_from_java(&window, "download_cancelled", false);
    assert!(!window.app().get_dl_busy());
    assert!(!window.app().get_dl_cancelling());
    assert!(!window.app().get_status_is_error());
    assert_eq!(window.app().get_status_message(), "Download cancelled.");

    // Subtitles-only download shows calm toast without creating a media DB row.
    let asset_count_before = backend.load_snapshot().expect("snap").assets.len();
    window.app().invoke_toggle_subtitles_only();
    assert!(window.app().get_dl_subtitles_only());
    window.app().invoke_start_download();
    wired.finish_media_job(
        &window,
        "download",
        &serde_json::json!({
            "subtitles_only": true,
            "title": "stream_test_clip",
            "file_name": "stream_test_clip.en.vtt",
            "local_file_path": std::path::Path::new(&folder).join("stream_test_clip.en.vtt").to_string_lossy(),
        })
        .to_string(),
    );
    assert!(!window.app().get_status_is_error());
    assert_eq!(
        window.app().get_status_message(),
        "Subtitles saved: stream_test_clip.en.vtt"
    );
    assert_eq!(
        backend.load_snapshot().expect("snap").assets.len(),
        asset_count_before
    );

    window.app().invoke_logout();
    assert!(!window.app().get_session_delete_enabled());
}

#[test]
fn muxer_guard_accepts_mp4_and_webm_only() {
    use app::mobile::screens::is_muxer_supported_path;
    assert!(is_muxer_supported_path("/data/clip.mp4"));
    assert!(is_muxer_supported_path("/data/clip.WEBM"));
    assert!(!is_muxer_supported_path("/data/clip.mkv"));
    assert!(!is_muxer_supported_path("/data/clip.mov"));
    assert!(!is_muxer_supported_path("/data/song.mp3"));
    assert!(!is_muxer_supported_path("/data/song.flac"));
}

#[test]
fn every_text_of_the_screens_exists_in_the_three_languages() {
    for &lang in app::i18n::Lang::all() {
        for key in app::mobile::text::UI_TEXT_KEYS {
            assert!(!app::i18n::tr(lang, key).is_empty(), "{lang:?}: {key}");
        }
    }
}
