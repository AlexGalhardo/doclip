//! Downloads of whole YouTube playlists and channels, run in threads of their own so that an
//! assistant starts one and asks about it later.
//!
//! A job lists everything first, so it knows every video before it downloads any: a video that is in
//! two playlists is fetched once and copied, and no two workers can get the same one.

use std::collections::{HashMap, HashSet, VecDeque};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::domain::{
    DownloadFormat, MAX_DURATION_SECS, MediaAsset, MediaPlatform, VaultFolder,
    sanitize_vault_folder_name, validate_asset_name, vault_media_subdir,
};
use crate::media::{
    self, CollectionItems, DownloadFailure, DownloadRequest, ListedPlaylist, ListedVideo,
    MediaTools, PlaylistVideos, ProcessedMedia, RemoteProbe,
};
use crate::services::backend::DesktopBackend;
use crate::telemetry;

/// Videos one job may hold; a larger request is refused.
pub const MAX_JOB_VIDEOS: usize = 5_000;
/// Wait after the first refusal of a video for too many requests, doubled at each new one.
pub const THROTTLE_PAUSE: Duration = Duration::from_secs(30);
const MAX_THROTTLE_RETRIES: u32 = 3;
const SUCCESSES_TO_GROW: u32 = 20;
const MAX_REPORTED_FAILURES: usize = 50;
const MAX_KEPT_JOBS: usize = 20;
const LISTING_THREADS: usize = 4;
/// Shorter than what the library accepts, so that `exports/<channel>/<playlist>/audio/<title>` stays
/// within the path length other programs can open.
const MAX_FOLDER_NAME_LEN: usize = 60;
const MAX_CLIP_NAME_LEN: usize = 100;

