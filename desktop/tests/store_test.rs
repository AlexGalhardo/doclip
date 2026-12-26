use std::path::{Path, PathBuf};

use app::domain::{MediaAsset, VaultFolder, VaultSnapshot, format_bytes};
use app::services::backend::DesktopBackend;
use app::store::{self, NewAssetRecord, VaultDeleteMode};
use laravel::Application;

/// A booted backend, plus direct access to the store calls the desktop app does not wrap.
struct Library {
    backend: DesktopBackend,
    app: Application,
    rt: tokio::runtime::Runtime,
    _tmp: tempfile::TempDir,
}

impl Library {
    fn new() -> Self {
        let tmp = tempfile::tempdir().expect("temp dir");
        let db_path = tmp.path().join("store-test.sqlite");
        let backend = DesktopBackend::boot(db_path.clone()).expect("boot backend");
        let app = app::app::configure_for_sqlite(&store::sqlite_url_for_path(&db_path), &db_path)
            .create();
        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(app.boot()).expect("boot store access");
        Self {
            backend,
            app,
            rt,
            _tmp: tmp,
        }
    }

    fn vault(&self, name: &str, parent: Option<i64>) -> VaultFolder {
        self.backend
            .create_vault_in_parent(name, parent, "")
            .expect("create vault")
    }

    /// Registers a clip backed by a real file of `size` bytes.
    fn clip(&self, vault: &VaultFolder, title: &str, size: usize) -> i64 {
        let file_name = format!("{title}.mp4");
        let path = Path::new(&vault.folder_path).join("video").join(&file_name);
        std::fs::write(&path, vec![7u8; size]).expect("write clip");
        let record = NewAssetRecord {
            vault_id: vault.id,
            category_id: None,
            title: title.into(),
            file_name,
            file_path: path.to_string_lossy().into_owned(),
            format: "mp4".into(),
            platform: "local".into(),
            source_url: String::new(),
            duration_secs: 5.0,
            width: 10,
            height: 10,
            size_bytes: 1,
            thumbnail_path: String::new(),
        };
        self.rt
            .block_on(self.app.scope(async || store::create_asset(&record).await))
            .expect("create asset")
    }

    fn snapshot(&self) -> VaultSnapshot {
        self.backend.load_snapshot().expect("snapshot")
    }

    fn find_asset(&self, id: i64) -> Option<MediaAsset> {
        self.rt
            .block_on(self.app.scope(async || store::find_asset(id).await))
            .expect("find asset")
    }

    fn find_vault(&self, id: i64) -> Option<VaultFolder> {
        self.rt
            .block_on(self.app.scope(async || store::find_vault(id).await))
            .expect("find vault")
    }
}

fn vault_of(snap: &VaultSnapshot, id: i64) -> VaultFolder {
    snap.vaults
        .iter()
        .find(|v| v.id == id)
        .cloned()
        .expect("vault in snapshot")
}

fn asset_of(snap: &VaultSnapshot, id: i64) -> MediaAsset {
    snap.assets
        .iter()
        .find(|a| a.id == id)
        .cloned()
        .expect("asset in snapshot")
}

/// The clip is listed inside `folder` and its bytes are there.
fn assert_clip_in(asset: &MediaAsset, folder: &Path, size: usize) {
    let path = PathBuf::from(&asset.file_path);
    assert!(path.starts_with(folder), "{path:?} not in {folder:?}");
    let bytes = std::fs::read(&path).expect("clip opens at its recorded path");
    assert_eq!(bytes, vec![7u8; size]);
}

#[test]
fn renaming_a_parent_moves_its_subfolders_and_their_clips() {
    let lib = Library::new();
    let parent = lib.vault("a_b", None);
    let child = lib.vault("gta6", Some(parent.id));
    let lookalike = lib.vault("axb", None);
    let lookalike_child = lib.vault("gta6", Some(lookalike.id));
    let in_parent = lib.clip(&parent, "parent_clip", 100);
    let in_child = lib.clip(&child, "child_clip", 200);
    let in_lookalike = lib.clip(&lookalike_child, "other_clip", 300);
    let png = png_512();
    lib.backend
        .set_vault_cover_from_bytes(child.id, &png)
        .expect("child cover");

    lib.backend
        .update_vault(parent.id, "renamed", None, "new text")
        .expect("rename parent");

    let snap = lib.snapshot();
    let new_parent = vault_of(&snap, parent.id);
    let new_child = vault_of(&snap, child.id);
    assert_eq!(new_parent.name, "renamed");
    assert_eq!(new_parent.description, "new text");
    assert_eq!(new_child.name, "renamed/gta6");
    let parent_dir = Path::new(&new_parent.folder_path);
    let child_dir = Path::new(&new_child.folder_path);
    assert_eq!(child_dir, parent_dir.join("gta6"));
    assert!(!Path::new(&parent.folder_path).exists());
    assert_clip_in(&asset_of(&snap, in_parent), parent_dir, 100);
    assert_clip_in(&asset_of(&snap, in_child), child_dir, 200);
    let cover = Path::new(&new_child.cover_image_path);
    assert!(cover.starts_with(child_dir) && cover.is_file());

    assert_eq!(vault_of(&snap, lookalike_child.id).name, "axb/gta6");
    assert_clip_in(
        &asset_of(&snap, in_lookalike),
        Path::new(&lookalike_child.folder_path),
        300,
    );
}

