//! Edits, splits, uploads and extractions through the API: what they refuse and what they leave on
//! disk.

use std::path::{Path, PathBuf};
use std::process::Command;

use app::domain::{MediaAsset, VaultFolder};
use app::media;
use app::store::{self, NewAssetRecord};
use laravel::Application;
use laravel::http::client::Attachment;
use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _, TestResponse};
use serde_json::{Value, json};

struct Studio {
    app: Application,
    vault: VaultFolder,
    tmp: tempfile::TempDir,
}

fn session() -> Value {
    json!({ "auth_user": { "username": "media_owner", "is_admin": true } })
}

impl Studio {
    async fn new() -> Self {
        let tmp = tempfile::tempdir().expect("temp dir");
        let db_path = tmp.path().join("media-jobs.sqlite");
        let app = app::app::configure_for_sqlite(&store::sqlite_url_for_path(&db_path), &db_path)
            .create();
        app.boot().await.expect("boot app");
        let migrate = app.command("migrate --force").await;
        assert_eq!(migrate.exit_code(), 0, "{}", migrate.error_output());
        let root = tmp.path().join("exports");
        let vault = app
            .scope(async || {
                store::ensure_seeded(&root).await?;
                store::register_user_account("media_owner", "Media#Owner2026").await?;
                store::create_vault("clips", None, "", &root).await
            })
            .await
            .expect("create playlist");
        Self { app, vault, tmp }
    }

    async fn post(&self, uri: &str, body: Value) -> TestResponse {
        self.app.post(uri).with_session(session()).json(body).await
    }

    async fn page(&self, uri: &str) -> TestResponse {
        self.app
            .get(uri)
            .with_session(session())
            .header("x-inertia", "true")
            .header("x-inertia-version", app::BUILD_TAG)
            .await
    }

    /// Registers `source` in the library under `title`.
    async fn add_clip(&self, title: &str, contents: &[u8]) -> i64 {
        let file_name = format!("{title}.mp4");
        let path = Path::new(&self.vault.folder_path)
            .join("video")
            .join(&file_name);
        std::fs::write(&path, contents).expect("write clip");
        let record = NewAssetRecord {
            vault_id: self.vault.id,
            category_id: None,
            title: title.into(),
            file_name,
            file_path: path.display().to_string(),
            format: "mp4".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 65.0,
            width: 160,
            height: 120,
            size_bytes: contents.len() as u64,
            thumbnail_path: String::new(),
        };
        self.app
            .scope(async || store::create_asset(&record).await)
            .await
            .expect("add clip")
    }

    async fn assets(&self) -> Vec<MediaAsset> {
        self.app
            .scope(async || store::load_snapshot().await)
            .await
            .expect("snapshot")
            .assets
    }

    /// Every file of the library except the database.
    fn files(&self) -> Vec<PathBuf> {
        fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect(&path, files);
                } else if !path.to_string_lossy().contains("media-jobs.sqlite") {
                    files.push(path);
                }
            }
        }
        let mut files = Vec::new();
        collect(self.tmp.path(), &mut files);
        files.sort();
        files
    }
}