/// What to download and how.
#[derive(Debug, Clone)]
pub struct JobRequest {
    pub url: String,
    pub format: DownloadFormat,
    /// Name of the folder that holds the playlists; the channel's when `None`.
    pub parent_name: Option<String>,
    pub category_id: Option<i64>,
    /// Downloads at once, between 1 and the number of cores.
    pub parallel: Option<usize>,
    /// Optional 1-based item indices to include from a single playlist (e.g. `[1, 3, 5]`).
    pub items: Option<Vec<usize>>,
    pub throttle_pause: Duration,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobStarted {
    pub job_id: u64,
    pub parent_folder: String,
    pub workers: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Listing,
    Running,
    Cancelling,
    Finished,
    Cancelled,
    /// The job as a whole could not go on; `error` says why.
    Failed,
}

impl JobState {
    #[must_use]
    pub const fn is_over(self) -> bool {
        matches!(self, Self::Finished | Self::Cancelled | Self::Failed)
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct PlaylistCounts {
    pub total: usize,
    pub done: usize,
    /// Playlists that could not be listed.
    pub failed: usize,
    pub unavailable: usize,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct VideoCounts {
    pub total: usize,
    pub done: usize,
    pub skipped: usize,
    pub copied: usize,
    pub failed: usize,
    pub unavailable: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobFailure {
    pub title: String,
    pub url: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobStatus {
    pub job_id: u64,
    pub state: JobState,
    pub format: &'static str,
    pub parent_folder: String,
    pub workers: usize,
    /// Lower than `workers` while the site asks to slow down.
    pub active_limit: usize,
    pub playlists: PlaylistCounts,
    pub videos: VideoCounts,
    pub current: Vec<String>,
    /// The first failures; `videos.failed` and `playlists.failed` count all of them.
    pub failures: Vec<JobFailure>,
    pub bytes: u64,
    pub elapsed_secs: u64,
    pub error: Option<String>,
}

/// The jobs of this process. Clones share them.
#[derive(Clone, Default)]
pub struct PlaylistJobs {
    registry: Arc<Mutex<Registry>>,
}

#[derive(Default)]
struct Registry {
    last_id: u64,
    jobs: VecDeque<Arc<Job>>,
}

impl PlaylistJobs {
    /// The state of a job, the latest when `id` is `None`, waiting up to `wait` for it to end.
    ///
    /// # Errors
    /// Returns an error when there is no such job.
    pub fn status(&self, id: Option<u64>, wait: Duration) -> Result<JobStatus, String> {
        Ok(self.find(id)?.wait(wait))
    }

    /// Stops a job from taking new videos; those in progress are finished.
    ///
    /// # Errors
    /// Returns an error when there is no such job.
    pub fn cancel(&self, id: Option<u64>) -> Result<JobStatus, String> {
        let job = self.find(id)?;
        job.cancel();
        Ok(job.wait(Duration::ZERO))
    }

    /// Cancels the running job and waits for its downloads, so that no half file stays behind.
    pub fn cancel_and_wait(&self) {
        let running = self.running();
        if let Some(job) = running {
            job.cancel();
            let mut progress = job.lock();
            while !progress.state.is_over() {
                progress = job.sleep(progress);
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, Registry> {
        self.registry.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn running(&self) -> Option<Arc<Job>> {
        self.lock()
            .jobs
            .iter()
            .find(|job| !job.lock().state.is_over())
            .cloned()
    }

    fn find(&self, id: Option<u64>) -> Result<Arc<Job>, String> {
        let registry = self.lock();
        let found = match id {
            Some(id) => registry.jobs.iter().find(|job| job.id == id),
            None => registry.jobs.back(),
        };
        found.cloned().ok_or_else(|| {
            id.map_or_else(
                || "No download job was started yet.".to_string(),
                |id| format!("Download job #{id} not found."),
            )
        })
    }

    /// Registers a new job, one at a time per process.
    fn open(&self, format: DownloadFormat, workers: usize) -> Result<Arc<Job>, String> {
        let mut registry = self.lock();
        if let Some(job) = registry.jobs.iter().find(|job| !job.lock().state.is_over()) {
            return Err(format!(
                "Download job #{} is still running. Follow it with get_download_job or stop it with cancel_download_job.",
                job.id
            ));
        }
        registry.last_id += 1;
        let job = Arc::new(Job::new(registry.last_id, format, workers));
        registry.jobs.push_back(Arc::clone(&job));
        // Every job but the new one is over.
        while registry.jobs.len() > MAX_KEPT_JOBS + 1 {
            registry.jobs.pop_front();
        }
        Ok(job)
    }

    fn discard(&self, id: u64) {
        self.lock().jobs.retain(|job| job.id != id);
    }
}

/// How many videos are fetched at once: fewer while the site asks to slow down.
#[derive(Debug)]
struct Throttle {
    max: usize,
    limit: usize,
    /// Counts the reductions, to tell apart the refusals that came before the last one.
    epoch: u32,
    successes: u32,
    resume_at: Option<Instant>,
}

impl Throttle {
    const fn new(max: usize) -> Self {
        Self {
            max,
            limit: max,
            epoch: 0,
            successes: 0,
            resume_at: None,
        }
    }

    /// `attempt_epoch` is the epoch in which the refused download started: many downloads refused at
    /// the same moment halve the limit once.
    fn refused(&mut self, attempt_epoch: u32, pause: Duration, now: Instant) {
        if attempt_epoch == self.epoch {
            self.limit = (self.limit / 2).max(1);
            self.epoch += 1;
        }
        self.successes = 0;
        self.resume_at = self.resume_at.max(Some(now + pause));
    }

    fn succeeded(&mut self) {
        self.successes += 1;
        if self.successes >= SUCCESSES_TO_GROW && self.limit < self.max {
            self.limit += 1;
            self.successes = 0;
        }
    }

    fn pause_left(&self, now: Instant) -> Option<Duration> {
        self.resume_at?
            .checked_duration_since(now)
            .filter(|left| !left.is_zero())
    }
}

/// The folder of the library a video goes to.
#[derive(Debug, Clone)]
struct Folder {
    vault_id: i64,
    path: PathBuf,
    /// Position of its playlist in the job.
    playlist: usize,
}

enum Source {
    /// Downloaded once, then copied to the other folders that hold the same video.
    Site { copies: Vec<Folder> },
    /// Already in another folder of the library.
    Library(Box<MediaAsset>),
}

struct Task {
    video: ListedVideo,
    folder: Folder,
    source: Source,
    refusals: u32,
}

enum Outcome {
    Downloaded(u64),
    Copied(u64),
    Failed(String),
}

struct Progress {
    state: JobState,
    cancel: bool,
    parent_folder: String,
    playlists: PlaylistCounts,
    videos: VideoCounts,
    /// Videos of each playlist still without an outcome.
    open_videos: Vec<usize>,
    queue: VecDeque<Task>,
    running: usize,
    throttle: Throttle,
    current: Vec<String>,
    failures: Vec<JobFailure>,
    bytes: u64,
    ended: Option<Instant>,
    error: Option<String>,
}

struct Job {
    id: u64,
    format: DownloadFormat,
    workers: usize,
    started: Instant,
    progress: Mutex<Progress>,
    /// Signalled on every change of `progress`.
    changed: Condvar,
    /// Names of the clips being written, which the library does not know yet.
    reserved: Mutex<HashSet<String>>,
}

impl Job {
    fn new(id: u64, format: DownloadFormat, workers: usize) -> Self {
        Self {
            id,
            format,
            workers,
            started: Instant::now(),
            progress: Mutex::new(Progress {
                state: JobState::Listing,
                cancel: false,
                parent_folder: String::new(),
                playlists: PlaylistCounts::default(),
                videos: VideoCounts::default(),
                open_videos: Vec::new(),
                queue: VecDeque::new(),
                running: 0,
                throttle: Throttle::new(workers),
                current: Vec::new(),
                failures: Vec::new(),
                bytes: 0,
                ended: None,
                error: None,
            }),
            changed: Condvar::new(),
            reserved: Mutex::new(HashSet::new()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn sleep<'a>(&self, progress: MutexGuard<'a, Progress>) -> MutexGuard<'a, Progress> {
        self.changed
            .wait(progress)
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn update(&self, change: impl FnOnce(&mut Progress)) {
        change(&mut self.lock());
        self.changed.notify_all();
    }

    fn cancel(&self) {
        self.update(|progress| {
            if !progress.state.is_over() {
                progress.cancel = true;
                progress.queue.clear();
            }
        });
    }

    fn is_cancelled(&self) -> bool {
        self.lock().cancel
    }

    fn wait(&self, limit: Duration) -> JobStatus {
        let (progress, _) = self
            .changed
            .wait_timeout_while(self.lock(), limit, |progress| !progress.state.is_over())
            .unwrap_or_else(PoisonError::into_inner);
        JobStatus {
            job_id: self.id,
            state: if progress.cancel && !progress.state.is_over() {
                JobState::Cancelling
            } else {
                progress.state
            },
            format: self.format.extension(),
            parent_folder: progress.parent_folder.clone(),
            workers: self.workers,
            active_limit: progress.throttle.limit,
            playlists: progress.playlists,
            videos: progress.videos,
            current: progress.current.clone(),
            failures: progress.failures.clone(),
            bytes: progress.bytes,
            elapsed_secs: progress
                .ended
                .unwrap_or_else(Instant::now)
                .duration_since(self.started)
                .as_secs(),
            error: progress.error.clone(),
        }
    }

    /// Ends the job once; later calls change nothing.
    fn finish(&self, result: Result<(), String>) {
        self.update(|progress| {
            if progress.state.is_over() {
                return;
            }
            progress.state = match result {
                Err(err) => {
                    progress.error = Some(err);
                    JobState::Failed
                }
                Ok(()) if progress.cancel => JobState::Cancelled,
                Ok(()) => JobState::Finished,
            };
            progress.queue.clear();
            progress.current.clear();
            progress.ended = Some(Instant::now());
        });
    }

    /// The next video for a worker, waiting while the limit or a pause holds it back. `None` when
    /// there is nothing left to do.
    fn next_task(&self) -> Option<(Task, u32)> {
        let mut progress = self.lock();
        loop {
            // A running download may still put its video back in the queue.
            if progress.queue.is_empty() && (progress.running == 0 || progress.cancel) {
                return None;
            }
            if !progress.queue.is_empty() && progress.running < progress.throttle.limit {
                if let Some(left) = progress.throttle.pause_left(Instant::now()) {
                    progress = self
                        .changed
                        .wait_timeout(progress, left)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0;
                    continue;
                }
                let task = progress.queue.pop_front()?;
                progress.running += 1;
                return Some((task, progress.throttle.epoch));
            }
            progress = self.sleep(progress);
        }
    }

    fn retry(&self, mut task: Task, epoch: u32, pause: Duration) {
        task.refusals += 1;
        let pause = pause.saturating_mul(1 << (task.refusals - 1));
        self.update(|progress| {
            progress.throttle.refused(epoch, pause, Instant::now());
            if !progress.cancel {
                progress.queue.push_front(task);
            }
        });
    }

    fn record(&self, playlist: usize, video: &ListedVideo, outcome: Outcome) {
        self.update(|progress| {
            match outcome {
                Outcome::Downloaded(bytes) => {
                    progress.videos.done += 1;
                    progress.bytes += bytes;
                }
                Outcome::Copied(bytes) => {
                    progress.videos.copied += 1;
                    progress.bytes += bytes;
                }
                Outcome::Failed(reason) => {
                    progress.videos.failed += 1;
                    report_failure(progress, &video.title, &video.url, reason);
                }
            }
            close_video(progress, playlist);
        });
    }

    fn skip(&self, playlist: usize) {
        self.update(|progress| {
            progress.videos.skipped += 1;
            close_video(progress, playlist);
        });
    }
}

fn report_failure(progress: &mut Progress, title: &str, url: &str, reason: String) {
    if progress.failures.len() < MAX_REPORTED_FAILURES {
        progress.failures.push(JobFailure {
            title: title.to_string(),
            url: url.to_string(),
            reason,
        });
    }
}

fn close_video(progress: &mut Progress, playlist: usize) {
    if let Some(open) = progress.open_videos.get_mut(playlist) {
        *open = open.saturating_sub(1);
        if *open == 0 {
            progress.playlists.done += 1;
        }
    }
}

/// Fails the job if its thread unwinds, which would otherwise block every later job.
struct FailOnPanic<'a>(&'a Job);

impl Drop for FailOnPanic<'_> {
    fn drop(&mut self) {
        self.0
            .finish(Err("The download job stopped unexpectedly.".into()));
    }
}

/// Gives back the place of a worker in the limit, even if its download panics.
struct Slot<'a>(&'a Job);

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.0.update(|progress| progress.running -= 1);
    }
}

/// What every worker of a job needs.
struct Context {
    backend: DesktopBackend,
    tools: MediaTools,
    owner: String,
    category_id: Option<i64>,
    pause: Duration,
}

struct Listed {
    title: String,
    content: PlaylistVideos,
}

/// Starts a job and returns as soon as the address itself is listed; the playlists and the videos
/// follow in threads of their own.
///
/// # Errors
/// Returns an error when a job is already running, the address cannot be listed or holds nothing,
/// a name or category is invalid, or a single playlist is larger than [`MAX_JOB_VIDEOS`].
pub fn start(backend: &DesktopBackend, request: JobRequest) -> Result<JobStarted, String> {
    let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let default_workers = if request.format.is_audio() {
        cores
    } else {
        // The video encoder already spreads one file over many threads.
        (cores / 4).max(1)
    };
    let workers = request
        .parallel
        .map_or(default_workers, |asked| asked.clamp(1, cores));
    let jobs = backend.playlist_jobs();
    let job = jobs.open(request.format, workers)?;
    let prepared = prepare(backend, &request).inspect_err(|_| jobs.discard(job.id))?;
    let parent_folder = prepared.parent_folder.clone();
    job.update(|progress| progress.parent_folder.clone_from(&parent_folder));

    let started = JobStarted {
        job_id: job.id,
        parent_folder,
        workers,
    };
    let running = Arc::clone(&job);
    let context_backend = backend.clone();
    std::thread::Builder::new()
        .name("doclip-playlists".into())
        .spawn(move || {
            let guard = FailOnPanic(&running);
            let result = run(context_backend, &running, prepared, &request);
            running.finish(result);
            drop(guard);
        })
        .map_err(|err| {
            jobs.discard(job.id);
            format!("Could not start the download job: {err}")
        })?;
    Ok(started)
}

struct Prepared {
    tools: MediaTools,
    owner: String,
    parent_folder: String,
    /// The single playlist of the address, or those of the channel.
    playlists: Vec<ListedPlaylist>,
    unavailable_playlists: usize,
}

fn prepare(backend: &DesktopBackend, request: &JobRequest) -> Result<Prepared, String> {
    let typed_parent = request
        .parent_name
        .as_deref()
        .map(sanitize_vault_folder_name)
        .transpose()?;
    if let Some(id) = request.category_id
        && !backend
            .load_snapshot()?
            .categories
            .iter()
            .any(|c| c.id == id)
    {
        return Err(format!("Category #{id} not found."));
    }
    let tools = backend.discover_tools();
    let listing = media::list_collection(&tools, &request.url)?;
    let parent_folder = typed_parent.map_or_else(
        || folder_segment(&listing.owner, "youtube"),
        |typed| folder_segment(&typed, "youtube"),
    );
    let (playlists, unavailable_playlists) = match listing.items {
        CollectionItems::Videos(mut videos) => {
            if let Some(selected) = request.items.as_deref() {
                videos = videos
                    .into_iter()
                    .enumerate()
                    .filter(|(idx, _)| selected.contains(&(idx + 1)))
                    .map(|(_, v)| v)
                    .collect();
                if videos.is_empty() {
                    return Err("None of the requested playlist item numbers exist.".into());
                }
            }
            ensure_job_size(videos.len())?;
            let content = PlaylistVideos {
                videos,
                unavailable: listing.unavailable,
            };
            let playlist = ListedPlaylist {
                title: listing.title,
                url: request.url.clone(),
                videos: Some(content),
            };
            (vec![playlist], 0)
        }
        CollectionItems::Playlists(playlists) => (playlists, listing.unavailable),
    };
    if playlists.is_empty() {
        return Err("This address has no playlist to download.".into());
    }
    Ok(Prepared {
        tools,
        owner: listing.owner,
        parent_folder,
        playlists,
        unavailable_playlists,
    })
}

fn ensure_job_size(videos: usize) -> Result<(), String> {
    if videos > MAX_JOB_VIDEOS {
        return Err(format!(
            "This request holds {videos} videos, and one job takes at most {MAX_JOB_VIDEOS}. Ask for fewer playlists at a time."
        ));
    }
    Ok(())
}

fn run(
    backend: DesktopBackend,
    job: &Job,
    prepared: Prepared,
    request: &JobRequest,
) -> Result<(), String> {
    let playlists = list_all(job, &prepared);
    if job.is_cancelled() {
        return Ok(());
    }
    ensure_job_size(playlists.iter().map(|p| p.content.videos.len()).sum())?;
    job.update(|progress| {
        progress.videos.total = playlists.iter().map(|p| p.content.videos.len()).sum();
        progress.videos.unavailable = playlists.iter().map(|p| p.content.unavailable).sum();
        progress.open_videos = playlists.iter().map(|p| p.content.videos.len()).collect();
        progress.playlists.done = progress.open_videos.iter().filter(|n| **n == 0).count();
    });

    let (folders, category_id) = create_folders(&backend, &prepared, &playlists, request)?;
    plan(&backend, job, playlists, folders)?;
    job.update(|progress| progress.state = JobState::Running);

    let context = Context {
        backend,
        tools: prepared.tools,
        owner: prepared.owner,
        category_id,
        pause: request.throttle_pause,
    };
    std::thread::scope(|scope| {
        for _ in 0..job.workers {
            scope.spawn(|| work(&context, job));
        }
    });
    Ok(())
}

/// Lists the playlists whose videos did not come with the channel, a few at a time. One that cannot
/// be listed is reported and left out.
fn list_all(job: &Job, prepared: &Prepared) -> Vec<Listed> {
    let playlists = &prepared.playlists;
    job.update(|progress| {
        progress.playlists.total = playlists.len();
        progress.playlists.unavailable = prepared.unavailable_playlists;
    });
    let next = AtomicUsize::new(0);
    let listed: Vec<Mutex<Option<PlaylistVideos>>> =
        playlists.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..LISTING_THREADS.min(job.workers).min(playlists.len()) {
            scope.spawn(|| {
                while !job.is_cancelled() {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(playlist) = playlists.get(index) else {
                        break;
                    };
                    match list_one(&prepared.tools, playlist) {
                        Ok(content) => {
                            *listed[index].lock().unwrap_or_else(PoisonError::into_inner) =
                                Some(content);
                        }
                        Err(reason) => job.update(|progress| {
                            progress.playlists.failed += 1;
                            report_failure(progress, &playlist.title, &playlist.url, reason);
                        }),
                    }
                }
            });
        }
    });
    playlists
        .iter()
        .zip(listed)
        .filter_map(|(playlist, content)| {
            let content = content
                .into_inner()
                .unwrap_or_else(PoisonError::into_inner)?;
            Some(Listed {
                title: playlist.title.clone(),
                content,
            })
        })
        .collect()
}

fn list_one(tools: &MediaTools, playlist: &ListedPlaylist) -> Result<PlaylistVideos, String> {
    if let Some(content) = &playlist.videos {
        return Ok(content.clone());
    }
    let listing = media::list_collection(tools, &playlist.url)?;
    match listing.items {
        CollectionItems::Videos(videos) => Ok(PlaylistVideos {
            videos,
            unavailable: listing.unavailable,
        }),
        CollectionItems::Playlists(_) => Err("This entry is not a playlist of videos.".into()),
    }
}

/// `exports/<parent>/<playlist>` for every playlist, reusing what an earlier request created. Returns
/// the folders and the category of the clips.
fn create_folders(
    backend: &DesktopBackend,
    prepared: &Prepared,
    playlists: &[Listed],
    request: &JobRequest,
) -> Result<(Vec<Folder>, Option<i64>), String> {
    let vaults = backend.load_snapshot()?.vaults;
    let parent = match vaults.iter().find(|v| v.name == prepared.parent_folder) {
        Some(parent) => parent.clone(),
        None => backend.create_vault_without_category(&prepared.parent_folder, None, "")?,
    };
    // One category for the whole channel: one per playlist would fill the library's.
    let category_id = match request.category_id {
        Some(id) => Some(id),
        None => backend
            .ensure_category_for_vault(&parent.name)?
            .map(|category| category.id),
    };

    let mut claimed = HashSet::new();
    let folders = playlists
        .iter()
        .enumerate()
        .map(|(index, playlist)| {
            let vault = playlist_folder(backend, &vaults, &parent, &playlist.title, &mut claimed)?;
            Ok(Folder {
                vault_id: vault.id,
                path: PathBuf::from(vault.folder_path),
                playlist: index,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((folders, category_id))
}

/// Two titles can give the same folder name. A folder is reused only when its description is this
/// title, or empty and no other playlist of the job took it.
fn playlist_folder(
    backend: &DesktopBackend,
    vaults: &[VaultFolder],
    parent: &VaultFolder,
    title: &str,
    claimed: &mut HashSet<String>,
) -> Result<VaultFolder, String> {
    let segment = folder_segment(title, "playlist");
    let title = title.trim();
    let mut candidate = segment.clone();
    let mut n = 2u32;
    loop {
        let full_name = format!("{}/{candidate}", parent.name);
        let existing = vaults.iter().find(|v| v.name == full_name);
        let free = !claimed.contains(&full_name)
            && existing.is_none_or(|v| v.description == title || v.description.is_empty());
        if free {
            claimed.insert(full_name);
            return match existing {
                Some(vault) => Ok(vault.clone()),
                None => backend.create_vault_without_category(&candidate, Some(parent.id), title),
            };
        }
        candidate = format!("{segment}_{n}");
        n += 1;
    }
}

/// A `snake_case` folder name for a channel or playlist title.
fn folder_segment(title: &str, fallback: &str) -> String {
    let Ok(clean) = sanitize_vault_folder_name(title) else {
        // A title in another alphabet leaves no letter behind.
        return fallback.to_string();
    };
    let short: String = clean.chars().take(MAX_FOLDER_NAME_LEN).collect();
    let short = short.trim_end_matches('_');
    // The library keeps those two names for the media of a folder.
    if matches!(short, "video" | "audio") {
        format!("{short}_{fallback}")
    } else {
        short.to_string()
    }
}

/// The name of a clip made from the title of a video. It has no dot, because the files of a download
/// are found by the `<name>.` prefix, and no `%` or `$`, which `yt-dlp` expands in its output path.
fn clip_name(title: &str, id: &str) -> String {
    let stem = media::import_stem(Some(title), Path::new(id)).replace(['.', '%', '$'], "_");
    let short: String = stem.chars().take(MAX_CLIP_NAME_LEN).collect();
    validate_asset_name(&short).unwrap_or_else(|_| format!("clip_{id}"))
}

/// Decides what happens to every video before any download starts.
fn plan(
    backend: &DesktopBackend,
    job: &Job,
    playlists: Vec<Listed>,
    folders: Vec<Folder>,
) -> Result<(), String> {
    // Clips of this format whose file is there, by the video they came from.
    let mut library: HashMap<String, Vec<MediaAsset>> = HashMap::new();
    for asset in backend.load_snapshot()?.assets {
        if asset.format == job.format.extension()
            && let Some(id) = media::youtube_video_id(&asset.source_url)
            && Path::new(&asset.file_path).is_file()
        {
            library.entry(id).or_default().push(asset);
        }
    }

    let mut tasks: Vec<Task> = Vec::new();
    let mut downloads: HashMap<String, usize> = HashMap::new();
    let mut placed: HashSet<(i64, String)> = HashSet::new();
    for (playlist, folder) in playlists.into_iter().zip(folders) {
        for video in playlist.content.videos {
            let existing = library.get(&video.id);
            let already_there = !placed.insert((folder.vault_id, video.id.clone()))
                || existing
                    .is_some_and(|clips| clips.iter().any(|clip| clip.vault_id == folder.vault_id));
            if already_there {
                job.skip(folder.playlist);
            } else if let Some(&index) = downloads.get(&video.id) {
                if let Source::Site { copies } = &mut tasks[index].source {
                    copies.push(folder.clone());
                }
            } else if let Some(clip) = existing.and_then(|clips| clips.first()) {
                tasks.push(Task {
                    video,
                    folder: folder.clone(),
                    source: Source::Library(Box::new(clip.clone())),
                    refusals: 0,
                });
            } else if let Some(reason) = cannot_download(&video) {
                job.record(folder.playlist, &video, Outcome::Failed(reason));
            } else {
                downloads.insert(video.id.clone(), tasks.len());
                tasks.push(Task {
                    video,
                    folder: folder.clone(),
                    source: Source::Site { copies: Vec::new() },
                    refusals: 0,
                });
            }
        }
    }
    job.update(|progress| {
        if !progress.cancel {
            progress.queue = tasks.into();
        }
    });
    Ok(())
}

fn cannot_download(video: &ListedVideo) -> Option<String> {
    if video.is_live {
        Some(
            "Transmissão ao vivo ou agendada: tente de novo quando a gravação estiver disponível."
                .into(),
        )
    } else if video.duration_secs > MAX_DURATION_SECS {
        Some("O vídeo passa do limite de 2 horas do DoClip.".into())
    } else {
        None
    }
}

fn work(context: &Context, job: &Job) {
    while let Some((task, epoch)) = job.next_task() {
        let _slot = Slot(job);
        match &task.source {
            Source::Library(clip) => copy_to(context, job, clip, &task.video, &task.folder),
            Source::Site { copies } => match download(context, job, &task.video, &task.folder) {
                Ok(clip) => {
                    job.update(|progress| progress.throttle.succeeded());
                    job.record(
                        task.folder.playlist,
                        &task.video,
                        Outcome::Downloaded(clip.size_bytes),
                    );
                    for folder in copies {
                        copy_to(context, job, &clip, &task.video, folder);
                    }
                }
                Err(failure) if failure.throttled && task.refusals < MAX_THROTTLE_RETRIES => {
                    job.retry(task, epoch, context.pause);
                }
                Err(failure) => {
                    if failure.throttled {
                        job.update(|progress| {
                            progress
                                .throttle
                                .refused(epoch, context.pause, Instant::now());
                        });
                    } else {
                        report_to_telemetry(context, job, &task.video, &failure.message);
                    }
                    for folder in std::iter::once(&task.folder).chain(copies) {
                        job.record(
                            folder.playlist,
                            &task.video,
                            Outcome::Failed(failure.message.clone()),
                        );
                    }
                }
            },
        }
    }
}

fn report_to_telemetry(context: &Context, job: &Job, video: &ListedVideo, message: &str) {
    let _ = telemetry::watch_media::<()>(
        "download",
        &context.tools,
        &[&video.title, &clip_name(&video.title, &video.id)],
        &[
            (
                "platform",
                MediaPlatform::detect_from_url(&video.url)
                    .unwrap_or(MediaPlatform::WebPage)
                    .as_str(),
            ),
            ("format", job.format.extension()),
        ],
        Err(message.to_string()),
    );
}

/// Runs `write` with a clip name no other worker holds. The lock covers only the choice.
fn with_free_name<T>(
    context: &Context,
    job: &Job,
    wanted: &str,
    dir: &Path,
    write: impl FnOnce(&str) -> Result<T, DownloadFailure>,
) -> Result<T, DownloadFailure> {
    let name = {
        let mut reserved = job.reserved.lock().unwrap_or_else(PoisonError::into_inner);
        let name = context.backend.first_free_asset_name(
            wanted,
            dir,
            job.format.extension(),
            &reserved,
        )?;
        reserved.insert(name.to_ascii_lowercase());
        name
    };
    job.update(|progress| progress.current.push(name.clone()));
    let result = write(&name);
    job.update(|progress| progress.current.retain(|current| *current != name));
    job.reserved
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&name.to_ascii_lowercase());
    result
}

fn download(
    context: &Context,
    job: &Job,
    video: &ListedVideo,
    folder: &Folder,
) -> Result<MediaAsset, DownloadFailure> {
    let dir = vault_media_subdir(&folder.path, job.format.extension());
    let wanted = clip_name(&video.title, &video.id);
    with_free_name(context, job, &wanted, &dir, |name| {
        let platform =
            MediaPlatform::detect_from_url(&video.url).unwrap_or(MediaPlatform::WebPage);
        let request = DownloadRequest {
            platform,
            url: video.url.clone(),
            custom_name: name.to_string(),
            format: job.format,
            output_dir: folder.path.clone(),
            thumb_dir: context.backend.thumb_dir().to_path_buf(),
            max_height: None,
            subtitle_lang: None,
            subtitle_format: None,
            subtitle_auto: false,
            subtitles_only: false,
            extra: media::DownloadExtraOptions::default(),
        };
        // The listing already said what a metadata request would.
        let probe = RemoteProbe {
            title: video.title.clone(),
            duration_secs: video.duration_secs,
            width: 0,
            height: 0,
            thumbnail_url: String::new(),
            uploader: context.owner.clone(),
            local_thumbnail: None,
            available_qualities: Vec::new(),
            subtitles: Vec::new(),
        };
        let processed =
            media::try_download_from_platform(&context.tools, &request, Some(probe), |_| {})?;
        Ok(save(context, &processed, folder, &video.url)?)
    })
}

fn save(
    context: &Context,
    processed: &ProcessedMedia,
    folder: &Folder,
    url: &str,
) -> Result<MediaAsset, String> {
    let platform = MediaPlatform::detect_from_url(url).unwrap_or(MediaPlatform::WebPage);
    let id = context.backend.save_output(
        processed,
        folder.vault_id,
        context.category_id,
        platform.as_str(),
        url.to_string(),
    )?;
    context.backend.find_asset(id)
}

fn copy_to(context: &Context, job: &Job, clip: &MediaAsset, video: &ListedVideo, folder: &Folder) {
    let ext = job.format.extension();
    let dir = vault_media_subdir(&folder.path, ext);
    let wanted = clip_name(&clip.title, &video.id);
    let copied = with_free_name(context, job, &wanted, &dir, |name| {
        let path = media::copy_clip(Path::new(&clip.file_path), &dir, name, ext)?;
        let processed = ProcessedMedia {
            title: name.to_string(),
            file_name: format!("{name}.{ext}"),
            file_path: path,
            format: job.format,
            duration_secs: clip.duration_secs,
            width: clip.width,
            height: clip.height,
            size_bytes: clip.size_bytes,
            thumbnail_path: copy_poster(context, &clip.thumbnail_path),
            compressed: clip.compressed,
            subtitles: Vec::new(),
        };
        Ok(save(context, &processed, folder, &video.url)?)
    });
    let outcome = match copied {
        Ok(copy) => Outcome::Copied(copy.size_bytes),
        Err(failure) => Outcome::Failed(failure.message),
    };
    job.record(folder.playlist, video, outcome);
}

/// Each clip owns its poster, which is deleted with it.
fn copy_poster(context: &Context, poster: &str) -> PathBuf {
    if poster.is_empty() {
        return PathBuf::new();
    }
    let copy = media::new_poster_path(context.backend.thumb_dir());
    match std::fs::copy(poster, &copy) {
        Ok(_) => copy,
        Err(_) => PathBuf::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusals_of_the_same_moment_halve_the_limit_once() {
        let mut throttle = Throttle::new(16);
        let now = Instant::now();
        let pause = Duration::from_secs(30);

        for _ in 0..16 {
            throttle.refused(0, pause, now);
        }
        assert_eq!(throttle.limit, 8);
        assert_eq!(throttle.pause_left(now), Some(pause));
        assert_eq!(throttle.pause_left(now + pause), None);

        for epoch in 1..6 {
            throttle.refused(epoch, pause, now);
        }
        assert_eq!(throttle.limit, 1);
    }

    #[test]
    fn the_limit_grows_by_one_after_twenty_successes() {
        let mut throttle = Throttle::new(4);
        throttle.refused(0, Duration::ZERO, Instant::now());
        assert_eq!(throttle.limit, 2);

        for _ in 0..19 {
            throttle.succeeded();
        }
        assert_eq!(throttle.limit, 2);
        throttle.succeeded();
        assert_eq!(throttle.limit, 3);
        for _ in 0..100 {
            throttle.succeeded();
        }
        assert_eq!(throttle.limit, 4);
    }

    #[test]
    fn titles_become_names_the_library_and_the_downloader_accept() {
        assert_eq!(
            folder_segment("Two Steps From Hell", "x"),
            "two_steps_from_hell"
        );
        assert_eq!(folder_segment("Audio", "playlist"), "audio_playlist");
        assert_eq!(folder_segment("日本", "playlist"), "playlist");
        assert_eq!(folder_segment(&"ab ".repeat(40), "x").len(), 59);

        assert_eq!(
            clip_name("Mr. Blue Sky 100% $HOME", "abc"),
            "Mr__Blue_Sky_100___HOME"
        );
        assert_eq!(clip_name("Sun", "abc"), "clip_Sun");
        assert_eq!(clip_name(&"a".repeat(300), "abc").len(), MAX_CLIP_NAME_LEN);
    }

    #[test]
    fn a_job_above_the_limit_is_refused() {
        assert!(ensure_job_size(MAX_JOB_VIDEOS).is_ok());
        let err = ensure_job_size(MAX_JOB_VIDEOS + 1).expect_err("too many");
        assert!(err.contains("fewer playlists"), "{err}");
    }
}