#[test]
fn renaming_onto_an_existing_directory_merges_without_losing_a_clip() {
    let lib = Library::new();
    let parent = lib.vault("clips", None);
    let child = lib.vault("gta6", Some(parent.id));
    let movable = lib.clip(&child, "movable_clip", 200);
    let blocked = lib.clip(&child, "blocked_clip", 300);
    let target = Path::new(&parent.folder_path).with_file_name("merged");
    let taken = target.join("gta6").join("video").join("blocked_clip.mp4");
    std::fs::create_dir_all(taken.parent().expect("parent")).expect("target dir");
    std::fs::write(&taken, b"somebody else's file").expect("write occupant");

    lib.backend
        .update_vault(parent.id, "merged", None, "")
        .expect("rename onto existing directory");

    let snap = lib.snapshot();
    let new_child = vault_of(&snap, child.id);
    assert_eq!(new_child.name, "merged/gta6");
    assert_eq!(Path::new(&new_child.folder_path), target.join("gta6"));
    assert_clip_in(&asset_of(&snap, movable), &target, 200);
    assert_clip_in(
        &asset_of(&snap, blocked),
        Path::new(&child.folder_path),
        300,
    );
    assert_eq!(
        std::fs::read(&taken).expect("occupant"),
        b"somebody else's file"
    );
}

#[test]
fn a_rename_the_database_refuses_puts_the_files_back() {
    let lib = Library::new();
    let parent = lib.vault("clips", None);
    let child = lib.vault("gta6", Some(parent.id));
    let id = lib.clip(&child, "child_clip", 200);
    let squatter = lib.vault("squatter", None);
    let target = Path::new(&parent.folder_path).with_file_name("wanted");
    let target_str = target.to_string_lossy().into_owned();
    lib.rt
        .block_on(lib.app.scope(async || {
            laravel::db::query!(
                "UPDATE vaults SET folder_path = {target_str} WHERE id = {squatter.id}"
            )
            .update()
            .await
        }))
        .expect("occupy the folder path");

    assert!(
        lib.backend
            .update_vault(parent.id, "wanted", None, "")
            .is_err()
    );

    let snap = lib.snapshot();
    assert_eq!(vault_of(&snap, parent.id).name, "clips");
    assert_eq!(vault_of(&snap, child.id).name, "clips/gta6");
    assert!(!target.exists());
    assert_clip_in(&asset_of(&snap, id), Path::new(&child.folder_path), 200);
}

#[cfg(windows)]
#[test]
fn a_rename_blocked_by_an_open_file_changes_nothing() {
    let lib = Library::new();
    let parent = lib.vault("clips", None);
    let child = lib.vault("gta6", Some(parent.id));
    let id = lib.clip(&child, "child_clip", 200);
    let open = std::fs::File::open(lib.find_asset(id).expect("asset").file_path).expect("open");

    assert!(
        lib.backend
            .update_vault(parent.id, "renamed", None, "")
            .is_err()
    );
    drop(open);

    let snap = lib.snapshot();
    assert_eq!(vault_of(&snap, parent.id).name, "clips");
    assert_eq!(vault_of(&snap, child.id).name, "clips/gta6");
    assert_clip_in(&asset_of(&snap, id), Path::new(&child.folder_path), 200);
}