/// A 65-second video with sound, or `None` when FFmpeg is not installed.
fn sample_video() -> Option<Vec<u8>> {
    let ffmpeg = media::discover_tools("", "", "").ffmpeg?;
    let tmp = tempfile::tempdir().expect("temp dir");
    let path = tmp.path().join("sample.mp4");
    let status = Command::new(ffmpeg)
        .args(["-y", "-v", "error"])
        .args(["-f", "lavfi", "-i", "testsrc=size=160x120:rate=5"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440"])
        .args(["-t", "65", "-c:v", "mpeg4", "-c:a", "aac"])
        .arg(&path)
        .status()
        .expect("run ffmpeg");
    assert!(status.success(), "ffmpeg could not create the sample");
    Some(std::fs::read(&path).expect("read sample"))
}

fn assert_refused(response: &TestResponse, mention: &str) {
    response.assert_unprocessable();
    let error = response.json()["error"].to_string();
    assert!(error.contains(mention), "{error}");
}

#[test]
fn the_database_url_comes_before_the_doclip_variable() {
    let resolve = store::db_path_from_env;
    assert_eq!(
        resolve(Some("sqlite:///data/a.sqlite?mode=rwc"), Some("b.sqlite")),
        Some(PathBuf::from("/data/a.sqlite"))
    );
    assert_eq!(
        resolve(Some("  "), Some(" b.sqlite ")),
        Some(PathBuf::from("b.sqlite"))
    );
    assert_eq!(resolve(None, Some("")), None);
    assert_eq!(resolve(None, None), None);
}

#[tokio::test]
async fn every_folder_follows_the_database_that_was_opened() {
    let studio = Studio::new().await;
    let props = studio.page("/configuracoes").await.json()["props"].clone();
    let root = std::path::absolute(studio.tmp.path()).expect("absolute");
    for (prop, name) in [
        ("db_path", "media-jobs.sqlite"),
        ("exports_dir", "exports"),
        ("uploads_dir", "uploads"),
    ] {
        assert_eq!(props[prop], root.join(name).display().to_string(), "{prop}");
    }
}

#[tokio::test]
async fn a_taken_name_is_refused_before_encoding_and_leaves_no_file() {
    let studio = Studio::new().await;
    let source = studio.add_clip("source_clip", b"not a video").await;
    studio.add_clip("taken_name", b"not a video").await;
    let before = studio.files();
    let vault_id = studio.vault.id;

    let edit = studio
        .post(
            "/api/v1/edit-video",
            json!({
                "asset_id": source, "vault_id": vault_id, "output_name": "taken_name",
                "start_time": "0", "end_time": "5"
            }),
        )
        .await;
    assert_refused(&edit, "taken_name");

    let edit_upload = studio
        .app
        .post("/api/v1/edit-video/upload")
        .with_session(session())
        .form([
            ("vault_id", vault_id.to_string()),
            ("output_name", "taken_name".into()),
        ])
        .attach(
            "video",
            Attachment::from_data(&b"not a video"[..], "new.mp4"),
        )
        .await;
    assert_refused(&edit_upload, "taken_name");

    let upload = studio
        .app
        .post("/api/v1/assets/upload")
        .with_session(session())
        .form([
            ("vault_id", vault_id.to_string()),
            ("custom_name", "Taken_Name".into()),
        ])
        .attach(
            "media",
            Attachment::from_data(&b"not a video"[..], "new.mp4"),
        )
        .await;
    assert_refused(&upload, "Taken_Name");

    assert_eq!(studio.files(), before);
}

#[tokio::test]
async fn a_split_checks_its_part_names_and_reports_the_parts_it_could_not_save() {
    let Some(video) = sample_video() else { return };
    let studio = Studio::new().await;
    let source = studio.add_clip("long_source", &video).await;
    studio.add_clip("taken_parte02", b"not a video").await;
    let before = studio.files();
    let split = async |base: &str| {
        studio
            .post(
                "/api/v1/split-60s",
                json!({ "asset_id": source, "vault_id": studio.vault.id, "base_name": base }),
            )
            .await
    };

    assert_refused(&split("taken").await, "taken_parte02");
    assert_eq!(studio.files(), before);

    studio
        .app
        .scope(async || {
            laravel::db::query!(
                "CREATE TRIGGER refuse_some_parts BEFORE INSERT ON assets
                 WHEN NEW.title = 'reels_parte02' OR NEW.title LIKE 'none%'
                 BEGIN SELECT RAISE(ABORT, 'refused by the test'); END"
            )
            .statement()
            .await
        })
        .await
        .expect("create trigger");

    let none = split("none").await;
    assert_eq!(none.status().as_u16(), 500);
    assert_eq!(studio.files(), before);

    let some = split("reels").await;
    some.assert_created();
    let reply: Value = some.json();
    assert_eq!(reply["failed"], 1);
    assert_eq!(reply["assets"].as_array().map(Vec::len), Some(1));
    assert_eq!(reply["assets"][0]["title"], "reels_parte01");
    assert_eq!(reply["assets"][0]["compressed"], true);
    let left_behind = studio
        .files()
        .iter()
        .any(|path| path.to_string_lossy().contains("reels_parte02"));
    assert!(!left_behind);
}

#[tokio::test]
async fn an_mp3_the_library_does_not_know_does_not_block_or_lose_anything() {
    let Some(video) = sample_video() else { return };
    let studio = Studio::new().await;
    let source = studio.add_clip("song_clip", &video).await;
    let orphan = Path::new(&studio.vault.folder_path)
        .join("audio")
        .join("song_clip_audio.mp3");
    std::fs::write(&orphan, b"left behind").expect("write orphan");
    let extract = format!("/api/v1/assets/{source}/extract-mp3");

    studio.post(&extract, json!({})).await.assert_created();
    assert_eq!(std::fs::read(&orphan).expect("orphan"), b"left behind");
    let audio: Vec<_> = studio
        .assets()
        .await
        .into_iter()
        .filter(|asset| asset.format == "mp3")
        .collect();
    assert_eq!(audio.len(), 1);
    assert_eq!(audio[0].title, "song_clip_audio_2");
    assert!(Path::new(&audio[0].file_path).is_file());

    studio
        .post(&extract, json!({}))
        .await
        .assert_unprocessable();
}

#[tokio::test]
async fn an_upload_named_after_its_file_gets_a_free_name() {
    let Some(video) = sample_video() else { return };
    let studio = Studio::new().await;
    studio.add_clip("holiday", b"not a video").await;

    let response = studio
        .app
        .post("/api/v1/assets/upload")
        .with_session(session())
        .form([("vault_id", studio.vault.id.to_string())])
        .attach("media", Attachment::from_data(video, "holiday.mp4"))
        .await;

    response.assert_created();
    assert_eq!(response.json()["asset"]["title"], "holiday_2");
}

#[tokio::test]
async fn a_library_that_cannot_be_read_is_an_error_and_not_an_empty_library() {
    let studio = Studio::new().await;
    studio.page("/biblioteca").await.assert_ok();
    studio
        .app
        .scope(async || {
            laravel::db::query!("ALTER TABLE assets RENAME TO assets_gone")
                .statement()
                .await
        })
        .await
        .expect("break the library");
    for page in [
        "/biblioteca",
        "/download",
        "/edit-video",
        "/split-60s",
        "/historico",
    ] {
        let response = studio.page(page).await;
        assert_eq!(response.status().as_u16(), 500, "{page}");
    }
}
