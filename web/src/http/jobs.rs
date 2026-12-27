//! Work that outlives its request: the progress of downloads, and what must not run twice at once.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::domain::{MediaAsset, SubtitleFile, SubtitleFormat};

/// How long the browser can still ask for the result of a finished download.
const KEEP_FINISHED: Duration = Duration::from_secs(10 * 60);

/// Companion subtitle metadata safe to expose to the browser (omits local host paths).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublicSubtitleFile {
    pub file_name: String,
    pub lang: String,
    pub format: SubtitleFormat,
    pub size_bytes: u64,
}

impl From<&SubtitleFile> for PublicSubtitleFile {
    fn from(sub: &SubtitleFile) -> Self {
        Self {
            file_name: sub.file_name.clone(),
            lang: sub.lang.clone(),
            format: sub.format,
            size_bytes: sub.size_bytes,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Stage {
    Downloading,
    Done,
    Error,
    Cancelled,
}

/// Terminal state of a background download job.
#[derive(Debug, Clone)]
pub enum DownloadOutcome {
    Completed {
        asset: Option<Box<MediaAsset>>,
        subtitles: Vec<PublicSubtitleFile>,
    },
    Cancelled,
    Failed(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadJob {
    job_id: String,
    stage: Stage,
    percent: f32,
    asset: Option<MediaAsset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    subtitles: Vec<PublicSubtitleFile>,
    error: Option<String>,
    #[serde(skip)]
    cancel_flag: Arc<AtomicBool>,
    #[serde(skip)]
    finished_at: Option<Instant>,
}

type Downloads = HashMap<String, DownloadJob>;

fn downloads() -> MutexGuard<'static, Downloads> {
    static DOWNLOADS: LazyLock<Mutex<Downloads>> = LazyLock::new(Mutex::default);
    DOWNLOADS
        .lock()
        .expect("nothing panics while holding the downloads")
}

fn drop_expired(jobs: &mut Downloads, now: Instant) {
    jobs.retain(|_, job| {
        job.finished_at
            .is_none_or(|finished| now.saturating_duration_since(finished) < KEEP_FINISHED)
    });
}

/// Registers a download and returns the ID the browser polls along with its cancellation flag.
pub fn start_download() -> (String, Arc<AtomicBool>) {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let job_id = format!("dl-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let mut jobs = downloads();
    drop_expired(&mut jobs, Instant::now());
    jobs.insert(
        job_id.clone(),
        DownloadJob {
            job_id: job_id.clone(),
            stage: Stage::Downloading,
            percent: 0.0,
            asset: None,
            subtitles: Vec::new(),
            error: None,
            cancel_flag: Arc::clone(&cancel_flag),
            finished_at: None,
        },
    );
    (job_id, cancel_flag)
}

pub fn set_download_progress(job_id: &str, percent: f32) {
    if let Some(job) = downloads().get_mut(job_id)
        && job.stage == Stage::Downloading
    {
        job.percent = percent;
    }
}

/// Requests cancellation of an active download job. Returns `true` when the job was running or
/// already cancelled, and `false` when unknown or already finished.
pub fn cancel_job(job_id: &str) -> bool {
    let mut jobs = downloads();
    drop_expired(&mut jobs, Instant::now());
    let Some(job) = jobs.get_mut(job_id) else {
        return false;
    };
    match job.stage {
        Stage::Downloading => {
            job.cancel_flag.store(true, Ordering::Relaxed);
            job.stage = Stage::Cancelled;
            job.error = None;
            job.asset = None;
            job.finished_at = Some(Instant::now());
            true
        }
        Stage::Cancelled => {
            job.cancel_flag.store(true, Ordering::Relaxed);
            true
        }
        Stage::Done | Stage::Error => false,
    }
}

/// Whether `job_id` has been cancelled.
#[must_use]
pub fn is_cancelled(job_id: &str) -> bool {
    downloads()
        .get(job_id)
        .is_some_and(|job| job.stage == Stage::Cancelled || job.cancel_flag.load(Ordering::Relaxed))
}

pub fn finish_download(job_id: &str, outcome: DownloadOutcome) {
    if let Some(job) = downloads().get_mut(job_id) {
        if job.stage == Stage::Cancelled || job.cancel_flag.load(Ordering::Relaxed) {
            job.stage = Stage::Cancelled;
            job.error = None;
            job.asset = None;
            job.finished_at.get_or_insert_with(Instant::now);
            return;
        }
        job.finished_at = Some(Instant::now());
        match outcome {
            DownloadOutcome::Completed { asset, subtitles } => {
                job.stage = Stage::Done;
                job.percent = 100.0;
                job.asset = asset.map(|a| *a);
                job.subtitles = subtitles;
            }
            DownloadOutcome::Cancelled => {
                job.stage = Stage::Cancelled;
                job.error = None;
                job.asset = None;
            }
            DownloadOutcome::Failed(message) => {
                job.stage = Stage::Error;
                job.error = Some(message);
            }
        }
    }
}

pub fn find_download(job_id: &str) -> Option<DownloadJob> {
    let mut jobs = downloads();
    drop_expired(&mut jobs, Instant::now());
    jobs.get(job_id).cloned()
}

fn running() -> MutexGuard<'static, HashSet<String>> {
    static RUNNING: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);
    RUNNING
        .lock()
        .expect("nothing panics while holding the running work")
}

/// Holds a piece of work as running until it is dropped.
#[derive(Debug)]
#[must_use]
pub struct Exclusive {
    key: String,
}

impl Exclusive {
    /// `None` when work with the same key is already running.
    pub fn start(key: String) -> Option<Self> {
        // Not `then_some`: it would build and drop a refused `Self`, which releases the key.
        running().insert(key.clone()).then(|| Self { key })
    }
}

impl Drop for Exclusive {
    fn drop(&mut self) {
        running().remove(&self.key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_download_expires_and_a_running_one_does_not() {
        let (running, _) = start_download();
        let (finished, _) = start_download();
        finish_download(&finished, DownloadOutcome::Failed("refused".into()));
        let mut jobs = downloads().clone();
        jobs.retain(|id, _| *id == running || *id == finished);

        drop_expired(&mut jobs, Instant::now());
        assert_eq!(jobs.len(), 2);
        drop_expired(&mut jobs, Instant::now() + KEEP_FINISHED);
        assert!(jobs.contains_key(&running));
        assert!(!jobs.contains_key(&finished));
    }

    #[test]
    fn a_download_keeps_the_shape_the_browser_reads() {
        let (id, _) = start_download();
        set_download_progress(&id, 42.0);
        let job = serde_json::to_value(find_download(&id)).expect("serialize");
        assert_eq!(
            job,
            serde_json::json!({
                "job_id": id, "stage": "downloading", "percent": 42.0, "asset": null, "error": null
            })
        );
    }

    #[test]
    fn cancelling_a_running_download_sets_flag_and_blocks_later_error_override() {
        let (id, flag) = start_download();
        assert!(!flag.load(Ordering::Relaxed));
        assert!(!is_cancelled(&id));
        assert!(cancel_job(&id));
        assert!(flag.load(Ordering::Relaxed));
        assert!(is_cancelled(&id));

        // Progress updates and late worker failures must not clobber the cancelled state.
        set_download_progress(&id, 88.0);
        finish_download(&id, DownloadOutcome::Failed("killed by signal".into()));
        let job = serde_json::to_value(find_download(&id)).expect("serialize");
        assert_eq!(job["stage"], "cancelled");
        assert!(job["error"].is_null());
        assert!(job["asset"].is_null());
    }

    #[test]
    fn subtitles_only_completion_serializes_without_asset_or_local_paths() {
        let (id, _) = start_download();
        let sub = SubtitleFile {
            file_name: "clip.en.vtt".into(),
            file_path: "C:/secret/exports/clips/video/clip.en.vtt".into(),
            lang: "en".into(),
            format: SubtitleFormat::Vtt,
            size_bytes: 128,
        };
        finish_download(
            &id,
            DownloadOutcome::Completed {
                asset: None,
                subtitles: vec![PublicSubtitleFile::from(&sub)],
            },
        );
        let job = serde_json::to_value(find_download(&id)).expect("serialize");
        assert_eq!(job["stage"], "done");
        assert!(job["asset"].is_null());
        assert_eq!(job["subtitles"][0]["file_name"], "clip.en.vtt");
        assert_eq!(job["subtitles"][0]["lang"], "en");
        assert_eq!(job["subtitles"][0]["format"], "vtt");
        assert!(job["subtitles"][0].get("file_path").is_none());
    }

    #[test]
    fn work_can_start_again_only_after_it_ends() {
        let key = || "jobs test".to_string();
        let first = Exclusive::start(key()).expect("nothing is running");
        assert!(Exclusive::start(key()).is_none());
        drop(first);
        assert!(Exclusive::start(key()).is_some());
    }
}
