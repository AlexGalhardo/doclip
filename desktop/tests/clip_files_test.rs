use std::path::{Path, PathBuf};
use std::process::Command;

use app::domain::{DownloadFormat, MediaAsset, VaultFolder};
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

/// Encodes `seconds` of sound, half tone and half noise so that a VBR bitrate estimate is wrong.
fn vbr_mp3(ffmpeg: &Path, dest: &Path, seconds: u32, extra: &[&str]) {
    let half = seconds / 2;
    let status = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg(format!("sine=frequency=440:duration={half}"))
        .args(["-f", "lavfi", "-i"])
        .arg(format!("anoisesrc=duration={half}:amplitude=0.5"))
        .args(["-filter_complex", "[0][1]concat=n=2:v=0:a=1"])
        .args(["-c:a", "libmp3lame", "-q:a", "0"])
        .args(extra)
        .arg(dest)
        .status()
        .expect("run ffmpeg");
    assert!(status.success());
}

fn work_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .expect("read dir")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with('.'))
        .count()
}

#[test]
fn a_vbr_mp3_without_a_duration_header_can_be_compressed() {
    let tools = app::media::discover_tools("", "", "");
    let Some(ffmpeg) = &tools.ffmpeg else { return };
    let tmp = tempfile::tempdir().expect("temp dir");
    let song = tmp.path().join("song.mp3");
    vbr_mp3(ffmpeg, &song, 60, &["-write_xing", "0"]);
    let guessed = app::media::probe_local_media(&tools, &song).expect("probe");
    assert!(
        (guessed.duration_secs - 60.0).abs() > 1.0,
        "the fixture must have a misleading duration, got {}",
        guessed.duration_secs
    );

    let result =
        app::media::compress_media_in_place(&tools, &song, DownloadFormat::Mp3).expect("compress");

    assert!(result.replaced);
    assert_eq!(work_files(tmp.path()), 0);
}

#[cfg(windows)]
#[test]
fn a_file_in_use_is_kept_as_it_was_when_compressed() {
    use std::os::windows::fs::OpenOptionsExt as _;
    const FILE_SHARE_READ: u32 = 1;

    let tools = app::media::discover_tools("", "", "");
    let Some(ffmpeg) = &tools.ffmpeg else { return };
    let tmp = tempfile::tempdir().expect("temp dir");
    let song = tmp.path().join("song.mp3");
    vbr_mp3(ffmpeg, &song, 10, &[]);
    let original = std::fs::read(&song).expect("read original");
    let open = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&song)
        .expect("open like a player");

    let err = app::media::compress_media_in_place(&tools, &song, DownloadFormat::Mp3)
        .expect_err("the file is in use");
    drop(open);

    assert!(err.contains("in use"), "{err}");
    assert_eq!(std::fs::read(&song).expect("read again"), original);
    assert_eq!(work_files(tmp.path()), 0);
}

#[test]
fn unfinished_work_is_not_imported_and_old_leftovers_are_removed() {
    let Some(studio) = Studio::new() else { return };
    let video = Path::new(&studio.vault.folder_path).join("video");
    let [old, recent, part] =
        [".doclip_cmp_1.mp4", ".doclip_cmp_2.mp4", "clip.f137.mp4"].map(|name| video.join(name));
    for path in [&old, &recent, &part] {
        std::fs::copy(&studio.source, path).expect("copy file");
    }
    let two_days_ago =
        std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 60 * 60);
    std::fs::OpenOptions::new()
        .write(true)
        .open(&old)
        .and_then(|file| file.set_modified(two_days_ago))
        .expect("age the file");

    assert_eq!(
        studio.backend.scan_vault_folder(studio.vault.id, None),
        Ok(0)
    );
    studio.backend.remove_stale_compressions();

    assert!(!old.exists());
    assert!(recent.exists());
    assert!(part.exists());
}

#[test]
fn a_poster_is_not_a_black_frame_of_the_intro() {
    let tools = app::media::discover_tools("", "", "");
    let Some(ffmpeg) = &tools.ffmpeg else { return };
    let tmp = tempfile::tempdir().expect("temp dir");
    let video = tmp.path().join("intro.mp4");
    let status = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg("color=black:size=160x120:rate=25:duration=3")
        .args([
            "-f",
            "lavfi",
            "-i",
            "color=white:size=160x120:rate=25:duration=17",
        ])
        .args(["-filter_complex", "[0][1]concat=n=2:v=1:a=0"])
        .args(["-c:v", "mpeg4"])
        .arg(&video)
        .status()
        .expect("run ffmpeg");
    assert!(status.success());
    let poster = tmp.path().join("poster.jpg");

    assert!(app::media::generate_thumbnail(&tools, &video, &poster));

    let picture = image::open(&poster).expect("open poster").to_luma8();
    let brightness =
        picture.pixels().map(|p| u64::from(p.0[0])).sum::<u64>() / picture.pixels().len() as u64;
    assert!(brightness > 200, "brightness {brightness}");
}