#[test]
fn a_parent_with_subfolders_cannot_be_deleted() {
    let lib = Library::new();
    let parent = lib.vault("clips", None);
    let child = lib.vault("gta6", Some(parent.id));
    let other = lib.vault("other", None);
    let in_parent = lib.clip(&parent, "parent_clip", 100);
    let in_child = lib.clip(&child, "child_clip", 200);

    for mode in [
        VaultDeleteMode::AlsoRemoveDiskFiles,
        VaultDeleteMode::DatabaseOnly,
    ] {
        let err = lib
            .backend
            .delete_vault(parent.id, mode)
            .expect_err("refused");
        assert!(err.contains("1 subfolder"), "{err}");
        assert!(
            lib.backend
                .delete_vault_with_transfer(parent.id, Some(other.id), mode)
                .is_err()
        );
    }

    let snap = lib.snapshot();
    assert_eq!(asset_of(&snap, in_parent).vault_id, parent.id);
    assert_clip_in(
        &asset_of(&snap, in_parent),
        Path::new(&parent.folder_path),
        100,
    );
    assert_clip_in(
        &asset_of(&snap, in_child),
        Path::new(&child.folder_path),
        200,
    );

    for id in [child.id, parent.id] {
        lib.backend
            .delete_vault(id, VaultDeleteMode::AlsoRemoveDiskFiles)
            .expect("delete once empty of subfolders");
    }
    assert!(!Path::new(&parent.folder_path).exists());
}

#[cfg(windows)]
#[test]
fn an_item_stays_listed_when_its_file_cannot_be_deleted() {
    use std::os::windows::fs::OpenOptionsExt as _;

    let lib = Library::new();
    let vault = lib.vault("clips", None);
    let id = lib.clip(&vault, "locked_clip", 100);
    let path = lib.find_asset(id).expect("asset").file_path;
    let open = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .expect("lock the file");

    assert!(lib.backend.delete_asset(id).is_err());
    drop(open);
    assert_clip_in(
        &asset_of(&lib.snapshot(), id),
        Path::new(&vault.folder_path),
        100,
    );

    lib.backend.delete_asset(id).expect("delete once unlocked");
    assert!(!Path::new(&path).exists());
    assert_eq!(lib.find_asset(id), None);
}

#[test]
fn an_item_whose_file_is_already_gone_can_be_deleted() {
    let lib = Library::new();
    let vault = lib.vault("clips", None);
    let id = lib.clip(&vault, "gone_clip", 100);
    std::fs::remove_file(lib.find_asset(id).expect("asset").file_path).expect("remove file");

    lib.backend.delete_asset(id).expect("delete the row");

    assert_eq!(lib.find_asset(id), None);
}

#[test]
fn total_disk_usage_counts_a_subfolder_once() {
    let lib = Library::new();
    let before = lib.snapshot().total_size_bytes;
    let parent = lib.vault("clips", None);
    let child = lib.vault("gta6", Some(parent.id));
    lib.clip(&parent, "parent_clip", 100);
    lib.clip(&child, "child_clip", 200);

    let snap = lib.snapshot();

    assert_eq!(vault_of(&snap, parent.id).size_bytes, 300);
    assert_eq!(vault_of(&snap, child.id).size_bytes, 200);
    assert_eq!(
        snap.total_size_bytes - before,
        300,
        "{}",
        format_bytes(snap.total_size_bytes)
    );
}

#[test]
fn single_lookups_match_the_snapshot() {
    let lib = Library::new();
    let parent = lib.vault("clips", None);
    let child = lib.vault("gta6", Some(parent.id));
    lib.clip(&parent, "parent_clip", 100);
    let in_child = lib.clip(&child, "child_clip", 200);
    let missing_file = lib.clip(&child, "missing_clip", 50);
    std::fs::remove_file(lib.find_asset(missing_file).expect("asset").file_path).expect("remove");
    let category = lib
        .backend
        .create_category("lookup")
        .expect("create category");
    lib.backend
        .update_asset(in_child, "child_clip", Some(category.id))
        .expect("set category");

    let snap = lib.snapshot();

    assert_eq!(asset_of(&snap, in_child).category_name, "LOOKUP");
    for asset in &snap.assets {
        assert_eq!(lib.find_asset(asset.id).as_ref(), Some(asset));
    }
    for vault in &snap.vaults {
        assert_eq!(lib.find_vault(vault.id).as_ref(), Some(vault));
    }
    assert_eq!(lib.find_asset(i64::MAX), None);
    assert_eq!(lib.find_vault(i64::MAX), None);
}

/// Just the header the cover check reads: a 512x512 PNG.
fn png_512() -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&512u32.to_be_bytes());
    png.extend_from_slice(&512u32.to_be_bytes());
    png.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    png
}
