use std::path::{Path, PathBuf};
use std::process::Command;

use app::domain::{MediaAsset, VaultFolder};
use app::services::backend::DesktopBackend;
use app::store::{self, VaultDeleteMode};

/// A library with one folder and a 65-second video with sound to work on.
struct Studio {
    backend: DesktopBackend,
    vault: VaultFolder,
    source: PathBuf,
    tmp: tempfile::TempDir,
}

impl Studio {
    /// `None` when FFmpeg is not installed.
    fn new() -> Option<Self> {
        let tmp = tempfile::tempdir().expect("temp dir");
        let backend =
            DesktopBackend::boot(tmp.path().join("clip-files.sqlite")).expect("boot backend");
        let ffmpeg = backend.discover_tools().ffmpeg?;
        let source = tmp.path().join("source_video.mp4");
        let status = Command::new(ffmpeg)
            .args(["-y", "-v", "error"])
            .args(["-f", "lavfi", "-i", "testsrc=size=160x120:rate=5"])
            .args(["-f", "lavfi", "-i", "sine=frequency=440"])
            .args(["-t", "65", "-c:v", "mpeg4", "-c:a", "aac"])
            .arg(&source)
            .status()
            .expect("run ffmpeg");
        assert!(status.success(), "ffmpeg could not create the source");
        let vault = backend
            .create_vault("clips", None, "")
            .expect("create vault");
        Some(Self {
            backend,
            vault,
            source,
            tmp,
        })
    }

    fn import(&self, name: Option<&str>) -> Result<MediaAsset, String> {
        self.backend
            .import_local_media(&self.source, name, Some(self.vault.id), None)
    }

    fn split(&self, base: &str, category_id: Option<i64>) -> Result<Vec<MediaAsset>, String> {
        self.backend.split_video_60s(
            self.source.clone(),
            base.into(),
            self.vault.id,
            category_id,
            None,
        )
    }

    /// Every media file of the folder and every poster, to see what an operation left behind.
    fn files(&self) -> Vec<PathBuf> {
        let vault = Path::new(&self.vault.folder_path);
        let mut files: Vec<PathBuf> = [
            vault.join("video"),
            vault.join("audio"),
            self.backend.thumb_dir().to_path_buf(),
        ]
        .iter()
        .flat_map(|dir| std::fs::read_dir(dir).expect("read dir").flatten())
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
        files.sort();
        files
    }

    /// Makes the library refuse the second part of a split named `reels`.
    fn refuse_second_part(&self) {
        let db_path = self.tmp.path().join("clip-files.sqlite");
        let app = app::app::configure_for_sqlite(&store::sqlite_url_for_path(&db_path), &db_path)
            .create();
        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(async {
            app.boot().await.expect("boot store access");
            app.scope(async || {
                laravel::db::query!(
                    "CREATE TRIGGER refuse_second_part BEFORE INSERT ON assets
                     WHEN NEW.title = 'reels_parte02'
                     BEGIN SELECT RAISE(ABORT, 'refused by the test'); END"
                )
                .statement()
                .await
            })
            .await
            .expect("create trigger");
        });
    }
}

const UNKNOWN_CATEGORY: Option<i64> = Some(999_999);

#[test]
fn a_split_whose_part_name_is_taken_elsewhere_creates_nothing() {
    let Some(studio) = Studio::new() else { return };
    let other = studio
        .backend
        .create_vault("other", None, "")
        .expect("create vault");
    studio
        .backend
        .import_local_media(&studio.source, Some("reels_parte02"), Some(other.id), None)
        .expect("import");
    let before = studio.files();

    let err = studio.split("reels", None).expect_err("name is taken");

    assert!(err.contains("reels_parte02"), "{err}");
    assert_eq!(studio.files(), before);
}

#[test]
fn split_parts_and_extracted_audio_are_not_compressed_again() {
    let Some(studio) = Studio::new() else { return };

    let parts = studio.split("reels", None).expect("split");
    let audio = studio
        .backend
        .extract_asset_audio_mp3(parts[0].id)
        .expect("extract audio");

    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|part| part.compressed));
    assert!(audio.compressed);
}

#[test]
fn an_import_gets_a_free_name_from_its_file_but_not_from_the_user() {
    let Some(studio) = Studio::new() else { return };
    let other = studio
        .backend
        .create_vault("other", None, "")
        .expect("create vault");
    let first = studio
        .backend
        .import_local_media(&studio.source, None, Some(other.id), None)
        .expect("first import");
    let on_disk = Path::new(&studio.vault.folder_path)
        .join("video")
        .join("source_video_2.mp4");
    std::fs::write(on_disk, b"not in the library").expect("write file");

    let second = studio.import(None).expect("second import");

    assert_eq!(first.title, "source_video");
    assert_eq!(second.title, "source_video_3");

    let before = studio.files();
    assert!(studio.import(Some("source_video")).is_err());
    assert!(studio.import(Some("source_video_2")).is_err());
    assert_eq!(studio.files(), before);
}

#[test]
fn a_result_that_cannot_be_saved_leaves_no_file() {
    let Some(studio) = Studio::new() else { return };
    let before = studio.files();

    let imported = studio.backend.import_local_media(
        &studio.source,
        Some("unsaved_clip"),
        Some(studio.vault.id),
        UNKNOWN_CATEGORY,
    );
    assert!(imported.is_err());
    assert_eq!(studio.files(), before);

    assert!(studio.split("reels", UNKNOWN_CATEGORY).is_err());
    assert_eq!(studio.files(), before);
}

#[test]
fn a_split_that_fails_half_way_keeps_only_the_saved_parts() {
    let Some(studio) = Studio::new() else { return };
    studio.refuse_second_part();

    assert!(studio.split("reels", None).is_err());

    let assets = studio.backend.load_snapshot().expect("snapshot").assets;
    assert_eq!(assets.len(), 1);
    let mut expected = vec![
        PathBuf::from(&assets[0].file_path),
        PathBuf::from(&assets[0].thumbnail_path),
    ];
    expected.sort();
    assert_eq!(studio.files(), expected);
}

#[test]
fn a_clip_that_reuses_a_former_name_has_its_own_poster() {
    let Some(studio) = Studio::new() else { return };
    let renamed = studio.import(Some("first_name")).expect("first import");
    studio
        .backend
        .update_asset(renamed.id, "second_name", None)
        .expect("rename");

    let newcomer = studio.import(Some("first_name")).expect("second import");

    assert_ne!(renamed.thumbnail_path, newcomer.thumbnail_path);
    studio
        .backend
        .delete_asset(renamed.id)
        .expect("delete renamed clip");
    assert!(Path::new(&newcomer.thumbnail_path).is_file());
    assert!(!Path::new(&renamed.thumbnail_path).exists());
}

#[test]
fn scanning_a_file_whose_name_is_taken_keeps_the_file_and_no_poster() {
    let Some(studio) = Studio::new() else { return };
    let original = studio.import(Some("same_name")).expect("import");
    let other = studio
        .backend
        .create_vault("other", None, "")
        .expect("create vault");
    let twin = Path::new(&other.folder_path)
        .join("video")
        .join("same_name.mp4");
    std::fs::copy(&original.file_path, &twin).expect("copy file");
    let before = studio.files();

    assert_eq!(studio.backend.scan_vault_folder(other.id, None), Ok(0));

    assert!(twin.is_file());
    assert_eq!(studio.files(), before);
    studio
        .backend
        .delete_vault(other.id, VaultDeleteMode::AlsoRemoveDiskFiles)
        .expect("delete vault");
}
