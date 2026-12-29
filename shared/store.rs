use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use chrono::Local;
use laravel::db;

use crate::auth::{self, Attempts};
use crate::domain::{
    AppPrefs, AuthSession, CATEGORY_COLOR_PALETTE, Category, DEFAULT_CATEGORIES, DEFAULT_VAULTS,
    HistoryEntry, MAX_CATEGORIES, MAX_VAULT_DEPTH, MediaAsset, UserAccount, VaultFolder,
    VaultSnapshot, compute_directory_size, ensure_vault_subfolders, sanitize_category_name,
    sanitize_vault_folder_name, validate_asset_name, vault_depth, vault_folder_to_category_name,
    vault_media_subdir,
};

/// Input payload for registering a new media asset in SQLite.
#[derive(Debug, Clone)]
pub struct NewAssetRecord {
    pub vault_id: i64,
    pub category_id: Option<i64>,
    pub title: String,
    pub file_name: String,
    pub file_path: String,
    pub format: String,
    pub platform: String,
    pub source_url: String,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub thumbnail_path: String,
}

/// Deletion mode when removing a Vault folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultDeleteMode {
    DatabaseOnly,
    AlsoRemoveDiskFiles,
}

/// Every folder keeps its own media in `video/` and `audio/`, so a subfolder with one of these names
/// would be the same directory.
const RESERVED_SUBFOLDER_NAMES: [&str; 2] = ["video", "audio"];

fn ensure_subfolder_name_is_free_to_use(name: &str) -> laravel::Result<()> {
    if RESERVED_SUBFOLDER_NAMES.contains(&name) {
        return Err(laravel::Error::msg(format!(
            "A subfolder cannot be called '{name}': the parent folder keeps its own files there. Choose another name."
        )));
    }
    Ok(())
}

/// Converts a filesystem path into a SQLite connection URL.
#[must_use]
pub fn sqlite_url_for_path(path: &Path) -> String {
    if path.as_os_str() == ":memory:" {
        return "sqlite::memory:".to_string();
    }
    let normalized = path.to_string_lossy().replace('\\', "/");
    format!("sqlite:{normalized}?mode=rwc")
}

/// Locates the repository root holding `shared/` and/or `exports/` by walking up from `cwd` or `current_exe`.
fn find_project_root() -> Option<PathBuf> {
    let mut seeds = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        seeds.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        seeds.push(dir.to_path_buf());
    }
    for seed in seeds {
        let mut cur: Option<&Path> = Some(seed.as_path());
        for _ in 0..5 {
            let Some(dir) = cur else { break };
            if dir.join("shared").is_dir()
                && (dir.join("exports").is_dir() || dir.join("desktop").is_dir())
            {
                return Some(dir.to_path_buf());
            }
            cur = dir.parent();
        }
    }
    None
}

const DB_FILE_NAME: &str = "doclip.sqlite";

/// Places where the database may live. The first two are explicit choices and always win.
#[derive(Default)]
struct DbCandidates {
    from_env: Option<PathBuf>,
    project_root: Option<PathBuf>,
    exe_dir: Option<PathBuf>,
    user_data_dir: Option<PathBuf>,
    /// Whether a new library may be created beside the executable when that folder is writable.
    /// Only on Windows, outside Program Files: elsewhere that folder belongs to the system or is
    /// inside the `.app`, which an update replaces as a whole.
    portable_allowed: bool,
}

/// Picks the database to open. A library that already exists is preferred over any place where a
/// new one could be created, so that changing the rules for new libraries never hides an old one.
fn choose_db_path(
    candidates: DbCandidates,
    exists: impl Fn(&Path) -> bool,
    is_writable: impl Fn(&Path) -> bool,
) -> PathBuf {
    if let Some(path) = candidates.from_env {
        return path;
    }
    if let Some(root) = candidates.project_root {
        return root.join("shared").join(DB_FILE_NAME);
    }
    let beside_exe = candidates.exe_dir.as_deref().map(databases_beside_exe);
    let in_user_dir = candidates.user_data_dir.map(|dir| dir.join(DB_FILE_NAME));

    if let Some(existing) = beside_exe
        .iter()
        .flatten()
        .chain(&in_user_dir)
        .find(|path| exists(path))
    {
        return existing.clone();
    }
    let portable = candidates
        .exe_dir
        .map(|dir| new_portable_database(&dir, &exists));
    match (portable, in_user_dir) {
        (Some(portable), Some(in_user_dir)) => {
            let folder_is_usable = portable.parent().is_some_and(&is_writable);
            if candidates.portable_allowed && folder_is_usable {
                portable
            } else {
                in_user_dir
            }
        }
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => PathBuf::from(DB_FILE_NAME),
    }
}

/// Where versions of DoClip have kept a database beside the executable, preferred first.
fn databases_beside_exe(exe_dir: &Path) -> [PathBuf; 2] {
    [
        exe_dir.join("shared").join(DB_FILE_NAME),
        exe_dir.join(DB_FILE_NAME),
    ]
}

fn new_portable_database(exe_dir: &Path, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let shared_dir = exe_dir.join("shared");
    if exists(&shared_dir) {
        shared_dir.join(DB_FILE_NAME)
    } else {
        exe_dir.join(DB_FILE_NAME)
    }
}

/// The folder for the data of the current user, without creating it.
fn user_data_dir() -> Option<PathBuf> {
    let folder = |key: &str| {
        std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if cfg!(windows) {
        folder("LOCALAPPDATA").map(|dir| dir.join("DoClip"))
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|home| home.join("Library/Application Support/DoClip"))
    } else {
        folder("XDG_DATA_HOME")
            .or_else(|| folder("HOME").map(|home| home.join(".local/share")))
            .map(|dir| dir.join("doclip"))
    }
}

/// Program Files, for 64-bit and 32-bit programs.
fn program_files_dirs() -> Vec<PathBuf> {
    ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .collect()
}

/// An administrator can write there, but the library would be read-only for everyone else.
fn is_in_program_files(exe_dir: &Path, program_files: &[PathBuf]) -> bool {
    let exe_dir = exe_dir.to_string_lossy();
    program_files.iter().any(|dir| is_inside(&exe_dir, dir))
}

/// Permissions alone do not tell, so a file is created and deleted.
fn is_writable_dir(dir: &Path) -> bool {
    let probe = dir.join(format!(".doclip-write-test-{}", std::process::id()));
    let created = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = std::fs::remove_file(&probe);
    }
    created
}

/// The database named by the environment: `DATABASE_URL` comes before `DOCLIP_DB_PATH`.
#[must_use]
pub fn db_path_from_env(
    database_url: Option<&str>,
    doclip_db_path: Option<&str>,
) -> Option<PathBuf> {
    let from_url = database_url.map(str::trim).and_then(|url| {
        let cleaned = url
            .strip_prefix("sqlite://")
            .or_else(|| url.strip_prefix("sqlite:"))
            .or_else(|| url.strip_prefix("file:"))
            .unwrap_or(url);
        cleaned.split('?').next().filter(|path| !path.is_empty())
    });
    from_url
        .or_else(|| {
            doclip_db_path
                .map(str::trim)
                .filter(|path| !path.is_empty())
        })
        .map(PathBuf::from)
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
}

/// Resolves the default SQLite path. In a source checkout it is `<project>/shared/doclip.sqlite`, so
/// that desktop, web, and local mobile previews share a single easy-to-find database file; the
/// other cases are listed in `docs/database-schema.md`.
#[must_use]
pub fn resolve_default_db_path() -> PathBuf {
    let variable = |name: &str| std::env::var(name).ok();
    choose_db_path(
        DbCandidates {
            from_env: db_path_from_env(
                variable("DATABASE_URL").as_deref(),
                variable("DOCLIP_DB_PATH").as_deref(),
            ),
            project_root: find_project_root()
                .filter(|root| std::fs::create_dir_all(root.join("shared")).is_ok()),
            exe_dir: exe_dir(),
            user_data_dir: user_data_dir(),
            portable_allowed: cfg!(windows)
                && !exe_dir().is_some_and(|dir| is_in_program_files(&dir, &program_files_dirs())),
        },
        Path::exists,
        is_writable_dir,
    )
}

/// [`resolve_default_db_path`] for an app that must be able to write to its library.
///
/// # Errors
/// Returns an error naming the library when there is one beside the executable and that folder is
/// read-only. Opening another place instead would look like every clip had been lost.
pub fn resolve_usable_db_path() -> Result<PathBuf, String> {
    let db_path = resolve_default_db_path();
    let beside_exe = exe_dir().is_some_and(|dir| databases_beside_exe(&dir).contains(&db_path));
    if beside_exe {
        ensure_library_is_writable(&db_path, is_writable_dir)?;
    }
    Ok(db_path)
}

fn ensure_library_is_writable(
    db_path: &Path,
    is_writable: impl Fn(&Path) -> bool,
) -> Result<(), String> {
    if !db_path.exists() || db_path.parent().is_none_or(is_writable) {
        return Ok(());
    }
    Err(format!(
        "Your DoClip library is in a folder this user cannot write to: {}\n\nNothing was changed, and no other library was opened in its place. Give your user permission to write in that folder and open DoClip again.",
        db_path.display()
    ))
}

/// Locates the project root (or executable parent) that holds default `uploads/` and `exports/` dirs.
/// When `db_path` is explicitly rooted (e.g., `<project>/shared/doclip.sqlite` or a test `TempDir`),
/// resolves relative to `db_path` first so isolated databases never leak into the repository `exports/`.
fn resolve_workspace_root(db_path: &Path) -> Option<PathBuf> {
    if db_path.as_os_str() != ":memory:"
        && let Some(parent) = db_path.parent().filter(|p| !p.as_os_str().is_empty())
    {
        if parent
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("shared"))
            && let Some(grand) = parent.parent()
            && !grand.as_os_str().is_empty()
        {
            return Some(grand.to_path_buf());
        }
        return Some(parent.to_path_buf());
    }
    find_project_root()
}

