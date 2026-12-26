use std::path::{Path, PathBuf};

use app::domain::VaultSnapshot;
use app::services::backend::DesktopBackend;
use app::store::{self, NewAssetRecord};

const DB: &str = "doclip.sqlite";

fn open(library: &Path) -> DesktopBackend {
    DesktopBackend::boot(library.join(DB)).expect("open library")
}

/// Runs store calls the desktop app does not wrap on a closed library.
fn on_store<T>(library: &Path, work: impl AsyncFnOnce() -> laravel::Result<T>) -> T {
    let db_path = library.join(DB);
    let app =
        app::app::configure_for_sqlite(&store::sqlite_url_for_path(&db_path), &db_path).create();
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        app.boot().await.expect("boot store access");
        app.scope(work).await.expect("store call")
    })
}

fn add_clip(library: &Path, vault_id: i64, folder: &str, title: &str) {
    let file_path = Path::new(folder).join("video").join(format!("{title}.mp4"));
    let poster = library.join("thumbnails").join(format!("{title}.jpg"));
    std::fs::write(&file_path, title).expect("write clip");
    std::fs::write(&poster, title).expect("write poster");
    let record = NewAssetRecord {
        vault_id,
        category_id: None,
        title: title.into(),
        file_name: format!("{title}.mp4"),
        file_path: file_path.to_string_lossy().into_owned(),
        format: "mp4".into(),
        platform: "local".into(),
        source_url: String::new(),
        duration_secs: 5.0,
        width: 10,
        height: 10,
        size_bytes: 1,
        thumbnail_path: poster.to_string_lossy().into_owned(),
    };
    on_store(library, async || store::create_asset(&record).await);
}

/// A playlist with a cover, a subfolder and an empty playlist; one clip in each of the first two.
fn create_library(library: &Path) {
    let backend = open(library);
    let clips = backend.create_vault("clips", None, "").expect("playlist");
    let sub = backend
        .create_vault_in_parent("gta6", Some(clips.id), "")
        .expect("subfolder");
    backend.create_vault("empty", None, "").expect("empty");
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend_from_slice(&512u32.to_be_bytes());
    png.extend_from_slice(&512u32.to_be_bytes());
    png.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    backend
        .set_vault_cover_from_bytes(clips.id, &png)
        .expect("cover");
    drop(backend);
    add_clip(library, clips.id, &clips.folder_path, "parent_clip");
    add_clip(library, sub.id, &sub.folder_path, "child_clip");
}

/// Moves a closed library. SQLite may take a moment to let go of its files on Windows.
fn move_library(from: &Path, to: &Path) {
    for _ in 0..100 {
        if std::fs::rename(from, to).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    std::fs::rename(from, to).expect("move library");
}

fn paths(snap: &VaultSnapshot) -> Vec<PathBuf> {
    snap.vaults
        .iter()
        .flat_map(|v| [&v.folder_path, &v.cover_image_path])
        .chain(
            snap.assets
                .iter()
                .flat_map(|a| [&a.file_path, &a.thumbnail_path]),
        )
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// Every path of the library exists and is inside `library`.
fn assert_all_in(library: &Path) {
    let snap = open(library).load_snapshot().expect("snapshot");
    assert_eq!(snap.assets.len(), 2);
    for path in paths(&snap) {
        assert!(path.starts_with(library), "{path:?} not in {library:?}");
        assert!(path.exists(), "{path:?} is missing");
    }
}

#[test]
fn a_moved_library_finds_everything_again_every_time() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let [first, second] = ["first", "second"].map(|name| tmp.path().join(name));
    std::fs::create_dir(&first).expect("create dir");
    create_library(&first);
    assert_all_in(&first);

    for (from, to) in [(&first, &second), (&second, &first), (&first, &second)] {
        move_library(from, to);
        assert_all_in(to);
        assert_all_in(to);
        assert!(!from.exists(), "{from:?} was created again");
    }
}

#[test]
fn an_empty_playlist_lost_in_a_copy_follows_the_library() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let [first, second] = ["first", "second"].map(|name| tmp.path().join(name));
    std::fs::create_dir(&first).expect("create dir");
    create_library(&first);
    move_library(&first, &second);
    std::fs::remove_dir_all(second.join("exports").join("empty")).expect("lose the empty folder");

    assert_all_in(&second);
}

#[test]
fn another_library_in_the_old_place_is_not_mistaken_for_this_one() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let [first, second] = ["first", "second"].map(|name| tmp.path().join(name));
    std::fs::create_dir(&first).expect("create dir");
    create_library(&first);
    move_library(&first, &second);
    std::fs::create_dir(&first).expect("create dir");
    open(&first)
        .create_vault("clips", None, "")
        .expect("same folder name in the other library");

    assert_all_in(&second);
}

#[test]
fn a_clip_missing_in_both_places_stays_as_it_is() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let [first, second] = ["first", "second"].map(|name| tmp.path().join(name));
    std::fs::create_dir(&first).expect("create dir");
    create_library(&first);
    let old_path = open(&first)
        .load_snapshot()
        .expect("snapshot")
        .assets
        .into_iter()
        .find(|asset| asset.title == "child_clip")
        .expect("child clip")
        .file_path;
    std::fs::remove_file(&old_path).expect("lose the clip");
    move_library(&first, &second);

    let snap = open(&second).load_snapshot().expect("snapshot");

    for asset in &snap.assets {
        if asset.title == "child_clip" {
            assert_eq!(asset.file_path, old_path);
        } else {
            assert!(Path::new(&asset.file_path).starts_with(&second));
        }
    }
}

#[test]
fn a_copy_keeps_using_the_original_files_while_they_exist() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let [original, copy] = ["original", "copy"].map(|name| tmp.path().join(name));
    std::fs::create_dir(&original).expect("create dir");
    create_library(&original);
    // SQLite deletes its log when the last connection closes, which is not immediate.
    for _ in 0..100 {
        if !original.join(format!("{DB}-wal")).exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    copy_dir(&original, &copy);

    let snap = open(&copy).load_snapshot().expect("snapshot");

    for path in paths(&snap) {
        assert!(path.starts_with(&original), "{path:?}");
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create dir");
    for entry in std::fs::read_dir(from).expect("read dir").flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}