/// Resolves the default root directory where Vault folders are saved (`exports/` by default).
#[must_use]
pub fn resolve_default_vault_root(db_path: &Path) -> PathBuf {
    if let Some(root) = resolve_workspace_root(db_path) {
        let exports = root.join("exports");
        if std::fs::create_dir_all(&exports).is_ok() {
            return exports;
        }
    }
    let fallback = PathBuf::from("exports");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

/// Resolves the default directory where uploaded files are archived (`uploads/` by default).
#[must_use]
pub fn resolve_uploads_dir(db_path: &Path) -> PathBuf {
    if let Some(root) = resolve_workspace_root(db_path) {
        let uploads = root.join("uploads");
        if std::fs::create_dir_all(&uploads).is_ok() {
            return uploads;
        }
    }
    let fallback = PathBuf::from("uploads");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

/// Resolves the thumbnail cache directory beside the database.
#[must_use]
pub fn resolve_thumb_dir(db_path: &Path) -> PathBuf {
    let base = db_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let dir = base.join("thumbnails");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Configures SQLite pragmas for WAL concurrency and foreign key integrity.
pub async fn configure_sqlite_pragmas() -> laravel::Result<()> {
    db::query!("PRAGMA journal_mode = WAL;").statement().await?;
    db::query!("PRAGMA foreign_keys = ON;").statement().await?;
    db::query!("PRAGMA busy_timeout = 5000;")
        .statement()
        .await?;
    Ok(())
}

fn now_timestamp() -> String {
    Local::now().format("%d/%m/%Y %H:%M").to_string()
}

/// Ensures the default categories and Vault folders exist. It creates no account: each app asks for
/// one on its first screen.
pub async fn ensure_seeded(default_vault_root: &Path) -> laravel::Result<()> {
    relink_moved_library(default_vault_root).await?;
    let now = now_timestamp();

    // 1. Migrate any legacy mixed-case categories to UPPERCASE ASCII and seed linked default categories
    let legacy_cat_renames = [
        ("Risadas", "RISADAS", "risadas"),
        ("Danças", "DANCANDO", "dancando"),
        ("Não Acredito", "NAO ACREDITO", "nao-acredito"),
        ("Games", "GAMES", "games"),
        ("Filmes", "FILMES", "filmes"),
    ];
    for (old_name, new_name, new_slug) in legacy_cat_renames {
        let already = db::query!("SELECT id FROM categories WHERE UPPER(name) = {new_name}")
            .select()
            .await?;
        if already.is_empty() {
            let _ = db::query!(
                "UPDATE categories SET name = {new_name}, slug = {new_slug} WHERE name = {old_name}"
            )
            .update()
            .await;
        }
    }
    // Remove unused legacy "Chorando" category only if zero assets reference it
    let chorando_rows = db::query!(
        "SELECT c.id, (SELECT COUNT(*) FROM assets a WHERE a.category_id = c.id) AS cnt
           FROM categories c
          WHERE c.name = 'Chorando'"
    )
    .select()
    .await?;
    for row in chorando_rows {
        let cid: i64 = row.try_get("id")?;
        let cnt: i64 = row.try_get("cnt")?;
        if cnt == 0 {
            let _ = db::query!("DELETE FROM categories WHERE id = {cid}")
                .delete()
                .await;
        }
    }

    for (idx, &(name, slug, color)) in DEFAULT_CATEGORIES.iter().enumerate() {
        let sort_order = i64::try_from(idx + 1).unwrap_or(0);
        let exists =
            db::query!("SELECT id FROM categories WHERE UPPER(name) = {name} OR slug = {slug}")
                .select()
                .await?;
        if exists.is_empty() {
            db::query!(
                "INSERT OR IGNORE INTO categories (name, slug, color, sort_order)
                 VALUES ({name}, {slug}, {color}, {sort_order})"
            )
            .insert()
            .await?;
        }
    }

    // 2. Remove legacy empty starter vaults outside `exports/` and ensure all 7 default snake_case
    //    Vault folders (`games`, `risadas`, `dancando`, `comemoracao`, `filmes`, `outros`, `nao_acredito`)
    //    exist inside `exports/` with both `video/` and `audio/` subfolders.
    let legacy_names = ["Geral", "Reels & Shorts", "Reações"];
    for legacy in legacy_names {
        let rows = db::query!(
            "SELECT v.id, v.folder_path,
                    (SELECT COUNT(*) FROM assets a WHERE a.vault_id = v.id) AS cnt
               FROM vaults v
              WHERE v.name = {legacy}"
        )
        .select()
        .await?;
        for row in rows {
            let vid: i64 = row.try_get("id")?;
            let cnt: i64 = row.try_get("cnt")?;
            let fpath: String = row.try_get("folder_path")?;
            if cnt == 0 {
                let _ = db::query!("DELETE FROM vaults WHERE id = {vid}")
                    .delete()
                    .await;
                let p = Path::new(&fpath);
                if p.is_dir() && std::fs::read_dir(p).is_ok_and(|mut d| d.next().is_none()) {
                    let _ = std::fs::remove_dir(p);
                }
            }
        }
    }

    // Remove legacy empty `Videos/DoClip` folder if it was created by v1.0.0
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let old_dir = PathBuf::from(home).join("Videos").join("DoClip");
        if old_dir.is_dir() && compute_directory_size(&old_dir) == 0 {
            let _ = std::fs::remove_dir_all(&old_dir);
        }
    }

    let _ = std::fs::create_dir_all(default_vault_root);

    for &(name, desc) in DEFAULT_VAULTS {
        let folder = default_vault_root.join(name);
        let _ = ensure_vault_subfolders(&folder);
        let folder_str = folder.to_string_lossy().to_string();
        let existing = db::query!("SELECT id FROM vaults WHERE name = {name}")
            .select()
            .await?;
        if existing.is_empty() {
            db::query!(
                "INSERT OR IGNORE INTO vaults (name, folder_path, description, created_at, updated_at)
                 VALUES ({name}, {folder_str}, {desc}, {now}, {now})"
            )
            .insert()
            .await?;
        }
    }

    // 3. Guarantee every root Vault folder has its linked UPPERCASE category. A subfolder got its own
    //    when it was created, unless it came in a batch that must not fill the categories.
    let all_vault_rows = db::query!("SELECT name FROM vaults").select().await?;
    for vrow in all_vault_rows {
        let vname: String = vrow.try_get("name")?;
        if !vname.contains('/') {
            let _ = ensure_category_for_vault(&vname).await;
        }
    }

    Ok(())
}

/// The `exports/` folder a vault was created in: its path without the parts that are its name.
/// `None` for a folder that does not follow that layout, which nothing can be said about.
fn stored_exports_root(folder_path: &str, vault_name: &str) -> Option<PathBuf> {
    let mut root = Path::new(folder_path);
    for part in vault_name.rsplit('/') {
        if !root.file_name()?.eq_ignore_ascii_case(part) {
            return None;
        }
        root = root.parent()?;
    }
    Some(root.to_path_buf())
}

fn is_same_dir(a: &Path, b: &Path) -> bool {
    let comparable = |dir: &Path| {
        let full = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
        if cfg!(windows) {
            PathBuf::from(full.to_string_lossy().to_lowercase())
        } else {
            full
        }
    };
    comparable(a) == comparable(b)
}

/// Points the rows of a library whose folder was moved, or that came back on another drive letter,
/// at the files that are now beside the database. No file is moved or deleted.
///
/// Rows hold full paths. When every folder is where the rows say, this costs one query and nothing
/// else; a folder root that is somewhere else costs one file test, of a clip it should have.
async fn relink_moved_library(exports_root: &Path) -> laravel::Result<()> {
    let Some(library) = exports_root.parent() else {
        return Ok(());
    };
    let rows = db::query!(
        "SELECT v.name, v.folder_path,
                (SELECT a.file_path FROM assets a WHERE a.vault_id = v.id LIMIT 1) AS clip
           FROM vaults v"
    )
    .select()
    .await?;
    let mut known_paths: HashMap<PathBuf, (Option<String>, String)> = HashMap::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        let folder: String = row.try_get("folder_path")?;
        let clip: Option<String> = row.try_get("clip")?;
        let Some(root) = stored_exports_root(&folder, &name) else {
            continue;
        };
        if !is_same_dir(&root, exports_root) {
            let known = known_paths.entry(root).or_insert((None, folder));
            known.0 = known.0.take().or(clip);
        }
    }

    for (root, (clip, folder)) in known_paths {
        // A clip tells more than the folder: another library may be on the old drive letter.
        let stayed = Path::new(clip.as_ref().unwrap_or(&folder)).exists();
        if !stayed && let Some(old_library) = root.parent() {
            relink_rows(old_library, library).await?;
        }
    }
    Ok(())
}

async fn relink_rows(old_library: &Path, library: &Path) -> laravel::Result<()> {
    let new_place = |path: &str| {
        rebase_path(path, old_library, library).map(|new| new.to_string_lossy().into_owned())
    };
    let found_only_in_new_place = |path: &str| {
        new_place(path).filter(|new| Path::new(new).is_file() && !Path::new(path).exists())
    };

    let mut clips = Vec::new();
    let mut clips_left_behind = false;
    let rows = db::query!("SELECT id, file_path, thumbnail_path FROM assets")
        .select()
        .await?;
    for row in rows {
        let id: i64 = row.try_get("id")?;
        let file_path: String = row.try_get("file_path")?;
        let poster: String = row.try_get("thumbnail_path")?;
        let new_file = found_only_in_new_place(&file_path);
        clips_left_behind |= new_file.is_none()
            && is_inside(&file_path, old_library)
            && Path::new(&file_path).exists();
        let new_poster = found_only_in_new_place(&poster);
        if new_file.is_some() || new_poster.is_some() {
            clips.push((
                id,
                new_file.unwrap_or(file_path),
                new_poster.unwrap_or(poster),
            ));
        }
    }
    // Then the old folders are gone, or belong to another library that is there now.
    let whole_library_moved = !clips.is_empty() && !clips_left_behind;

    let mut folders = Vec::new();
    let rows = db::query!("SELECT id, folder_path, cover_image_path FROM vaults")
        .select()
        .await?;
    for row in rows {
        let id: i64 = row.try_get("id")?;
        let folder: String = row.try_get("folder_path")?;
        let cover: String = row.try_get("cover_image_path").unwrap_or_default();
        let Some(new_folder) = new_place(&folder) else {
            continue;
        };
        let found = Path::new(&new_folder).is_dir() && !Path::new(&folder).exists();
        // An empty folder is often lost in a copy or a zip, and has to follow the others.
        if found || (whole_library_moved && ensure_vault_subfolders(Path::new(&new_folder)).is_ok())
        {
            let new_cover = new_place(&cover).filter(|new| Path::new(new).is_file());
            folders.push((id, new_folder, new_cover.unwrap_or(cover)));
        }
    }
    if clips.is_empty() && folders.is_empty() {
        return Ok(());
    }

    // `OR IGNORE`: a path that another row already has must not keep the app from starting.
    db::transaction(async |_| {
        for (id, folder, cover) in &folders {
            db::query!(
                "UPDATE OR IGNORE vaults SET folder_path = {folder}, cover_image_path = {cover}
                  WHERE id = {id}"
            )
            .update()
            .await?;
        }
        for (id, file_path, poster) in &clips {
            db::query!(
                "UPDATE OR IGNORE assets SET file_path = {file_path}, thumbnail_path = {poster}
                  WHERE id = {id}"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await
}

/// Creates a new UPPERCASE alphanumeric category (max 20 total, no special chars, no duplicates).
pub async fn create_category(raw_name: &str) -> laravel::Result<Category> {
    let (upper_name, slug) = sanitize_category_name(raw_name).map_err(laravel::Error::msg)?;

    let existing =
        db::query!("SELECT id FROM categories WHERE UPPER(name) = {upper_name} OR slug = {slug}")
            .select()
            .await?;
    if !existing.is_empty() {
        return Err(laravel::Error::msg(format!(
            "Category '{upper_name}' already exists."
        )));
    }

    let count_i64 = db::query!("SELECT COUNT(*) FROM categories")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let count = usize::try_from(count_i64).unwrap_or(0);
    if count >= MAX_CATEGORIES {
        return Err(laravel::Error::msg(format!(
            "Category limit reached ({MAX_CATEGORIES} maximum)."
        )));
    }

    let color = CATEGORY_COLOR_PALETTE[count % CATEGORY_COLOR_PALETTE.len()].to_string();
    let sort_order = count_i64 + 1;

    let id = db::query!(
        "INSERT INTO categories (name, slug, color, sort_order)
         VALUES ({upper_name}, {slug}, {color}, {sort_order})
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("Failed to insert category into SQLite."))?;

    let _ = record_history(
        "category_created",
        "category",
        &upper_name,
        &format!("slug={slug}"),
    )
    .await;

    Ok(Category {
        id,
        name: upper_name,
        slug,
        color,
        sort_order,
    })
}

/// Renames an existing category enforcing strictly UPPERCASE alphanumeric characters and uniqueness.
pub async fn update_category(category_id: i64, raw_name: &str) -> laravel::Result<Category> {
    let (upper_name, slug) = sanitize_category_name(raw_name).map_err(laravel::Error::msg)?;

    let current_rows =
        db::query!("SELECT id, name, color, sort_order FROM categories WHERE id = {category_id}")
            .select()
            .await?;
    let Some(cur) = current_rows.into_iter().next() else {
        return Err(laravel::Error::msg("Category not found."));
    };
    let old_name: String = cur.try_get("name")?;
    let color: String = cur.try_get("color")?;
    let sort_order: i64 = cur.try_get("sort_order")?;

    let dup = db::query!(
        "SELECT id FROM categories
          WHERE id != {category_id}
            AND (UPPER(name) = {upper_name} OR slug = {slug})
          LIMIT 1"
    )
    .select()
    .await?;
    if !dup.is_empty() {
        return Err(laravel::Error::msg(format!(
            "Category '{upper_name}' already exists."
        )));
    }

    db::query!("UPDATE categories SET name = {upper_name}, slug = {slug} WHERE id = {category_id}")
        .update()
        .await?;

    let _ = record_history(
        "category_updated",
        "category",
        &upper_name,
        &format!("renamed from {old_name}"),
    )
    .await;

    Ok(Category {
        id: category_id,
        name: upper_name,
        slug,
        color,
        sort_order,
    })
}

/// Moves all media assets assigned to `source_category_id` to `target_category_id` (or uncategorized when `None`).
pub async fn move_all_assets_between_categories(
    source_category_id: i64,
    target_category_id: Option<i64>,
) -> laravel::Result<usize> {
    if target_category_id == Some(source_category_id) {
        return Err(laravel::Error::msg(
            "Source and destination categories must be different.",
        ));
    }

    let src_rows = db::query!("SELECT name FROM categories WHERE id = {source_category_id}")
        .select()
        .await?;
    let Some(src_row) = src_rows.into_iter().next() else {
        return Err(laravel::Error::msg("Source category not found."));
    };
    let src_name: String = src_row.try_get("name")?;

    let target_label = if let Some(tid) = target_category_id {
        let dst_rows = db::query!("SELECT name FROM categories WHERE id = {tid}")
            .select()
            .await?;
        let Some(dst_row) = dst_rows.into_iter().next() else {
            return Err(laravel::Error::msg("Destination category not found."));
        };
        dst_row.try_get::<String>("name")?
    } else {
        "UNCATEGORIZED".to_string()
    };

    let count_i64 =
        db::query!("SELECT COUNT(*) FROM assets WHERE category_id = {source_category_id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    let moved = usize::try_from(count_i64).unwrap_or(0);

    if moved > 0 {
        let now = now_timestamp();
        db::query!(
            "UPDATE assets
                SET category_id = {target_category_id}, updated_at = {now}
              WHERE category_id = {source_category_id}"
        )
        .update()
        .await?;

        let _ = record_history(
            "category_assets_moved",
            "category",
            &src_name,
            &format!("moved {moved} item(s) to {target_label}"),
        )
        .await;
    }

    Ok(moved)
}

/// Deletes a category, optionally moving all its assets to `target_category_id` beforehand.
pub async fn delete_category(
    category_id: i64,
    target_category_id: Option<i64>,
) -> laravel::Result<usize> {
    if target_category_id == Some(category_id) {
        return Err(laravel::Error::msg(
            "Destination category cannot be the same as the category being deleted.",
        ));
    }
    let rows = db::query!("SELECT name FROM categories WHERE id = {category_id}")
        .select()
        .await?;
    let Some(row) = rows.into_iter().next() else {
        return Err(laravel::Error::msg("Category not found."));
    };
    let name: String = row.try_get("name")?;

    let moved = if target_category_id.is_some() {
        move_all_assets_between_categories(category_id, target_category_id).await?
    } else {
        0
    };

    db::query!("DELETE FROM categories WHERE id = {category_id}")
        .delete()
        .await?;

    let details = if moved > 0 {
        format!("transferred {moved} item(s) before delete")
    } else {
        "deleted".to_string()
    };
    let _ = record_history("category_deleted", "category", &name, &details).await;

    Ok(moved)
}

/// Ensures the linked UPPERCASE category for a Vault folder exists (no-op if already present or at cap).
pub async fn ensure_category_for_vault(vault_name: &str) -> laravel::Result<Option<Category>> {
    let cat_name = vault_folder_to_category_name(vault_name);
    let rows = db::query!(
        "SELECT id, name, slug, color, sort_order FROM categories WHERE UPPER(name) = {cat_name}"
    )
    .select()
    .await?;
    if let Some(row) = rows.into_iter().next() {
        return Ok(Some(Category {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            slug: row.try_get("slug")?,
            color: row.try_get("color")?,
            sort_order: row.try_get("sort_order")?,
        }));
    }
    match create_category(&cat_name).await {
        Ok(cat) => Ok(Some(cat)),
        Err(_) => Ok(None),
    }
}

/// Validates an asset name (4..=128 chars) and ensures no other asset anywhere uses the same name.
pub async fn assert_unique_asset_name(
    raw_name: &str,
    exclude_asset_id: Option<i64>,
) -> laravel::Result<String> {
    let clean = validate_asset_name(raw_name).map_err(laravel::Error::msg)?;
    let lower_stem = clean.to_ascii_lowercase();
    let lower_dot = format!("{lower_stem}.");
    let exclude_id = exclude_asset_id.unwrap_or(-1);

    let dup = db::query!(
        "SELECT id, title FROM assets
          WHERE id != {exclude_id}
            AND (LOWER(title) = {lower_stem}
                 OR LOWER(file_name) = {lower_dot} || LOWER(format))
          LIMIT 1"
    )
    .select()
    .await?;

    if !dup.is_empty() {
        return Err(laravel::Error::msg(format!(
            "An asset named '{clean}' already exists. Duplicate names are blocked across all folders and categories."
        )));
    }
    Ok(clean)
}

/// Returns `stem`, or `stem_2`, `stem_3`, ... when it is taken in the library or by a file in `dir`.
///
/// # Errors
/// Returns an error when `stem` is not a valid asset name or the library cannot be read.
pub async fn first_free_asset_name(stem: &str, dir: &Path, ext: &str) -> laravel::Result<String> {
    first_free_asset_name_excluding(stem, dir, ext, &HashSet::new()).await
}

/// [`first_free_asset_name`] that also passes over `reserved`: the names, in lower case, of files
/// still being written by the caller.
///
/// # Errors
/// Returns an error when `stem` is not a valid asset name or the library cannot be read.
pub async fn first_free_asset_name_excluding(
    stem: &str,
    dir: &Path,
    ext: &str,
    reserved: &HashSet<String>,
) -> laravel::Result<String> {
    let stem = validate_asset_name(stem).map_err(laravel::Error::msg)?;
    let rows = db::query!("SELECT title, file_name FROM assets")
        .select()
        .await?;
    let mut taken = HashSet::with_capacity(rows.len());
    for row in rows {
        let title: String = row.try_get("title")?;
        let file_name: String = row.try_get("file_name")?;
        taken.insert(title.to_ascii_lowercase());
        if let Some(file_stem) = Path::new(&file_name).file_stem() {
            taken.insert(file_stem.to_string_lossy().to_ascii_lowercase());
        }
    }
    let is_free = |name: &str| {
        let lower = name.to_ascii_lowercase();
        !taken.contains(&lower)
            && !reserved.contains(&lower)
            && !dir.join(format!("{name}.{ext}")).exists()
    };

    let mut candidate = stem.clone();
    let mut n = 2u32;
    while !is_free(&candidate) {
        let suffix = format!("_{n}");
        let keep = crate::domain::MAX_ASSET_NAME_LEN - suffix.len();
        candidate = stem.chars().take(keep).chain(suffix.chars()).collect();
        n += 1;
    }
    Ok(candidate)
}

/// Checks every name with [`assert_unique_asset_name`], for operations that create several assets.
///
/// # Errors
/// Returns an error on the first name that is invalid or already used in the library.
pub async fn assert_unique_asset_names(names: &[String]) -> laravel::Result<()> {
    for name in names {
        assert_unique_asset_name(name, None).await?;
    }
    Ok(())
}

/// Blocks extracting `.mp3` audio twice from the same video asset and returns its unique audio stem.
pub async fn assert_audio_not_extracted_yet(source_asset: &MediaAsset) -> laravel::Result<String> {
    let base_stem = Path::new(&source_asset.file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&source_asset.title);

    // Check if an audio track was already extracted from this exact video asset ID
    let marker = format!("extracted:{}", source_asset.id);
    let already_by_marker =
        db::query!("SELECT id FROM assets WHERE format = 'mp3' AND source_url = {marker} LIMIT 1")
            .select()
            .await?;
    if !already_by_marker.is_empty() {
        return Err(laravel::Error::msg(format!(
            "Audio (.mp3) for '{}' has already been saved.",
            source_asset.title
        )));
    }

    // Build deterministic stem `<base>_audio` capped to MAX_ASSET_NAME_LEN
    let mut candidate = format!("{base_stem}_audio");
    if candidate.chars().count() > crate::domain::MAX_ASSET_NAME_LEN {
        let keep = crate::domain::MAX_ASSET_NAME_LEN.saturating_sub(6);
        let prefix: String = base_stem.chars().take(keep).collect();
        candidate = format!("{prefix}_audio");
    }
    let clean_audio_stem = assert_unique_asset_name(&candidate, None)
        .await
        .map_err(|_| {
            laravel::Error::msg(format!(
                "Audio (.mp3) '{candidate}' already exists. Duplicate audio extraction is blocked."
            ))
        })?;

    Ok(clean_audio_stem)
}

/// Lists all registered user accounts.
pub async fn list_users() -> laravel::Result<Vec<UserAccount>> {
    let rows = db::query!(
        "SELECT id, username, iterations, salt, digest, is_admin, created_at, updated_at
           FROM users
          ORDER BY username ASC, id ASC"
    )
    .select()
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let salt_hex: String = row.try_get("salt")?;
        let digest_hex: String = row.try_get("digest")?;
        let salt = auth::decode_hex(&salt_hex).map_err(laravel::Error::msg)?;
        let digest = auth::decode_hex(&digest_hex).map_err(laravel::Error::msg)?;
        let iterations: i64 = row.try_get("iterations")?;
        let is_admin: i64 = row.try_get("is_admin")?;
        out.push(UserAccount {
            id: row.try_get("id")?,
            username: row.try_get("username")?,
            iterations: u32::try_from(iterations).unwrap_or(0),
            salt,
            digest,
            is_admin: is_admin != 0,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        });
    }
    Ok(out)
}

/// Lists all categories sorted by `sort_order`.
pub async fn list_categories() -> laravel::Result<Vec<Category>> {
    let rows = db::query!(
        "SELECT id, name, slug, color, sort_order
           FROM categories
          ORDER BY sort_order ASC, name ASC"
    )
    .select()
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(Category {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            slug: row.try_get("slug")?,
            color: row.try_get("color")?,
            sort_order: row.try_get("sort_order")?,
        });
    }
    Ok(out)
}

/// Size of the file on disk now, or the size saved in SQLite when it cannot be read.
fn live_file_size(file_path: &str, saved_size: i64) -> u64 {
    std::fs::metadata(file_path)
        .map(|m| m.len())
        .unwrap_or_else(|_| u64::try_from(saved_size).unwrap_or(0))
}

/// Maps an `assets` row joined with its `vault_name`, `category_name` and `category_color`.
fn asset_from_row(row: &db::Row) -> laravel::Result<MediaAsset> {
    let file_path: String = row.try_get("file_path")?;
    let vault_name: Option<String> = row.try_get("vault_name")?;
    let category_name: Option<String> = row.try_get("category_name")?;
    let category_color: Option<String> = row.try_get("category_color")?;
    let width: i64 = row.try_get("width")?;
    let height: i64 = row.try_get("height")?;
    let compressed: i64 = row.try_get("compressed").unwrap_or(0);

    Ok(MediaAsset {
        id: row.try_get("id")?,
        vault_id: row.try_get("vault_id")?,
        vault_name: vault_name.unwrap_or_else(|| "Vault".into()),
        category_id: row.try_get("category_id")?,
        category_name: category_name.unwrap_or_else(|| "Sem categoria".into()),
        category_color: category_color.unwrap_or_else(|| "#64748b".into()),
        title: row.try_get("title")?,
        file_name: row.try_get("file_name")?,
        size_bytes: live_file_size(&file_path, row.try_get("size_bytes")?),
        file_path,
        format: row.try_get("format")?,
        platform: row.try_get("platform")?,
        source_url: row.try_get("source_url")?,
        duration_secs: row.try_get("duration_secs")?,
        width: u32::try_from(width).unwrap_or(0),
        height: u32::try_from(height).unwrap_or(0),
        thumbnail_path: row.try_get("thumbnail_path")?,
        compressed: compressed != 0,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

/// Maps a `vaults` row. `asset_sizes` holds the live size of each asset registered in that vault.
fn vault_from_row(row: &db::Row, asset_sizes: &[u64]) -> laravel::Result<VaultFolder> {
    let folder_path: String = row.try_get("folder_path")?;
    let disk_size = compute_directory_size(Path::new(&folder_path));

    Ok(VaultFolder {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
        cover_image_path: row.try_get("cover_image_path").unwrap_or_default(),
        asset_count: asset_sizes.len(),
        size_bytes: disk_size.max(asset_sizes.iter().sum()),
        folder_path,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

/// Loads all vaults, assets, categories, and live disk usage totals.
pub async fn load_snapshot() -> laravel::Result<VaultSnapshot> {
    let categories = list_categories().await?;

    let asset_rows = db::query!(
        "SELECT a.id, a.vault_id, a.category_id, a.title, a.file_name, a.file_path, a.format,
                a.platform, a.source_url, a.duration_secs, a.width, a.height, a.size_bytes,
                a.thumbnail_path, a.compressed, a.created_at, a.updated_at,
                v.name AS vault_name, c.name AS category_name, c.color AS category_color
           FROM assets a
           LEFT JOIN vaults v ON v.id = a.vault_id
           LEFT JOIN categories c ON c.id = a.category_id
          ORDER BY a.id DESC"
    )
    .select()
    .await?;
    let assets = asset_rows
        .iter()
        .map(asset_from_row)
        .collect::<laravel::Result<Vec<_>>>()?;
    let mut sizes_by_vault: HashMap<i64, Vec<u64>> = HashMap::new();
    for asset in &assets {
        sizes_by_vault
            .entry(asset.vault_id)
            .or_default()
            .push(asset.size_bytes);
    }

    let vault_rows = db::query!(
        "SELECT id, name, folder_path, description, cover_image_path, created_at, updated_at
           FROM vaults
          ORDER BY name COLLATE NOCASE ASC, id ASC"
    )
    .select()
    .await?;
    let mut vaults = Vec::with_capacity(vault_rows.len());
    for row in &vault_rows {
        let vault_id: i64 = row.try_get("id")?;
        let sizes = sizes_by_vault.remove(&vault_id).unwrap_or_default();
        vaults.push(vault_from_row(row, &sizes)?);
    }

    // A subfolder's files are already in the size of the folder that contains it.
    let total_size_bytes = vaults
        .iter()
        .filter(|vault| vault_depth(&vault.name) == 1)
        .map(|vault| vault.size_bytes)
        .sum();

    Ok(VaultSnapshot {
        categories,
        vaults,
        assets,
        total_size_bytes,
    })
}

fn is_http_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed.starts_with("http://") || trimmed.starts_with("https://")
}

fn extract_details_path(details: &str) -> Option<&str> {
    if let Some((_, rest)) = details.split_once("path=") {
        let p = rest.trim();
        if !p.is_empty() {
            return Some(p);
        }
    }
    if let Some(rest) = details.strip_prefix("moved to ") {
        let p = rest.trim();
        if !p.is_empty() {
            return Some(p);
        }
    }
    None
}

/// Records an entry in `activity_history` (best-effort audit log).
pub async fn record_history(
    action: &str,
    entity_type: &str,
    title: &str,
    details: &str,
) -> laravel::Result<()> {
    record_history_with_meta(action, entity_type, title, details, "", None, "").await
}

/// Records an entry in `activity_history` with optional download `source_url`, `asset_id`, and `file_path`.
pub async fn record_history_with_meta(
    action: &str,
    entity_type: &str,
    title: &str,
    details: &str,
    source_url: &str,
    asset_id: Option<i64>,
    file_path: &str,
) -> laravel::Result<()> {
    let now = now_timestamp();
    let _ = db::query!(
        "INSERT INTO activity_history (action, entity_type, title, details, source_url, asset_id, file_path, created_at)
         VALUES ({action}, {entity_type}, {title}, {details}, {source_url}, {asset_id}, {file_path}, {now})"
    )
    .insert()
    .await;
    Ok(())
}

struct LiveAssetMeta {
    id: i64,
    vault_id: i64,
    file_path: String,
    source_url: String,
}

/// Lists recent activity history entries, optionally filtered by `action`, enriched with live asset existence.
pub async fn list_history(
    limit: usize,
    action_filter: Option<&str>,
) -> laravel::Result<Vec<HistoryEntry>> {
    let lim = i64::try_from(limit.clamp(1, 500)).unwrap_or(200);
    let rows = if let Some(act) = action_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
    {
        db::query!(
            "SELECT id, action, entity_type, title, details, source_url, asset_id, file_path, created_at
               FROM activity_history
              WHERE action = {act}
              ORDER BY id DESC
              LIMIT {lim}"
        )
        .select()
        .await?
    } else {
        db::query!(
            "SELECT id, action, entity_type, title, details, source_url, asset_id, file_path, created_at
               FROM activity_history
              ORDER BY id DESC
              LIMIT {lim}"
        )
        .select()
        .await?
    };

    let live_rows = db::query!(
        "SELECT id, vault_id, file_name, file_path, source_url
           FROM assets"
    )
    .select()
    .await?;

    let mut by_id: HashMap<i64, LiveAssetMeta> = HashMap::with_capacity(live_rows.len());
    let mut by_name: HashMap<String, i64> = HashMap::with_capacity(live_rows.len());
    let mut by_path: HashMap<String, i64> = HashMap::with_capacity(live_rows.len());

    for arow in live_rows {
        let aid: i64 = arow.try_get("id")?;
        let vid: i64 = arow.try_get("vault_id")?;
        let fname: String = arow.try_get("file_name")?;
        let fpath: String = arow.try_get("file_path")?;
        let surl: String = arow.try_get("source_url")?;
        by_name.insert(fname.to_ascii_lowercase(), aid);
        by_path.insert(fpath.to_ascii_lowercase(), aid);
        by_id.insert(
            aid,
            LiveAssetMeta {
                id: aid,
                vault_id: vid,
                file_path: fpath,
                source_url: surl,
            },
        );
    }

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let action: String = row.try_get("action")?;
        let entity_type: String = row.try_get("entity_type")?;
        let title: String = row.try_get("title")?;
        let details: String = row.try_get("details")?;
        let mut source_url: String = row.try_get("source_url").unwrap_or_default();
        let stored_asset_id: Option<i64> = row.try_get("asset_id").unwrap_or(None);
        let stored_file_path: String = row.try_get("file_path").unwrap_or_default();

        let live_meta = if entity_type == "asset" && action != "asset_deleted" {
            stored_asset_id
                .and_then(|aid| by_id.get(&aid))
                .or_else(|| {
                    if !stored_file_path.is_empty() {
                        by_path
                            .get(&stored_file_path.to_ascii_lowercase())
                            .and_then(|aid| by_id.get(aid))
                    } else {
                        None
                    }
                })
                .or_else(|| {
                    extract_details_path(&details)
                        .and_then(|p| by_path.get(&p.to_ascii_lowercase()))
                        .and_then(|aid| by_id.get(aid))
                })
                .or_else(|| {
                    by_name
                        .get(&title.to_ascii_lowercase())
                        .and_then(|aid| by_id.get(aid))
                })
        } else {
            None
        };

        let (asset_id, vault_id, file_path, asset_exists) = if let Some(live) = live_meta {
            if source_url.is_empty()
                && action == "download_completed"
                && is_http_url(&live.source_url)
            {
                source_url = live.source_url.clone();
            }
            let exists_on_disk = !live.file_path.is_empty() && Path::new(&live.file_path).is_file();
            (
                Some(live.id),
                Some(live.vault_id),
                live.file_path.clone(),
                exists_on_disk,
            )
        } else {
            (stored_asset_id, None, stored_file_path, false)
        };

        out.push(HistoryEntry {
            id: row.try_get("id")?,
            action,
            entity_type,
            title,
            details,
            source_url,
            asset_id,
            vault_id,
            file_path,
            asset_exists,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

/// Creates a new snake_case lowercase Vault folder at root (`exports/<name>`) with `video/` and `audio/`.
pub async fn create_vault(
    name: &str,
    _folder_path: Option<&str>,
    description: &str,
    default_root: &Path,
) -> laravel::Result<VaultFolder> {
    create_vault_in_parent(name, None, description, default_root).await
}

/// Creates a new snake_case Vault folder either at Level 1 (`exports/<name>`) or Level 2
/// (`exports/<parent>/<name>`), strictly enforcing `MAX_VAULT_DEPTH = 2`.
pub async fn create_vault_in_parent(
    name: &str,
    parent_vault_id: Option<i64>,
    description: &str,
    default_root: &Path,
) -> laravel::Result<VaultFolder> {
    let vault =
        create_vault_without_category(name, parent_vault_id, description, default_root).await?;
    // Automatically link/create matching UPPERCASE category for the new Vault folder
    let _ = ensure_category_for_vault(&vault.name).await;
    Ok(vault)
}

/// [`create_vault_in_parent`] for a batch of folders, which would fill the few categories of the
/// library.
///
/// # Errors
/// Returns an error in the same cases.
pub async fn create_vault_without_category(
    name: &str,
    parent_vault_id: Option<i64>,
    description: &str,
    default_root: &Path,
) -> laravel::Result<VaultFolder> {
    let clean_segment = sanitize_vault_folder_name(name).map_err(laravel::Error::msg)?;
    let (clean_name, target_path) = if let Some(pid) = parent_vault_id {
        let parent_rows = db::query!("SELECT name, folder_path FROM vaults WHERE id = {pid}")
            .select()
            .await?;
        let Some(prow) = parent_rows.into_iter().next() else {
            return Err(laravel::Error::msg("Parent folder not found."));
        };
        let parent_name: String = prow.try_get("name")?;
        let parent_path: String = prow.try_get("folder_path")?;
        if vault_depth(&parent_name) >= MAX_VAULT_DEPTH {
            return Err(laravel::Error::msg(
                "Maximum folder hierarchy is 2 levels: exports/<folder>/<subfolder>/.",
            ));
        }
        ensure_subfolder_name_is_free_to_use(&clean_segment)?;
        let full_name = format!("{parent_name}/{clean_segment}");
        let full_path = Path::new(&parent_path).join(&clean_segment);
        (full_name, full_path)
    } else {
        (clean_segment.clone(), default_root.join(&clean_segment))
    };

    ensure_vault_subfolders(&target_path)
        .map_err(|err| laravel::Error::msg(format!("Erro ao criar pasta no disco: {err}")))?;

    let folder_str = target_path.to_string_lossy().to_string();
    let desc = description.trim().to_string();
    let now = now_timestamp();

    let id = db::query!(
        "INSERT INTO vaults (name, folder_path, description, created_at, updated_at)
         VALUES ({clean_name}, {folder_str}, {desc}, {now}, {now})
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("Falha ao criar pasta no banco SQLite."))?;

    let size_bytes = compute_directory_size(&target_path);

    let _ = record_history("vault_created", "vault", &clean_name, &folder_str).await;

    Ok(VaultFolder {
        id,
        name: clean_name,
        folder_path: folder_str,
        description: desc,
        cover_image_path: String::new(),
        asset_count: 0,
        size_bytes,
        created_at: now.clone(),
        updated_at: now,
    })
}

/// A Vault row and what a rename of it, or of its parent, has to rewrite.
struct VaultLocation {
    id: i64,
    name: String,
    folder_path: String,
    cover_image_path: String,
}

/// Loads the vaults nested inside the folder called `parent_name`.
///
/// The prefix is compared here and not with `LIKE`, where the `_` of a `snake_case` name would
/// match any character.
async fn load_subfolders(parent_name: &str) -> laravel::Result<Vec<VaultLocation>> {
    let prefix = format!("{parent_name}/");
    let rows = db::query!("SELECT id, name, folder_path, cover_image_path FROM vaults ORDER BY id")
        .select()
        .await?;
    let mut subfolders = Vec::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        if name.starts_with(&prefix) {
            subfolders.push(VaultLocation {
                id: row.try_get("id")?,
                name,
                folder_path: row.try_get("folder_path")?,
                cover_image_path: row.try_get("cover_image_path").unwrap_or_default(),
            });
        }
    }
    Ok(subfolders)
}

/// Whether `path` is `dir` or inside it, ignoring case as Windows does.
fn is_inside(path: &str, dir: &Path) -> bool {
    let lower = |path: &str| PathBuf::from(path.to_lowercase());
    lower(path).starts_with(lower(&dir.to_string_lossy()))
}

/// Whether vaults other than `own_vaults` have something registered in `dir`, which then cannot be
/// moved or deleted as a whole. A subfolder called `video` shares its directory with its parent.
async fn holds_files_of_other_vaults(dir: &Path, own_vaults: &[i64]) -> laravel::Result<bool> {
    let rows = db::query!(
        "SELECT vault_id, file_path AS path FROM assets
         UNION ALL SELECT id, folder_path FROM vaults
         UNION ALL SELECT id, cover_image_path FROM vaults"
    )
    .select()
    .await?;
    for row in rows {
        let vault_id: i64 = row.try_get("vault_id")?;
        let path: String = row.try_get("path")?;
        if !own_vaults.contains(&vault_id) && is_inside(&path, dir) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Where `path` is once `old_root` has become `new_root`; `None` when it is not inside `old_root`.
fn rebase_path(path: &str, old_root: &Path, new_root: &Path) -> Option<PathBuf> {
    let relative = Path::new(path).strip_prefix(old_root).ok()?;
    if relative.as_os_str().is_empty() {
        return Some(new_root.to_path_buf());
    }
    Some(new_root.join(relative))
}

/// Renames done on disk ahead of a database write, kept so that they can be undone if it fails.
#[derive(Default)]
struct DiskRenames(Vec<(PathBuf, PathBuf)>);

impl DiskRenames {
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        retry_while_locked(|| std::fs::rename(from, to))?;
        self.0.push((from.to_path_buf(), to.to_path_buf()));
        Ok(())
    }

    /// Moves one file unless `to` is taken, and returns the path the file really has afterwards.
    fn relocate_file(&mut self, from: &str, to: &Path) -> String {
        let source = Path::new(from);
        let moved = if source.is_file() {
            !to.exists() && self.rename(source, to).is_ok()
        } else {
            to.is_file()
        };
        if moved {
            to.to_string_lossy().into_owned()
        } else {
            from.to_string()
        }
    }

    fn undo(self) {
        for (from, to) in self.0.into_iter().rev() {
            let _ = retry_while_locked(|| std::fs::rename(&to, &from));
        }
    }
}

/// Edits a Vault folder name (enforcing strict `snake_case` lowercase under `exports/`) and description.
/// Subfolders follow a renamed parent, on disk and in SQLite.
///
/// # Errors
/// Returns an error, with files and rows as they were, when the name is taken, the directory cannot
/// be renamed (a file in it is open, for example), or the database refuses the change.
pub async fn update_vault(
    vault_id: i64,
    new_name: &str,
    _new_folder_path: Option<&str>,
    new_description: &str,
) -> laravel::Result<()> {
    let raw_leaf = new_name
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(new_name);
    let clean_leaf = sanitize_vault_folder_name(raw_leaf).map_err(laravel::Error::msg)?;

    let existing =
        db::query!("SELECT name, folder_path, cover_image_path FROM vaults WHERE id = {vault_id}")
            .select()
            .await?;
    let Some(row) = existing.into_iter().next() else {
        return Err(laravel::Error::msg("Pasta (Vault) não encontrada."));
    };
    let old_name: String = row.try_get("name")?;
    let old_path: String = row.try_get("folder_path")?;
    let old_cover_path: String = row.try_get("cover_image_path").unwrap_or_default();
    let clean_name = if let Some((prefix, _)) = old_name.rsplit_once('/') {
        format!("{prefix}/{clean_leaf}")
    } else {
        clean_leaf.clone()
    };
    // Libraries created before the name was refused may have one, and its description can change.
    if clean_name != old_name && clean_name.contains('/') {
        ensure_subfolder_name_is_free_to_use(&clean_leaf)?;
    }

    let dup = db::query!(
        "SELECT id FROM vaults WHERE id != {vault_id} AND LOWER(name) = LOWER({clean_name}) LIMIT 1"
    )
    .select()
    .await?;
    if !dup.is_empty() {
        return Err(laravel::Error::msg(format!(
            "Folder '{clean_name}' already exists."
        )));
    }

    let mut family = load_subfolders(&old_name).await?;
    for subfolder in &mut family {
        subfolder.name = format!("{clean_name}{}", &subfolder.name[old_name.len()..]);
        let subfolder_name = &subfolder.name;
        let taken = db::query!(
            "SELECT id FROM vaults
              WHERE id != {subfolder.id} AND LOWER(name) = LOWER({subfolder_name}) LIMIT 1"
        )
        .select()
        .await?;
        if !taken.is_empty() {
            return Err(laravel::Error::msg(format!(
                "Folder '{subfolder_name}' already exists."
            )));
        }
    }
    family.push(VaultLocation {
        id: vault_id,
        name: clean_name.clone(),
        folder_path: old_path.clone(),
        cover_image_path: old_cover_path,
    });

    let parent = Path::new(&old_path)
        .parent()
        .unwrap_or_else(|| Path::new("exports"));
    let final_path = parent.join(&clean_leaf).to_string_lossy().to_string();

    let old_root = Path::new(&old_path);
    let new_root = Path::new(&final_path);
    let path_changed = final_path != old_path;
    let family_ids: Vec<i64> = family.iter().map(|vault| vault.id).collect();
    let whole_dir = path_changed
        && old_root.is_dir()
        && !new_root.exists()
        && !holds_files_of_other_vaults(old_root, &family_ids).await?;
    let mut renames = DiskRenames::default();
    if whole_dir {
        renames.rename(old_root, new_root).map_err(|err| {
            laravel::Error::msg(format!(
                "Could not rename folder '{old_name}': {err}. Close any file open in it and try again."
            ))
        })?;
    }

    let mut asset_paths: Vec<(i64, String)> = Vec::new();
    if path_changed {
        for vault in &mut family {
            let Some(new_folder) = rebase_path(&vault.folder_path, old_root, new_root) else {
                continue;
            };
            let relocated = relocate_vault_files(
                vault,
                &new_folder,
                whole_dir.then_some((old_root, new_root)),
                &mut renames,
            )
            .await;
            match relocated {
                Ok(paths) => asset_paths.extend(paths),
                Err(err) => {
                    renames.undo();
                    return Err(err);
                }
            }
        }
    } else {
        let _ = ensure_vault_subfolders(new_root);
    }

    let now = now_timestamp();
    let desc = new_description.trim().to_string();
    let saved = db::transaction(async |_| {
        for vault in &family {
            db::query!(
                "UPDATE vaults
                    SET name = {vault.name}, folder_path = {vault.folder_path},
                        cover_image_path = {vault.cover_image_path}, updated_at = {now}
                  WHERE id = {vault.id}"
            )
            .update()
            .await?;
        }
        db::query!("UPDATE vaults SET description = {desc} WHERE id = {vault_id}")
            .update()
            .await?;
        for (asset_id, file_path) in &asset_paths {
            db::query!(
                "UPDATE assets SET file_path = {file_path}, updated_at = {now} WHERE id = {asset_id}"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await;
    if let Err(err) = saved {
        renames.undo();
        return Err(err);
    }

    // Ensure linked UPPERCASE category exists for the updated Vault folder name
    let _ = ensure_category_for_vault(&clean_name).await;
    let _ = record_history("vault_updated", "vault", &clean_name, &final_path).await;

    Ok(())
}

/// Points `vault` at `new_folder` and returns the new path of each of its assets that moved.
///
/// `renamed_dir` is the old and new path of the directory when it was renamed in one piece: what was
/// inside is already in place. Anything else is moved file by file, and a file that cannot be moved
/// keeps its old path.
async fn relocate_vault_files(
    vault: &mut VaultLocation,
    new_folder: &Path,
    renamed_dir: Option<(&Path, &Path)>,
    renames: &mut DiskRenames,
) -> laravel::Result<Vec<(i64, String)>> {
    let already_moved = |path: &str| {
        renamed_dir.and_then(|(old_root, new_root)| rebase_path(path, old_root, new_root))
    };

    ensure_vault_subfolders(new_folder)
        .map_err(|err| laravel::Error::msg(format!("Erro ao preparar pasta no disco: {err}")))?;
    vault.folder_path = new_folder.to_string_lossy().into_owned();

    if let Some(moved) = already_moved(&vault.cover_image_path) {
        vault.cover_image_path = moved.to_string_lossy().into_owned();
    } else if let Some(file_name) = Path::new(&vault.cover_image_path).file_name() {
        vault.cover_image_path =
            renames.relocate_file(&vault.cover_image_path, &new_folder.join(file_name));
    }

    let rows = db::query!(
        "SELECT id, file_name, file_path, format FROM assets WHERE vault_id = {vault.id}"
    )
    .select()
    .await?;
    let mut moved_assets = Vec::with_capacity(rows.len());
    for row in rows {
        let id: i64 = row.try_get("id")?;
        let file_name: String = row.try_get("file_name")?;
        let file_path: String = row.try_get("file_path")?;
        let format: String = row.try_get("format")?;
        let new_path = if let Some(moved) = already_moved(&file_path) {
            moved.to_string_lossy().into_owned()
        } else {
            let target = vault_media_subdir(new_folder, &format).join(&file_name);
            renames.relocate_file(&file_path, &target)
        };
        if new_path != file_path {
            moved_assets.push((id, new_path));
        }
    }
    Ok(moved_assets)
}

/// Validates and saves a playlist cover/logo image (PNG/JPEG/WebP, 256..=4096 px, <= 5 MB, ratio <= 1.5:1)
/// inside the playlist folder as `cover.<ext>` and persists its path in SQLite.
pub async fn set_vault_cover_from_bytes(
    vault_id: i64,
    bytes: &[u8],
) -> laravel::Result<(VaultFolder, crate::domain::PlaylistCoverInfo)> {
    let info = crate::domain::validate_playlist_cover_bytes(bytes).map_err(laravel::Error::msg)?;

    let rows =
        db::query!("SELECT name, folder_path, cover_image_path FROM vaults WHERE id = {vault_id}")
            .select()
            .await?;
    let Some(row) = rows.into_iter().next() else {
        return Err(laravel::Error::msg("Playlist (Vault) not found."));
    };
    let vname: String = row.try_get("name")?;
    let folder_path: String = row.try_get("folder_path")?;
    let old_cover: String = row.try_get("cover_image_path").unwrap_or_default();

    let dir = Path::new(&folder_path);
    ensure_vault_subfolders(dir)
        .map_err(|err| laravel::Error::msg(format!("Failed to prepare playlist folder: {err}")))?;

    // Remove previous cover files to avoid orphan artwork inside the folder
    for ext in ["png", "jpg", "jpeg", "webp"] {
        let candidate = dir.join(format!("cover.{ext}"));
        if candidate.is_file() {
            let _ = std::fs::remove_file(&candidate);
        }
    }
    if !old_cover.is_empty() && Path::new(&old_cover).is_file() {
        let _ = std::fs::remove_file(&old_cover);
    }

    let dest = dir.join(format!("cover.{}", info.format.extension()));
    std::fs::write(&dest, bytes)
        .map_err(|err| laravel::Error::msg(format!("Failed to save cover image: {err}")))?;

    let dest_str = dest.to_string_lossy().to_string();
    let now = now_timestamp();
    db::query!(
        "UPDATE vaults SET cover_image_path = {dest_str}, updated_at = {now} WHERE id = {vault_id}"
    )
    .update()
    .await?;

    let _ = record_history(
        "vault_cover_updated",
        "vault",
        &vname,
        &format!(
            "{}×{} .{} ({})",
            info.width,
            info.height,
            info.format.extension(),
            crate::domain::format_bytes(info.size_bytes as u64)
        ),
    )
    .await;

    let updated = find_vault(vault_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Playlist not found after updating cover."))?;
    Ok((updated, info))
}

/// Reads an image file from disk (rejecting files larger than 5 MB upfront) and sets it as the playlist cover.
pub async fn set_vault_cover_from_file(
    vault_id: i64,
    source_path: &Path,
) -> laravel::Result<(VaultFolder, crate::domain::PlaylistCoverInfo)> {
    let meta = std::fs::metadata(source_path)
        .map_err(|err| laravel::Error::msg(format!("Unable to read selected image: {err}")))?;
    if meta.len() > crate::domain::PLAYLIST_COVER_MAX_BYTES as u64 {
        return Err(laravel::Error::msg(format!(
            "Cover image is too large ({}). Maximum allowed size is 5 MB.",
            crate::domain::format_bytes(meta.len())
        )));
    }
    let bytes = std::fs::read(source_path)
        .map_err(|err| laravel::Error::msg(format!("Unable to read selected image: {err}")))?;
    set_vault_cover_from_bytes(vault_id, &bytes).await
}

/// Removes any custom cover image from a playlist and reverts to the default monogram tile.
pub async fn clear_vault_cover(vault_id: i64) -> laravel::Result<()> {
    let rows =
        db::query!("SELECT name, folder_path, cover_image_path FROM vaults WHERE id = {vault_id}")
            .select()
            .await?;
    let Some(row) = rows.into_iter().next() else {
        return Err(laravel::Error::msg("Playlist (Vault) not found."));
    };
    let vname: String = row.try_get("name")?;
    let folder_path: String = row.try_get("folder_path")?;
    let old_cover: String = row.try_get("cover_image_path").unwrap_or_default();

    let dir = Path::new(&folder_path);
    for ext in ["png", "jpg", "jpeg", "webp"] {
        let candidate = dir.join(format!("cover.{ext}"));
        if candidate.is_file() {
            let _ = std::fs::remove_file(&candidate);
        }
    }
    if !old_cover.is_empty() && Path::new(&old_cover).is_file() {
        let _ = std::fs::remove_file(&old_cover);
    }

    let now = now_timestamp();
    db::query!("UPDATE vaults SET cover_image_path = '', updated_at = {now} WHERE id = {vault_id}")
        .update()
        .await?;
    let _ = record_history(
        "vault_cover_removed",
        "vault",
        &vname,
        "reverted to default",
    )
    .await;
    Ok(())
}

/// Refuses to go on while other vaults live inside this one: their files are in its directory.
async fn ensure_no_subfolders(vault_name: &str) -> laravel::Result<()> {
    let count = load_subfolders(vault_name).await?.len();
    if count > 0 {
        return Err(laravel::Error::msg(format!(
            "Folder '{vault_name}' still has {count} subfolder(s). Delete them first."
        )));
    }
    Ok(())
}

/// Removes a media file; one that is already gone is not an error.
fn remove_media_file(file_path: &str) -> laravel::Result<()> {
    let path = Path::new(file_path);
    if !file_path.is_empty()
        && let Err(err) = retry_while_locked(|| std::fs::remove_file(path))
        && path.exists()
    {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        return Err(laravel::Error::msg(format!(
            "Could not delete '{name}': {err}. Close any program using it and try again."
        )));
    }
    if !file_path.is_empty() {
        crate::media::remove_clip_subtitles(path);
    }
    Ok(())
}

/// Removes the poster of a deleted asset. Clips saved by older versions may share one, and then it
/// stays until the last of them is deleted.
async fn remove_unused_poster(poster: &str) {
    if poster.is_empty() {
        return;
    }
    let users = db::query!("SELECT id FROM assets WHERE thumbnail_path = {poster} LIMIT 1")
        .select()
        .await;
    if users.is_ok_and(|rows| rows.is_empty()) {
        let _ = std::fs::remove_file(poster);
    }
}

/// Deletes a Vault folder from SQLite (and optionally removes its directory from disk).
/// Files registered to another folder are never removed.
///
/// # Errors
/// Returns an error, keeping the folder and its files, when it does not exist, still has subfolders,
/// or a file in it is open.
pub async fn delete_vault(vault_id: i64, mode: VaultDeleteMode) -> laravel::Result<()> {
    let rows =
        db::query!("SELECT name, folder_path, cover_image_path FROM vaults WHERE id = {vault_id}")
            .select()
            .await?;
    let Some(row) = rows.into_iter().next() else {
        return Err(laravel::Error::msg("Pasta (Vault) não encontrada."));
    };
    let vname: String = row.try_get("name")?;
    let folder_path: String = row.try_get("folder_path")?;
    let cover_path: String = row.try_get("cover_image_path").unwrap_or_default();
    ensure_no_subfolders(&vname).await?;

    let mut files = vec![cover_path];
    let mut posters = Vec::new();
    for asset in
        db::query!("SELECT file_path, thumbnail_path FROM assets WHERE vault_id = {vault_id}")
            .select()
            .await?
    {
        files.push(asset.try_get("file_path")?);
        posters.push(asset.try_get::<String>("thumbnail_path")?);
    }

    let dir = Path::new(&folder_path);
    let remove_dir = mode == VaultDeleteMode::AlsoRemoveDiskFiles && dir.is_dir();
    let shared_dir = remove_dir && holds_files_of_other_vaults(dir, &[vault_id]).await?;
    if shared_dir {
        for file in files.iter().filter(|file| is_inside(file, dir)) {
            remove_media_file(file)?;
        }
    }
    // Moved aside first because that is all or nothing: deleting could stop half way at an open file.
    let set_aside = if remove_dir && !shared_dir {
        let aside = dir.with_file_name(format!(
            ".doclip_deleted_{}",
            Local::now().timestamp_micros()
        ));
        retry_while_locked(|| std::fs::rename(dir, &aside)).map_err(|err| {
            laravel::Error::msg(format!(
                "Could not delete folder '{vname}': {err}. Close any file open in it and try again."
            ))
        })?;
        Some(aside)
    } else {
        None
    };

    let deleted = db::query!("DELETE FROM vaults WHERE id = {vault_id}")
        .delete()
        .await;
    if let Err(err) = deleted {
        if let Some(aside) = &set_aside {
            let _ = retry_while_locked(|| std::fs::rename(aside, dir));
        }
        return Err(err);
    }

    for poster in &posters {
        remove_unused_poster(poster).await;
    }

    let _ = record_history("vault_deleted", "vault", &vname, &folder_path).await;
    if let Some(aside) = set_aside
        && let Err(err) = retry_while_locked(|| std::fs::remove_dir_all(&aside))
    {
        return Err(laravel::Error::msg(format!(
            "Folder '{vname}' left the library, but some files could not be deleted ({err}). They are in {}.",
            aside.display()
        )));
    }
    Ok(())
}

/// Moves every media asset from `source_vault_id` into `target_vault_id` (both on disk and in SQLite).
pub async fn move_all_assets_between_vaults(
    source_vault_id: i64,
    target_vault_id: i64,
) -> laravel::Result<usize> {
    if source_vault_id == target_vault_id {
        return Err(laravel::Error::msg(
            "Source and destination folders must be different.",
        ));
    }

    let src_rows = db::query!("SELECT name FROM vaults WHERE id = {source_vault_id}")
        .select()
        .await?;
    let Some(src_row) = src_rows.into_iter().next() else {
        return Err(laravel::Error::msg("Source folder not found."));
    };
    let src_name: String = src_row.try_get("name")?;

    let dst_rows = db::query!("SELECT name FROM vaults WHERE id = {target_vault_id}")
        .select()
        .await?;
    let Some(dst_row) = dst_rows.into_iter().next() else {
        return Err(laravel::Error::msg("Destination folder not found."));
    };
    let dst_name: String = dst_row.try_get("name")?;

    let asset_rows =
        db::query!("SELECT id FROM assets WHERE vault_id = {source_vault_id} ORDER BY id ASC")
            .select()
            .await?;

    let mut moved = 0usize;
    for row in asset_rows {
        let aid: i64 = row.try_get("id")?;
        move_asset(aid, target_vault_id).await?;
        moved += 1;
    }

    if moved > 0 {
        let _ = record_history(
            "vault_assets_moved",
            "vault",
            &src_name,
            &format!("moved {moved} item(s) to exports/{dst_name}/"),
        )
        .await;
    }

    Ok(moved)
}

/// Deletes a Vault folder, optionally moving all of its assets to `target_vault_id` beforehand.
pub async fn delete_vault_with_transfer(
    vault_id: i64,
    target_vault_id: Option<i64>,
    mode: VaultDeleteMode,
) -> laravel::Result<usize> {
    if target_vault_id == Some(vault_id) {
        return Err(laravel::Error::msg(
            "Destination folder cannot be the same as the folder being deleted.",
        ));
    }
    let moved = if let Some(dest_id) = target_vault_id {
        // Checked before the transfer too, or a refused deletion would still empty the folder.
        let rows = db::query!("SELECT name FROM vaults WHERE id = {vault_id}")
            .select()
            .await?;
        if let Some(row) = rows.into_iter().next() {
            let name: String = row.try_get("name")?;
            ensure_no_subfolders(&name).await?;
        }
        move_all_assets_between_vaults(vault_id, dest_id).await?
    } else {
        0
    };
    delete_vault(vault_id, mode).await?;
    Ok(moved)
}

/// Inserts a new media asset record into SQLite (`compressed = false`), enforcing unified
/// title == disk stem, 4..=128 char name length, and global uniqueness across all vaults and categories.
pub async fn create_asset(rec: &NewAssetRecord) -> laravel::Result<i64> {
    create_asset_with_compressed(rec, false).await
}

/// Inserts a new media asset record into SQLite with explicit `compressed` status.
pub async fn create_asset_with_compressed(
    rec: &NewAssetRecord,
    compressed: bool,
) -> laravel::Result<i64> {
    let stem_source = Path::new(&rec.file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&rec.title);
    let clean_stem = assert_unique_asset_name(stem_source, None).await?;
    let ext = Path::new(&rec.file_name)
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&rec.format);
    let unified_file_name = format!("{clean_stem}.{ext}");

    let now = now_timestamp();
    let width_i = i64::from(rec.width);
    let height_i = i64::from(rec.height);
    let size_i = i64::try_from(rec.size_bytes).unwrap_or(0);
    let compressed_i: i64 = i64::from(compressed);

    let id = db::query!(
        "INSERT INTO assets (
            vault_id, category_id, title, file_name, file_path, format, platform,
            source_url, duration_secs, width, height, size_bytes, thumbnail_path,
            compressed, created_at, updated_at
         )
         VALUES (
            {rec.vault_id}, {rec.category_id}, {clean_stem}, {unified_file_name}, {rec.file_path},
            {rec.format}, {rec.platform}, {rec.source_url}, {rec.duration_secs},
            {width_i}, {height_i}, {size_i}, {rec.thumbnail_path}, {compressed_i}, {now}, {now}
         )
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("Falha ao salvar asset no SQLite."))?;

    let action = if rec.source_url.starts_with("extracted:") {
        "audio_extracted_mp3"
    } else if rec.platform == "edited" {
        "video_edited"
    } else if rec.platform == "split60" {
        "video_split_60s"
    } else if rec.platform == "local" {
        "upload_imported"
    } else {
        "download_completed"
    };
    let saved_url = if action == "download_completed" && is_http_url(&rec.source_url) {
        rec.source_url.trim()
    } else {
        ""
    };
    let _ = record_history_with_meta(
        action,
        "asset",
        &unified_file_name,
        &format!("platform={} · path={}", rec.platform, rec.file_path),
        saved_url,
        Some(id),
        &rec.file_path,
    )
    .await;

    Ok(id)
}

/// Moves an asset from its current Vault folder into another Vault folder's `video/` or `audio/` dir.
pub async fn move_asset(asset_id: i64, target_vault_id: i64) -> laravel::Result<()> {
    let asset_rows = db::query!(
        "SELECT vault_id, file_name, file_path, format FROM assets WHERE id = {asset_id}"
    )
    .select()
    .await?;
    let Some(arow) = asset_rows.into_iter().next() else {
        return Err(laravel::Error::msg("Asset não encontrado."));
    };
    let current_vault_id: i64 = arow.try_get("vault_id")?;
    if current_vault_id == target_vault_id {
        return Ok(());
    }
    let file_name: String = arow.try_get("file_name")?;
    let src_path: String = arow.try_get("file_path")?;
    let fmt: String = arow.try_get("format")?;

    let vault_rows = db::query!("SELECT folder_path FROM vaults WHERE id = {target_vault_id}")
        .select()
        .await?;
    let Some(vrow) = vault_rows.into_iter().next() else {
        return Err(laravel::Error::msg("Pasta de destino não encontrada."));
    };
    let dest_root: String = vrow.try_get("folder_path")?;
    let dest_dir = vault_media_subdir(Path::new(&dest_root), &fmt);

    let dest_path = move_file_between_dirs(Path::new(&src_path), &dest_dir, &file_name)
        .map_err(laravel::Error::msg)?;
    let new_file_name = dest_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&file_name)
        .to_string();
    let new_file_path = dest_path.to_string_lossy().to_string();
    let new_size = std::fs::metadata(&dest_path)
        .map(|m| i64::try_from(m.len()).unwrap_or(0))
        .unwrap_or(0);
    let now = now_timestamp();

    db::query!(
        "UPDATE assets
            SET vault_id = {target_vault_id}, file_name = {new_file_name}, file_path = {new_file_path},
                size_bytes = CASE WHEN {new_size} > 0 THEN {new_size} ELSE size_bytes END,
                updated_at = {now}
          WHERE id = {asset_id}"
    )
    .update()
    .await?;

    let _ = record_history_with_meta(
        "asset_moved",
        "asset",
        &new_file_name,
        &format!("moved to {new_file_path}"),
        "",
        Some(asset_id),
        &new_file_path,
    )
    .await;

    Ok(())
}

/// Repeats a file operation refused because the file is open. A player that was just stopped needs
/// a moment to close the media, and Windows blocks deleting or renaming it until then.
pub(crate) fn retry_while_locked(
    mut operation: impl FnMut() -> std::io::Result<()>,
) -> std::io::Result<()> {
    const MAX_RETRIES: u32 = 20;
    // Access denied, sharing violation and lock violation.
    let locked =
        |err: &std::io::Error| cfg!(windows) && matches!(err.raw_os_error(), Some(5 | 32 | 33));
    for _ in 0..MAX_RETRIES {
        match operation() {
            Err(err) if locked(&err) => std::thread::sleep(std::time::Duration::from_millis(50)),
            finished => return finished,
        }
    }
    operation()
}

fn move_file_between_dirs(src: &Path, dest_dir: &Path, file_name: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dest_dir)
        .map_err(|err| format!("Erro ao criar pasta destino: {err}"))?;
    let mut candidate = dest_dir.join(file_name);
    if candidate.exists() && candidate != src {
        let stem = Path::new(file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("meme");
        let ext = Path::new(file_name)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("mp4");
        for n in 2..=9999 {
            let alt = dest_dir.join(format!("{stem}_{n}.{ext}"));
            if !alt.exists() {
                candidate = alt;
                break;
            }
        }
    }
    if src.is_file()
        && src != candidate
        && retry_while_locked(|| std::fs::rename(src, &candidate)).is_err()
    {
        std::fs::copy(src, &candidate).map_err(|err| format!("Erro ao copiar arquivo: {err}"))?;
        let _ = retry_while_locked(|| std::fs::remove_file(src));
    }
    if src != candidate {
        crate::media::move_clip_subtitles(src, &candidate);
    }
    Ok(candidate)
}

/// Updates an asset's unified name (`title == file_stem`), optional category, and renames disk file if changed.
pub async fn update_asset(
    asset_id: i64,
    title: &str,
    category_id: Option<i64>,
) -> laravel::Result<()> {
    edit_asset_full(asset_id, title, Some(title), category_id, None).await
}

/// Renames an asset's unified name (`title == physical filename stem` on disk, 4..=128 chars, globally unique),
/// optionally updating its category and moving it to another Vault folder.
pub async fn edit_asset_full(
    asset_id: i64,
    new_title: &str,
    new_file_stem: Option<&str>,
    category_id: Option<i64>,
    target_vault_id: Option<i64>,
) -> laravel::Result<()> {
    let chosen_raw = new_file_stem
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| new_title.trim());
    let clean_stem = assert_unique_asset_name(chosen_raw, Some(asset_id)).await?;

    if let Some(dest_vid) = target_vault_id {
        move_asset(asset_id, dest_vid).await?;
    }

    let rows = db::query!("SELECT file_name, file_path, format FROM assets WHERE id = {asset_id}")
        .select()
        .await?;
    let Some(row) = rows.into_iter().next() else {
        return Err(laravel::Error::msg("Asset não encontrado."));
    };
    let mut file_name: String = row.try_get("file_name")?;
    let mut file_path: String = row.try_get("file_path")?;
    let format: String = row.try_get("format")?;

    let ext = Path::new(&file_name)
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&format);
    let desired_name = format!("{clean_stem}.{ext}");

    if desired_name != file_name {
        let src = Path::new(&file_path);
        if let Some(parent) = src.parent() {
            let dst = parent.join(&desired_name);
            if dst.exists() && dst != src {
                return Err(laravel::Error::msg(format!(
                    "File '{desired_name}' already exists on disk."
                )));
            }
            if src.is_file() && src != dst {
                retry_while_locked(|| std::fs::rename(src, &dst)).map_err(|err| {
                    laravel::Error::msg(format!("Erro ao renomear arquivo no disco: {err}"))
                })?;
                crate::media::move_clip_subtitles(src, &dst);
            }
            file_name = desired_name;
            file_path = dst.to_string_lossy().to_string();
        }
    }

    let now = now_timestamp();
    db::query!(
        "UPDATE assets
            SET title = {clean_stem}, file_name = {file_name}, file_path = {file_path},
                category_id = {category_id}, updated_at = {now}
          WHERE id = {asset_id}"
    )
    .update()
    .await?;

    let _ = record_history_with_meta(
        "asset_renamed",
        "asset",
        &file_name,
        &format!("path={file_path}"),
        "",
        Some(asset_id),
        &file_path,
    )
    .await;

    Ok(())
}

/// Deletes an asset from SQLite and removes its media + thumbnail files from disk.
///
/// # Errors
/// Returns an error, keeping the row, when the media file exists and cannot be removed.
pub async fn delete_asset(asset_id: i64) -> laravel::Result<()> {
    let rows = db::query!(
        "SELECT title, file_name, file_path, thumbnail_path FROM assets WHERE id = {asset_id}"
    )
    .select()
    .await?;
    let Some(row) = rows.into_iter().next() else {
        return Err(laravel::Error::msg("Asset não encontrado."));
    };
    let title: String = row.try_get("title")?;
    let fname: String = row.try_get("file_name")?;
    let file_path: String = row.try_get("file_path")?;
    let thumb_path: String = row.try_get("thumbnail_path")?;

    // The file goes first: without its row, a file that could not be removed would be lost to the user.
    remove_media_file(&file_path)?;
    db::query!("DELETE FROM assets WHERE id = {asset_id}")
        .delete()
        .await?;
    remove_unused_poster(&thumb_path).await;
    let _ = record_history_with_meta(
        "asset_deleted",
        "asset",
        if fname.is_empty() { &title } else { &fname },
        &file_path,
        "",
        None,
        &file_path,
    )
    .await;
    Ok(())
}

/// Loads a single asset by ID, equal to its entry in [`load_snapshot`].
pub async fn find_asset(asset_id: i64) -> laravel::Result<Option<MediaAsset>> {
    let rows = db::query!(
        "SELECT a.id, a.vault_id, a.category_id, a.title, a.file_name, a.file_path, a.format,
                a.platform, a.source_url, a.duration_secs, a.width, a.height, a.size_bytes,
                a.thumbnail_path, a.compressed, a.created_at, a.updated_at,
                v.name AS vault_name, c.name AS category_name, c.color AS category_color
           FROM assets a
           LEFT JOIN vaults v ON v.id = a.vault_id
           LEFT JOIN categories c ON c.id = a.category_id
          WHERE a.id = {asset_id}"
    )
    .select()
    .await?;
    rows.first().map(asset_from_row).transpose()
}

/// Finds an existing asset previously downloaded from `source_url` whose file still exists on disk.
pub async fn find_asset_by_source_url(source_url: &str) -> laravel::Result<Option<MediaAsset>> {
    let trimmed = source_url.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let rows = db::query!(
        "SELECT a.id, a.vault_id, a.category_id, a.title, a.file_name, a.file_path, a.format,
                a.platform, a.source_url, a.duration_secs, a.width, a.height, a.size_bytes,
                a.thumbnail_path, a.compressed, a.created_at, a.updated_at,
                v.name AS vault_name, c.name AS category_name, c.color AS category_color
           FROM assets a
           LEFT JOIN vaults v ON v.id = a.vault_id
           LEFT JOIN categories c ON c.id = a.category_id
          WHERE a.source_url = {trimmed}
          ORDER BY a.id DESC"
    )
    .select()
    .await?;
    for row in &rows {
        let asset = asset_from_row(row)?;
        if Path::new(&asset.file_path).is_file() {
            return Ok(Some(asset));
        }
    }
    Ok(None)
}

/// Whether an asset points at this file.
pub async fn is_file_registered(file_path: &str) -> laravel::Result<bool> {
    let rows = db::query!("SELECT id FROM assets WHERE file_path = {file_path} LIMIT 1")
        .select()
        .await?;
    Ok(!rows.is_empty())
}

/// Loads a single vault by ID, equal to its entry in [`load_snapshot`].
pub async fn find_vault(vault_id: i64) -> laravel::Result<Option<VaultFolder>> {
    let rows = db::query!(
        "SELECT id, name, folder_path, description, cover_image_path, created_at, updated_at
           FROM vaults
          WHERE id = {vault_id}"
    )
    .select()
    .await?;
    let Some(row) = rows.first() else {
        return Ok(None);
    };
    let asset_rows =
        db::query!("SELECT file_path, size_bytes FROM assets WHERE vault_id = {vault_id}")
            .select()
            .await?;
    let mut sizes = Vec::with_capacity(asset_rows.len());
    for asset_row in asset_rows {
        let file_path: String = asset_row.try_get("file_path")?;
        sizes.push(live_file_size(&file_path, asset_row.try_get("size_bytes")?));
    }
    vault_from_row(row, &sizes).map(Some)
}

/// Resolves the destination playlist for uploads: uses `requested_vault_id` when provided and valid,
/// or falls back to `exports/outros/` (lazily creating it on demand when uploading without a playlist).
pub async fn resolve_upload_target_vault(
    requested_vault_id: Option<i64>,
    default_vault_root: &Path,
) -> laravel::Result<VaultFolder> {
    let snap = load_snapshot().await?;
    if let Some(vid) = requested_vault_id.filter(|&id| id > 0)
        && let Some(v) = snap.vaults.iter().find(|v| v.id == vid)
    {
        return Ok(v.clone());
    }
    if let Some(outros) = snap
        .vaults
        .iter()
        .find(|v| v.name.eq_ignore_ascii_case("outros"))
    {
        return Ok(outros.clone());
    }
    create_vault(
        "outros",
        None,
        "Uploads without playlist",
        default_vault_root,
    )
    .await
}

/// Marks an asset as compressed (`compressed = 1`) and updates its final file size and dimensions in SQLite.
pub async fn mark_asset_compressed(
    asset_id: i64,
    new_size_bytes: u64,
    width: u32,
    height: u32,
    saved_bytes: u64,
) -> laravel::Result<()> {
    let now = now_timestamp();
    let size_i = i64::try_from(new_size_bytes).unwrap_or(0);
    let width_i = i64::from(width);
    let height_i = i64::from(height);
    db::query!(
        "UPDATE assets
            SET compressed = 1,
                size_bytes = {size_i},
                width = CASE WHEN {width_i} > 0 THEN {width_i} ELSE width END,
                height = CASE WHEN {height_i} > 0 THEN {height_i} ELSE height END,
                updated_at = {now}
          WHERE id = {asset_id}"
    )
    .update()
    .await?;

    if let Ok(Some(asset)) = find_asset(asset_id).await {
        let _ = record_history_with_meta(
            "media_compressed",
            "asset",
            &asset.file_name,
            &format!(
                "saved={} · final={}",
                crate::domain::format_bytes(saved_bytes),
                crate::domain::format_bytes(new_size_bytes)
            ),
            "",
            Some(asset_id),
            &asset.file_path,
        )
        .await;
    }
    Ok(())
}

/// Loads persisted application preferences.
pub async fn load_prefs() -> laravel::Result<AppPrefs> {
    let rows = db::query!("SELECT key, value FROM app_prefs")
        .select()
        .await?;
    let mut prefs = AppPrefs::default();
    for row in rows {
        let k: String = row.try_get("key")?;
        let v: String = row.try_get("value")?;
        match k.as_str() {
            "theme" => prefs.theme = v,
            "lang" => prefs.lang = crate::i18n::Lang::from_code(&v).code().to_string(),
            "side_min" => prefs.side_min = v == "1" || v == "true",
            "zoom_pct" => {
                if let Ok(pct) = v.parse::<u16>() {
                    prefs.zoom_pct = crate::domain::normalize_zoom_pct(pct);
                }
            }
            "fullscreen" => prefs.fullscreen = v == "1" || v == "true",
            "auto_upgrade" => prefs.auto_upgrade = v == "1" || v == "true",
            "auto_logout_mins" => {
                if let Ok(mins) = v.parse::<u32>() {
                    prefs.auto_logout_mins = crate::domain::normalize_auto_logout_mins(mins);
                }
            }
            "volume_pct" => {
                if let Ok(pct) = v.parse::<u8>() {
                    prefs.volume_pct = crate::domain::normalize_volume_pct(pct);
                }
            }
            "accent" => {
                prefs.accent = crate::domain::AccentColor::parse(&v).unwrap_or_default();
            }
            "setup_completed" => prefs.setup_completed = v == "1" || v == "true",
            "repeat" => prefs.repeat = v == "1" || v == "true",
            "error_reports" => prefs.error_reports = v == "1" || v == "true",
            "yt_dlp_path" => prefs.yt_dlp_path = v,
            "ffmpeg_path" => prefs.ffmpeg_path = v,
            "ffprobe_path" => prefs.ffprobe_path = v,
            "yt_dlp_cookies_browser" => prefs.yt_dlp_cookies_browser = v,
            "yt_dlp_cookies_file" => prefs.yt_dlp_cookies_file = v,
            "default_vault_root" => prefs.default_vault_root = v,
            "server_url" => prefs.server_url = v,
            _ => {}
        }
    }
    crate::telemetry::set_enabled(prefs.error_reports);
    Ok(prefs)
}

/// Persists application preferences in `app_prefs`.
pub async fn save_prefs(prefs: &AppPrefs) -> laravel::Result<()> {
    let zoom_str = crate::domain::normalize_zoom_pct(prefs.zoom_pct).to_string();
    let logout_str = crate::domain::normalize_auto_logout_mins(prefs.auto_logout_mins).to_string();
    let volume_str = crate::domain::normalize_volume_pct(prefs.volume_pct).to_string();
    let pairs = [
        ("theme", prefs.theme.as_str()),
        ("lang", prefs.lang.as_str()),
        ("side_min", if prefs.side_min { "1" } else { "0" }),
        ("zoom_pct", zoom_str.as_str()),
        ("fullscreen", if prefs.fullscreen { "1" } else { "0" }),
        ("auto_upgrade", if prefs.auto_upgrade { "1" } else { "0" }),
        ("auto_logout_mins", logout_str.as_str()),
        ("volume_pct", volume_str.as_str()),
        ("repeat", if prefs.repeat { "1" } else { "0" }),
        ("accent", prefs.accent.code()),
        (
            "setup_completed",
            if prefs.setup_completed { "1" } else { "0" },
        ),
        ("error_reports", if prefs.error_reports { "1" } else { "0" }),
        ("yt_dlp_path", prefs.yt_dlp_path.as_str()),
        ("ffmpeg_path", prefs.ffmpeg_path.as_str()),
        ("ffprobe_path", prefs.ffprobe_path.as_str()),
        (
            "yt_dlp_cookies_browser",
            prefs.yt_dlp_cookies_browser.as_str(),
        ),
        ("yt_dlp_cookies_file", prefs.yt_dlp_cookies_file.as_str()),
        ("default_vault_root", prefs.default_vault_root.as_str()),
        ("server_url", prefs.server_url.as_str()),
    ];
    for (k, v) in pairs {
        db::query!(
            "INSERT INTO app_prefs (key, value)
             VALUES ({k}, {v})
             ON CONFLICT(key) DO UPDATE SET value = excluded.value"
        )
        .insert()
        .await?;
    }
    crate::telemetry::set_enabled(prefs.error_reports);
    Ok(())
}

/// Changes some preferences and saves them. Every key is written back, so preferences that could not
/// be read are an error: starting from the defaults would erase the user's own.
///
/// # Errors
/// Returns an error when the preferences cannot be read or saved.
pub async fn update_prefs(change: impl FnOnce(&mut AppPrefs)) -> laravel::Result<AppPrefs> {
    let mut prefs = load_prefs().await?;
    change(&mut prefs);
    save_prefs(&prefs).await?;
    Ok(prefs)
}

/// Marks the initial open-source onboarding setup as completed.
pub async fn mark_setup_completed() -> laravel::Result<()> {
    db::query!(
        "INSERT INTO app_prefs (key, value)
         VALUES ('setup_completed', '1')
         ON CONFLICT(key) DO UPDATE SET value = '1'"
    )
    .insert()
    .await?;
    Ok(())
}

/// An account operation that was refused, in words meant for the screen. Any other error of these
/// functions is a failure of the database or the system.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Refused(pub String);

fn refused(message: impl Into<String>) -> laravel::Error {
    Refused(message.into()).into()
}

fn too_many_attempts(wait_secs: u64) -> laravel::Error {
    refused(format!(
        "Too many failed attempts. Wait {wait_secs} seconds and try again."
    ))
}

const WRONG_CURRENT_PASSWORD: &str = "Wrong current password.";
const WRONG_RECOVERY: &str = "Invalid username or backup code.";
const NO_ACCOUNT: &str = "User account not found.";
const MAX_UNKNOWN_NAMES: usize = 256;

/// Names without an account are slowed down like real ones, so the wait does not tell which exist.
/// Kept in memory only, and capped because anyone can send any name.
static UNKNOWN_NAMES: LazyLock<Mutex<HashMap<String, Attempts>>> = LazyLock::new(Mutex::default);

fn count_unknown_attempt(username: &str, now: u64) -> laravel::Result<()> {
    let name: String = username.chars().take(auth::PASSWORD_MAX_LEN).collect();
    let mut names = UNKNOWN_NAMES.lock().expect("lock poisoned");
    if names.len() >= MAX_UNKNOWN_NAMES && !names.contains_key(&name) {
        names.clear();
    }
    let attempts = names.entry(name).or_default();
    *attempts = attempts.count(now).map_err(too_many_attempts)?;
    Ok(())
}

/// Password hashing takes long enough to stall the requests that share the async thread.
async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> laravel::Result<T> {
    Ok(tokio::task::spawn_blocking(work).await?)
}

/// The counter as a session carries it. It only grows by one per password change.
fn to_session_version(stored: i64) -> u32 {
    u32::try_from(stored).unwrap_or(u32::MAX)
}

/// What signing in and confirming a password need to know about one account.
struct Account {
    id: i64,
    username: String,
    is_admin: bool,
    iterations: u32,
    salt: Vec<u8>,
    digest: Vec<u8>,
    /// The digest as stored: updates compare it, so they never overwrite a newer password.
    digest_hex: String,
    session_version: u32,
    /// Present only while two-factor sign-in is on.
    totp_secret: Option<String>,
}

async fn find_account(raw_username: &str) -> laravel::Result<Option<Account>> {
    let username = raw_username.trim().to_ascii_lowercase();
    let rows = db::query!(
        "SELECT u.id, u.username, u.is_admin, u.iterations, u.salt, u.digest,
                COALESCE(s.session_version, 0) AS session_version, t.secret_base32
           FROM users u
           LEFT JOIN user_security s ON s.user_id = u.id
           LEFT JOIN user_totp t ON t.user_id = u.id AND t.enabled = 1
          WHERE LOWER(u.username) = LOWER({username})
          LIMIT 1"
    )
    .select()
    .await?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(None);
    };
    let salt_hex: String = row.try_get("salt")?;
    let digest_hex: String = row.try_get("digest")?;
    let iterations: i64 = row.try_get("iterations")?;
    let is_admin: i64 = row.try_get("is_admin")?;
    Ok(Some(Account {
        id: row.try_get("id")?,
        username: row.try_get("username")?,
        is_admin: is_admin != 0,
        iterations: u32::try_from(iterations).unwrap_or(0),
        salt: auth::decode_hex(&salt_hex).map_err(laravel::Error::msg)?,
        digest: auth::decode_hex(&digest_hex).map_err(laravel::Error::msg)?,
        digest_hex,
        session_version: to_session_version(row.try_get("session_version")?),
        totp_secret: row.try_get("secret_base32")?,
    }))
}

/// One counted attempt: the state of the account before it and after it.
struct Counted {
    before: Attempts,
    after: Attempts,
}

/// Counts an attempt before its secret is looked at, so that attempts made at the same moment
/// cannot all pass before one failure is recorded. A success takes the count back.
async fn count_attempt(user_id: i64, now: u64) -> laravel::Result<Counted> {
    // Holds the write lock from the start, so two attempts cannot read the same count.
    let mut tx = db::begin().await?;
    let row = db::query!(
        tx,
        "SELECT failed_attempts, retry_after FROM user_security WHERE user_id = {user_id}"
    )
    .select()
    .await?
    .into_iter()
    .next();
    let before = match row {
        Some(row) => Attempts {
            failures: u32::try_from(row.try_get::<i64>("failed_attempts")?).unwrap_or(0),
            retry_after: u64::try_from(row.try_get::<i64>("retry_after")?).unwrap_or(0),
        },
        None => Attempts::default(),
    };
    let after = match before.count(now) {
        Ok(after) => after,
        Err(wait_secs) => {
            tx.rollback().await?;
            return Err(too_many_attempts(wait_secs));
        }
    };
    let failures = i64::from(after.failures);
    let retry_after = i64::try_from(after.retry_after).unwrap_or(i64::MAX);
    db::query!(
        tx,
        "INSERT INTO user_security (user_id, failed_attempts, retry_after)
         VALUES ({user_id}, {failures}, {retry_after})
         ON CONFLICT(user_id) DO UPDATE SET
             failed_attempts = {failures}, retry_after = {retry_after}"
    )
    .insert()
    .await?;
    tx.commit().await?;
    Ok(Counted { before, after })
}

async fn reset_attempts(user_id: i64) -> laravel::Result<()> {
    db::query!(
        "UPDATE user_security SET failed_attempts = 0, retry_after = 0 WHERE user_id = {user_id}"
    )
    .update()
    .await?;
    Ok(())
}

/// Takes back the count of one attempt that turned out right, keeping the earlier failures.
///
/// A failure counted meanwhile keeps its wait: clearing it would let whoever knows the password
/// guess two-factor codes without waiting, by signing in at the same time.
async fn refund_attempt(user_id: i64, counted: &Counted) -> laravel::Result<()> {
    let seconds = |at: u64| i64::try_from(at).unwrap_or(i64::MAX);
    let failures = i64::from(counted.after.failures);
    let (retry_before, retry_after) = (
        seconds(counted.before.retry_after),
        seconds(counted.after.retry_after),
    );
    db::query!(
        "UPDATE user_security
            SET retry_after = CASE
                    WHEN failed_attempts = {failures} AND retry_after = {retry_after}
                    THEN {retry_before} ELSE retry_after END,
                failed_attempts = MAX(failed_attempts - 1, 0)
          WHERE user_id = {user_id}"
    )
    .update()
    .await?;
    Ok(())
}

/// Checks `password` against the account as one counted attempt, returned when it is right for the
/// caller to take back. `None` means it is wrong.
async fn try_password(
    account: &Account,
    password: &str,
    now: u64,
) -> laravel::Result<Option<Counted>> {
    let counted = count_attempt(account.id, now).await?;
    let (iterations, salt, digest) = (
        account.iterations,
        account.salt.clone(),
        account.digest.clone(),
    );
    let password = password.to_string();
    let matches = off_thread(move || {
        let matches = auth::verify_pbkdf2(iterations, &salt, &digest, &password);
        if !matches {
            // An older, cheaper hash must not answer faster than a name without an account.
            auth::spend_pbkdf2_time(auth::USER_PASSWORD_ITERATIONS.saturating_sub(iterations));
        }
        matches
    })
    .await?;
    Ok(matches.then_some(counted))
}

async fn check_current_password(username: &str, password: &str) -> laravel::Result<Account> {
    let Some(account) = find_account(username).await? else {
        return Err(refused(NO_ACCOUNT));
    };
    if try_password(&account, password, auth::unix_now())
        .await?
        .is_none()
    {
        return Err(refused(WRONG_CURRENT_PASSWORD));
    }
    reset_attempts(account.id).await?;
    Ok(account)
}

/// A password hash in the form the database stores it.
struct StoredHash {
    iterations: i64,
    salt: String,
    digest: String,
}

impl StoredHash {
    fn new((iterations, salt, digest): (u32, Vec<u8>, Vec<u8>)) -> Self {
        Self {
            iterations: i64::from(iterations),
            salt: auth::encode_hex(&salt),
            digest: auth::encode_hex(&digest),
        }
    }
}

/// Hashes a password that has to pass the strong-password rules.
async fn hash_new_password(password: &str) -> laravel::Result<StoredHash> {
    let password = password.to_string();
    let hash = off_thread(move || auth::hash_strong_password(&password))
        .await?
        .map_err(refused)?;
    Ok(StoredHash::new(hash))
}

/// Replaces a hash made with fewer iterations, now that the password is at hand.
async fn upgrade_password_hash(account: &Account, password: &str) -> laravel::Result<()> {
    let password = password.to_string();
    let hash = off_thread(move || auth::hash_password(&password))
        .await?
        .map_err(laravel::Error::msg)?;
    let StoredHash {
        iterations,
        salt,
        digest,
    } = StoredHash::new(hash);
    let (user_id, old_digest) = (account.id, account.digest_hex.as_str());
    db::query!(
        "UPDATE users SET iterations = {iterations}, salt = {salt}, digest = {digest}
          WHERE id = {user_id} AND digest = {old_digest}"
    )
    .update()
    .await?;
    Ok(())
}

/// New backup codes, with the hash of each to store.
async fn new_backup_codes() -> laravel::Result<(Vec<String>, Vec<StoredHash>)> {
    off_thread(|| {
        let codes = auth::generate_backup_codes()?;
        let hashes = codes
            .iter()
            .map(|code| auth::hash_backup_code(code).map(StoredHash::new))
            .collect::<Result<Vec<_>, String>>()?;
        Ok::<_, String>((codes, hashes))
    })
    .await?
    .map_err(laravel::Error::msg)
}

async fn insert_backup_codes(
    tx: &mut db::Transaction<'_>,
    user_id: i64,
    hashes: &[StoredHash],
) -> laravel::Result<()> {
    let now = now_timestamp();
    for StoredHash {
        iterations,
        salt,
        digest,
    } in hashes
    {
        db::query!(
            tx,
            "INSERT INTO user_backup_codes (user_id, iterations, salt, digest, used, created_at)
             VALUES ({user_id}, {iterations}, {salt}, {digest}, 0, {now})"
        )
        .insert()
        .await?;
    }
    Ok(())
}

/// The unused backup code of `user_id` that `raw_code` matches. A miss costs the same however many
/// codes the account has left.
async fn find_unused_backup_code(user_id: i64, raw_code: &str) -> laravel::Result<Option<i64>> {
    let rows = db::query!(
        "SELECT id, iterations, salt, digest FROM user_backup_codes
          WHERE user_id = {user_id} AND used = 0"
    )
    .select()
    .await?;
    let mut codes = Vec::with_capacity(rows.len());
    for row in rows {
        let salt_hex: String = row.try_get("salt")?;
        let digest_hex: String = row.try_get("digest")?;
        let (Ok(salt), Ok(digest)) = (auth::decode_hex(&salt_hex), auth::decode_hex(&digest_hex))
        else {
            continue;
        };
        let iterations: i64 = row.try_get("iterations")?;
        let iterations = u32::try_from(iterations).unwrap_or(0);
        codes.push((row.try_get::<i64>("id")?, iterations, salt, digest));
    }
    let raw_code = raw_code.to_string();
    off_thread(move || {
        let matched = codes
            .iter()
            .find(|(_, iterations, salt, digest)| {
                auth::verify_backup_code(*iterations, salt, digest, &raw_code)
            })
            .map(|(id, ..)| *id);
        if matched.is_none() {
            for _ in codes.len()..auth::BACKUP_CODE_COUNT {
                auth::spend_pbkdf2_time(auth::BACKUP_CODE_ITERATIONS);
            }
        }
        matched
    })
    .await
}

/// Raises the session counter, which refuses every session signed in before, and returns it.
async fn end_sessions(tx: &mut db::Transaction<'_>, user_id: i64) -> laravel::Result<u32> {
    db::query!(
        tx,
        "INSERT INTO user_security (user_id, session_version) VALUES ({user_id}, 1)
         ON CONFLICT(user_id) DO UPDATE SET
             session_version = session_version + 1, failed_attempts = 0, retry_after = 0"
    )
    .insert()
    .await?;
    db::query!(
        tx,
        "SELECT session_version FROM user_security WHERE user_id = {user_id}"
    )
    .scalar::<i64>()
    .await?
    .map(to_session_version)
    .ok_or_else(|| laravel::Error::msg("Failed to end the other sessions."))
}

/// Registers a new user account with strict lowercase username (`4..=16` chars), strong password,
/// and 5 cryptographically generated PBKDF2-hashed one-time backup recovery codes.
pub async fn register_user_account(
    raw_username: &str,
    raw_password: &str,
) -> laravel::Result<crate::domain::CreatedAccount> {
    let username = auth::validate_username(raw_username).map_err(refused)?;
    let StoredHash {
        iterations,
        salt,
        digest,
    } = hash_new_password(raw_password).await?;

    let existing =
        db::query!("SELECT id FROM users WHERE LOWER(username) = LOWER({username}) LIMIT 1")
            .select()
            .await?;
    if !existing.is_empty() {
        return Err(refused(format!("Username '@{username}' is already taken.")));
    }

    let (backup_codes, code_hashes) = new_backup_codes().await?;
    let now = now_timestamp();

    let mut tx = db::begin().await?;
    let user_id = db::query!(
        tx,
        "INSERT INTO users (username, iterations, salt, digest, is_admin, created_at, updated_at)
         VALUES ({username}, {iterations}, {salt}, {digest}, 1, {now}, {now})
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("Failed to create user account in SQLite."))?;
    insert_backup_codes(&mut tx, user_id, &code_hashes).await?;
    tx.commit().await?;

    let _ = mark_setup_completed().await;
    let _ = record_history(
        "user_registered",
        "user",
        &username,
        "5 backup codes issued",
    )
    .await;

    Ok(crate::domain::CreatedAccount {
        session: AuthSession {
            username,
            is_admin: true,
            session_version: 0,
            default_password: false,
        },
        backup_codes,
    })
}

/// Checks a username and password, counting failures. `None` means one of them is wrong.
///
/// With two-factor sign-in on, the session is complete only after [`verify_user_totp_or_backup`].
///
/// # Errors
/// Returns [`Refused`] while the wait after repeated failures runs, and any database failure.
pub async fn sign_in_with_password(
    username: &str,
    password: &str,
) -> laravel::Result<Option<AuthSession>> {
    sign_in_with_password_at(username, password, auth::unix_now()).await
}

/// [`sign_in_with_password`] with the clock given by the caller, in unix seconds.
///
/// # Errors
/// As [`sign_in_with_password`].
pub async fn sign_in_with_password_at(
    username: &str,
    password: &str,
    now: u64,
) -> laravel::Result<Option<AuthSession>> {
    let name = username.trim().to_ascii_lowercase();
    if name.is_empty() || password.is_empty() {
        return Ok(None);
    }
    let Some(account) = find_account(&name).await? else {
        count_unknown_attempt(&name, now)?;
        off_thread(|| auth::spend_pbkdf2_time(auth::USER_PASSWORD_ITERATIONS)).await?;
        return Ok(None);
    };
    let Some(counted) = try_password(&account, password, now).await? else {
        return Ok(None);
    };
    // With a second factor the sign-in is not over: clearing the count here would let whoever
    // knows the password guess codes without ever waiting.
    if account.totp_secret.is_some() {
        refund_attempt(account.id, &counted).await?;
    } else {
        reset_attempts(account.id).await?;
    }
    if account.iterations < auth::USER_PASSWORD_ITERATIONS
        && upgrade_password_hash(&account, password).await.is_err()
    {
        // The message is fixed: a query error would carry the hash.
        crate::telemetry::capture("database", "Could not upgrade a password hash.", |report| {
            report
        });
    }
    Ok(Some(AuthSession {
        username: account.username,
        is_admin: account.is_admin,
        session_version: account.session_version,
        default_password: password == auth::OLD_PUBLIC_PASSWORD,
    }))
}

/// Confirms the password of a signed-in user before a sensitive change.
///
/// # Errors
/// Returns [`Refused`] when it is wrong or during a wait, and any database failure.
pub async fn confirm_password(username: &str, password: &str) -> laravel::Result<()> {
    check_current_password(username, password).await.map(drop)
}

/// Changes the password and ends the sessions opened before. Returns the session that replaces the
/// caller's own.
///
/// # Errors
/// Returns [`Refused`] for a wrong current password, a new one that is weak or the same, or during
/// a wait, and any database failure.
pub async fn change_password(
    username: &str,
    current_password: &str,
    new_password: &str,
) -> laravel::Result<AuthSession> {
    let account = check_current_password(username, current_password).await?;
    if new_password == current_password {
        return Err(refused(
            "The new password must be different from the current one.",
        ));
    }
    let StoredHash {
        iterations,
        salt,
        digest,
    } = hash_new_password(new_password).await?;
    let (user_id, old_digest) = (account.id, account.digest_hex.as_str());
    let now = now_timestamp();

    let mut tx = db::begin().await?;
    let changed = db::query!(
        tx,
        "UPDATE users
            SET iterations = {iterations}, salt = {salt}, digest = {digest}, updated_at = {now}
          WHERE id = {user_id} AND digest = {old_digest}"
    )
    .update()
    .await?;
    if changed == 0 {
        tx.rollback().await?;
        return Err(refused("The password changed meanwhile. Try again."));
    }
    let session_version = end_sessions(&mut tx, user_id).await?;
    tx.commit().await?;

    let _ = record_history(
        "password_changed",
        "user",
        &account.username,
        "other sessions ended",
    )
    .await;

    Ok(AuthSession {
        username: account.username,
        is_admin: account.is_admin,
        session_version,
        default_password: false,
    })
}

/// Replaces every backup code with 5 new ones, which are only ever returned here.
///
/// # Errors
/// Returns [`Refused`] when the password is wrong or during a wait, and any database failure.
pub async fn regenerate_backup_codes(
    username: &str,
    password: &str,
) -> laravel::Result<Vec<String>> {
    let account = check_current_password(username, password).await?;
    let (codes, hashes) = new_backup_codes().await?;
    let (user_id, checked_digest) = (account.id, account.digest_hex.as_str());

    let mut tx = db::begin().await?;
    // The password may have changed while the codes were being hashed.
    let unchanged = db::query!(
        tx,
        "SELECT id FROM users WHERE id = {user_id} AND digest = {checked_digest}"
    )
    .select()
    .await?;
    if unchanged.is_empty() {
        tx.rollback().await?;
        return Err(refused("The password changed meanwhile. Try again."));
    }
    db::query!(
        tx,
        "DELETE FROM user_backup_codes WHERE user_id = {user_id}"
    )
    .delete()
    .await?;
    insert_backup_codes(&mut tx, user_id, &hashes).await?;
    tx.commit().await?;

    let _ = record_history(
        "backup_codes_regenerated",
        "user",
        &account.username,
        "5 backup codes issued",
    )
    .await;
    Ok(codes)
}

/// Whether `session` was opened after the last password change of its account. `false` as well for
/// an account that does not exist.
///
/// # Errors
/// Returns any database failure.
pub async fn is_session_current(session: &AuthSession) -> laravel::Result<bool> {
    let username = session.username.trim().to_ascii_lowercase();
    let version = db::query!(
        "SELECT COALESCE(s.session_version, 0)
           FROM users u
           LEFT JOIN user_security s ON s.user_id = u.id
          WHERE LOWER(u.username) = LOWER({username})
          LIMIT 1"
    )
    .scalar::<i64>()
    .await?;
    Ok(version.map(to_session_version) == Some(session.session_version))
}

/// Resets a user's password using one of their 5 unused backup recovery codes (single-use). Also
/// turns two-factor sign-in off and ends the sessions opened before.
///
/// # Errors
/// Returns [`Refused`] for a weak password, a username or code that does not match, or during a
/// wait, and any database failure.
pub async fn reset_password_with_backup_code(
    raw_username: &str,
    raw_backup_code: &str,
    new_password: &str,
) -> laravel::Result<AuthSession> {
    let username = auth::validate_username(raw_username).map_err(refused)?;
    auth::validate_strong_password(new_password).map_err(refused)?;
    let now = auth::unix_now();
    let Some(account) = find_account(&username).await? else {
        count_unknown_attempt(&username, now)?;
        off_thread(|| {
            for _ in 0..auth::BACKUP_CODE_COUNT {
                auth::spend_pbkdf2_time(auth::BACKUP_CODE_ITERATIONS);
            }
        })
        .await?;
        return Err(refused(WRONG_RECOVERY));
    };
    count_attempt(account.id, now).await?;
    let Some(code_id) = find_unused_backup_code(account.id, raw_backup_code).await? else {
        return Err(refused(WRONG_RECOVERY));
    };
    let StoredHash {
        iterations,
        salt,
        digest,
    } = hash_new_password(new_password).await?;
    let user_id = account.id;
    let changed_at = now_timestamp();

    let mut tx = db::begin().await?;
    let consumed = db::query!(
        tx,
        "UPDATE user_backup_codes SET used = 1 WHERE id = {code_id} AND used = 0"
    )
    .update()
    .await?;
    if consumed == 0 {
        tx.rollback().await?;
        return Err(refused(WRONG_RECOVERY));
    }
    db::query!(
        tx,
        "UPDATE users
            SET iterations = {iterations}, salt = {salt}, digest = {digest}, updated_at = {changed_at}
          WHERE id = {user_id}"
    )
    .update()
    .await?;
    db::query!(tx, "DELETE FROM user_totp WHERE user_id = {user_id}")
        .delete()
        .await?;
    let session_version = end_sessions(&mut tx, user_id).await?;
    tx.commit().await?;

    let _ = record_history(
        "password_reset_backup_code",
        "user",
        &account.username,
        "backup code consumed",
    )
    .await;

    Ok(AuthSession {
        username: account.username,
        is_admin: account.is_admin,
        session_version,
        default_password: false,
    })
}

/// Loads locally remembered login credentials if the user enabled "Remember username & password".
pub async fn load_saved_login(db_path: &Path) -> Option<auth::SavedLogin> {
    let rows = db::query!("SELECT value FROM app_prefs WHERE key = 'saved_login_v1' LIMIT 1")
        .select()
        .await
        .ok()?;
    let blob: String = rows.into_iter().next()?.try_get("value").ok()?;
    if blob.trim().is_empty() {
        return None;
    }
    let key = auth::load_or_create_local_key(db_path).ok()?;
    auth::open_saved_login(&key, &blob)
}

/// Encrypts and persists remembered login credentials locally (offline AES-256-GCM).
pub async fn save_saved_login(
    db_path: &Path,
    username: &str,
    password: &str,
) -> laravel::Result<()> {
    let key = auth::load_or_create_local_key(db_path).map_err(laravel::Error::msg)?;
    let blob = auth::seal_saved_login(&key, username, password).map_err(laravel::Error::msg)?;
    db::query!(
        "INSERT INTO app_prefs (key, value)
         VALUES ('saved_login_v1', {blob})
         ON CONFLICT(key) DO UPDATE SET value = {blob}"
    )
    .insert()
    .await?;
    Ok(())
}

/// Clears any locally remembered login credentials so the login form opens completely blank.
pub async fn clear_saved_login() -> laravel::Result<()> {
    db::query!("DELETE FROM app_prefs WHERE key = 'saved_login_v1'")
        .delete()
        .await?;
    Ok(())
}

/// Returns `true` when offline 2FA (Google Authenticator / TOTP) is active for `username`.
pub async fn is_totp_enabled(username: &str) -> laravel::Result<bool> {
    let clean = username.trim().to_ascii_lowercase();
    if clean.is_empty() {
        return Ok(false);
    }
    let rows = db::query!(
        "SELECT t.enabled
           FROM user_totp t
           INNER JOIN users u ON u.id = t.user_id
          WHERE LOWER(u.username) = LOWER({clean})
          LIMIT 1"
    )
    .select()
    .await?;
    let enabled: i64 = rows
        .into_iter()
        .next()
        .and_then(|r| r.try_get("enabled").ok())
        .unwrap_or(0);
    Ok(enabled != 0)
}

/// Enables offline 2FA (TOTP) for `username` after verifying a live 6-digit code from the authenticator app.
///
/// # Errors
/// Fails when the code is wrong, the account does not exist, or 2FA is already enabled: an active
/// secret is replaced only after [`disable_user_totp`].
pub async fn enable_user_totp(
    username: &str,
    secret_base32: &str,
    verification_code: &str,
) -> laravel::Result<()> {
    let clean_secret: String = secret_base32
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let Some(step) = auth::matching_totp_step(&clean_secret, verification_code, auth::unix_now())
    else {
        return Err(refused(
            "Invalid 6-digit authenticator code. Check your phone's clock and try again.",
        ));
    };

    let clean_user = username.trim().to_ascii_lowercase();
    let user_rows = db::query!(
        "SELECT id, username FROM users WHERE LOWER(username) = LOWER({clean_user}) LIMIT 1"
    )
    .select()
    .await?;
    let Some(urow) = user_rows.into_iter().next() else {
        return Err(refused(NO_ACCOUNT));
    };
    let user_id: i64 = urow.try_get("id")?;
    let stored_username: String = urow.try_get("username")?;
    let now = now_timestamp();

    let mut tx = db::begin().await?;
    let written = db::query!(
        tx,
        "INSERT INTO user_totp (user_id, secret_base32, enabled, created_at, updated_at)
         VALUES ({user_id}, {clean_secret}, 1, {now}, {now})
         ON CONFLICT(user_id) DO UPDATE SET
             secret_base32 = {clean_secret},
             enabled = 1,
             updated_at = {now}
           WHERE user_totp.enabled = 0"
    )
    .update()
    .await?;
    if written == 0 {
        tx.rollback().await?;
        return Err(refused(
            "2FA is already enabled. Disable it before setting it up again.",
        ));
    }
    // The code that turned it on is used, so it must not open a session as well.
    let step = i64::try_from(step).unwrap_or(i64::MAX);
    db::query!(
        tx,
        "INSERT INTO user_security (user_id, last_totp_step) VALUES ({user_id}, {step})
         ON CONFLICT(user_id) DO UPDATE SET last_totp_step = {step}"
    )
    .insert()
    .await?;
    tx.commit().await?;

    let _ = record_history(
        "totp_enabled",
        "user",
        &stored_username,
        "offline 2FA enabled",
    )
    .await;
    Ok(())
}

/// Disables offline 2FA for `username` after confirming either their current password or a valid 6-digit TOTP code.
///
/// # Errors
/// Returns [`Refused`] when neither matches or during a wait, and any database failure.
pub async fn disable_user_totp(username: &str, password_or_code: &str) -> laravel::Result<()> {
    let Some(account) = find_account(username).await? else {
        return Err(refused(NO_ACCOUNT));
    };
    let now = auth::unix_now();
    let mut confirmed = try_password(&account, password_or_code, now)
        .await?
        .is_some();
    if !confirmed
        && let Some(secret) = &account.totp_secret
        && let Some(step) = auth::matching_totp_step(secret, password_or_code, now)
    {
        confirmed = consume_totp_step(account.id, step, now).await?;
    }
    if !confirmed {
        return Err(refused(
            "Enter your current password or a valid 6-digit 2FA code to disable 2FA.",
        ));
    }
    reset_attempts(account.id).await?;

    let user_id = account.id;
    db::query!("DELETE FROM user_totp WHERE user_id = {user_id}")
        .delete()
        .await?;

    let _ = record_history(
        "totp_disabled",
        "user",
        &account.username,
        "offline 2FA disabled",
    )
    .await;
    Ok(())
}

/// Records the time step of a valid code and clears the failures. A step that is not newer than
/// the last one is a replay. It is one statement, so of two requests with one code only one passes.
async fn consume_totp_step(user_id: i64, step: u64, now: u64) -> laravel::Result<bool> {
    let step = i64::try_from(step).unwrap_or(i64::MAX);
    // A stored step ahead of the accepted window was written while the clock was wrong.
    let newest = i64::try_from(now / auth::TOTP_PERIOD_SECS)
        .unwrap_or(i64::MAX)
        .saturating_add(auth::TOTP_WINDOW_STEPS);
    let accepted = db::query!(
        "UPDATE user_security
            SET last_totp_step = {step}, failed_attempts = 0, retry_after = 0
          WHERE user_id = {user_id} AND (last_totp_step < {step} OR last_totp_step > {newest})"
    )
    .update()
    .await?;
    Ok(accepted == 1)
}

/// Verifies either a live 6-digit TOTP code OR consumes a single-use backup recovery code for
/// `username`. Each code works once.
///
/// # Errors
/// Returns [`Refused`] while the wait after repeated failures runs, and any database failure.
pub async fn verify_user_totp_or_backup(username: &str, raw_code: &str) -> laravel::Result<bool> {
    verify_user_totp_or_backup_at(username, raw_code, auth::unix_now()).await
}

/// [`verify_user_totp_or_backup`] with the clock given by the caller, in unix seconds.
///
/// # Errors
/// As [`verify_user_totp_or_backup`].
pub async fn verify_user_totp_or_backup_at(
    username: &str,
    raw_code: &str,
    now: u64,
) -> laravel::Result<bool> {
    let Some(account) = find_account(username).await? else {
        return Ok(false);
    };
    let Some(secret) = &account.totp_secret else {
        return Ok(true);
    };
    count_attempt(account.id, now).await?;
    if let Some(step) = auth::matching_totp_step(secret, raw_code, now) {
        return consume_totp_step(account.id, step, now).await;
    }

    // Fallback: allow a single-use backup recovery code so the user is never locked out offline
    let Some(code_id) = find_unused_backup_code(account.id, raw_code).await? else {
        return Ok(false);
    };
    let consumed =
        db::query!("UPDATE user_backup_codes SET used = 1 WHERE id = {code_id} AND used = 0")
            .update()
            .await?;
    if consumed == 0 {
        return Ok(false);
    }
    reset_attempts(account.id).await?;
    Ok(true)
}

#[cfg(test)]
mod location_tests {
    use super::*;

    const WRITABLE: bool = true;
    const READ_ONLY: bool = false;

    /// An executable in `app`, a user folder in `user`, and the given existing paths.
    fn choose(portable_allowed: bool, exe_dir_writable: bool, existing: &[&str]) -> PathBuf {
        choose_db_path(
            DbCandidates {
                exe_dir: Some("app".into()),
                user_data_dir: Some("user".into()),
                portable_allowed,
                ..DbCandidates::default()
            },
            |path| existing.iter().any(|known| path == Path::new(known)),
            |_| exe_dir_writable,
        )
    }

    #[test]
    fn an_existing_library_is_always_found() {
        let (beside, shared, user) = (
            "app/doclip.sqlite",
            "app/shared/doclip.sqlite",
            "user/doclip.sqlite",
        );
        for portable_allowed in [true, false] {
            for writable in [WRITABLE, READ_ONLY] {
                for (existing, expected) in [
                    (vec![beside], beside),
                    (vec![shared, "app/shared"], shared),
                    // An empty `shared` folder must not hide the library next to it.
                    (vec![beside, "app/shared"], beside),
                    (vec![beside, shared, "app/shared"], shared),
                    (vec![user], user),
                    (vec![user, "app/shared"], user),
                    (vec![beside, user], beside),
                ] {
                    assert_eq!(
                        choose(portable_allowed, writable, &existing),
                        Path::new(expected),
                        "portable {portable_allowed}, writable {writable}, existing {existing:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_new_library_is_portable_only_on_windows_in_a_writable_folder() {
        let in_user_dir = Path::new("user/doclip.sqlite");

        assert_eq!(choose(true, WRITABLE, &[]), Path::new("app/doclip.sqlite"));
        assert_eq!(
            choose(true, WRITABLE, &["app/shared"]),
            Path::new("app/shared/doclip.sqlite")
        );
        assert_eq!(choose(true, READ_ONLY, &[]), in_user_dir);
        assert_eq!(choose(false, WRITABLE, &[]), in_user_dir);
        assert_eq!(choose(false, READ_ONLY, &[]), in_user_dir);
    }

    #[cfg(windows)]
    #[test]
    fn a_program_files_folder_is_recognised_in_any_case() {
        let program_files = [
            PathBuf::from(r"C:\Program Files"),
            PathBuf::from(r"C:\Program Files (x86)"),
        ];
        for (exe_dir, expected) in [
            (r"C:\Program Files\DoClip", true),
            (r"c:\program files (x86)\DoClip", true),
            (r"C:\Program Files Portable\DoClip", false),
            (r"C:\Users\ana\AppData\Local\Programs\DoClip", false),
        ] {
            assert_eq!(
                is_in_program_files(Path::new(exe_dir), &program_files),
                expected,
                "{exe_dir}"
            );
        }
    }

    #[test]
    fn a_stored_root_is_the_folder_without_the_vault_name() {
        let folder = Path::new("lib").join("exports").join("games").join("gta6");
        let folder = folder.to_string_lossy();
        let exports = Path::new("lib").join("exports");

        assert_eq!(stored_exports_root(&folder, "games/gta6"), Some(exports));
        assert_eq!(stored_exports_root(&folder, "games/other"), None);
        assert_eq!(stored_exports_root("games", "games/gta6"), None);
    }

    #[test]
    fn explicit_choices_win_over_existing_libraries() {
        let candidates = |from_env: Option<&str>| DbCandidates {
            from_env: from_env.map(PathBuf::from),
            project_root: Some("checkout".into()),
            exe_dir: Some("app".into()),
            user_data_dir: Some("user".into()),
            portable_allowed: true,
        };

        assert_eq!(
            choose_db_path(candidates(Some("mine/other.sqlite")), |_| true, |_| true),
            Path::new("mine/other.sqlite")
        );
        assert_eq!(
            choose_db_path(candidates(None), |_| true, |_| true),
            Path::new("checkout/shared/doclip.sqlite")
        );
    }

    #[test]
    fn without_a_user_folder_the_library_stays_beside_the_executable() {
        let candidates = DbCandidates {
            exe_dir: Some("app".into()),
            ..DbCandidates::default()
        };

        assert_eq!(
            choose_db_path(candidates, |_| false, |_| false),
            Path::new("app/doclip.sqlite")
        );
        assert_eq!(
            choose_db_path(DbCandidates::default(), |_| false, |_| false),
            Path::new("doclip.sqlite")
        );
    }

    #[test]
    fn a_library_in_a_read_only_folder_is_named_and_not_replaced() {
        let dir = tempfile::tempdir().expect("temp dir");
        let db_path = dir.path().join(DB_FILE_NAME);
        assert_eq!(ensure_library_is_writable(&db_path, |_| false), Ok(()));
        std::fs::write(&db_path, b"library").expect("write library");

        let err = ensure_library_is_writable(&db_path, |_| false).expect_err("read-only");

        assert!(err.contains(&db_path.display().to_string()), "{err}");
        assert_eq!(
            ensure_library_is_writable(&db_path, is_writable_dir),
            Ok(())
        );
        assert_eq!(std::fs::read_dir(dir.path()).expect("read dir").count(), 1);
    }

    #[test]
    fn a_folder_that_does_not_exist_is_not_writable() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(is_writable_dir(dir.path()));
        assert!(!is_writable_dir(&dir.path().join("missing")));
    }

    #[test]
    fn a_checkout_keeps_its_library_in_shared() {
        if std::env::var_os("DATABASE_URL").is_some() {
            return;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the crate is inside the checkout");

        assert_eq!(
            resolve_default_db_path(),
            root.join("shared").join(DB_FILE_NAME)
        );
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::os::windows::fs::OpenOptionsExt as _;

    use super::retry_while_locked;

    #[test]
    fn a_file_still_open_in_the_player_is_deleted_once_it_closes() {
        let dir = tempfile::tempdir().expect("temp dir");
        let media = dir.path().join("clip.mp4");
        std::fs::write(&media, b"x").expect("write");
        let open = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&media)
            .expect("open without sharing deletion");
        assert!(std::fs::remove_file(&media).is_err());

        let player = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            drop(open);
        });
        retry_while_locked(|| std::fs::remove_file(&media)).expect("deleted after the close");
        player.join().expect("player thread");
        assert!(!media.exists());
        assert!(retry_while_locked(|| std::fs::remove_file(&media)).is_err());
    }
}
