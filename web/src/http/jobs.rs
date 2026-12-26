//! Work that outlives its request: the progress of downloads, and what must not run twice at once.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::domain::MediaAsset;

/// How long the browser can still ask for the result of a finished download.
const KEEP_FINISHED: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Stage {
    Downloading,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadJob {
    job_id: String,
    stage: Stage,
    percent: f32,
    asset: Option<MediaAsset>,
    error: Option<String>,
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

/// Registers a download and returns the ID the browser polls.
pub fn start_download() -> String {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let job_id = format!("dl-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let mut jobs = downloads();
    drop_expired(&mut jobs, Instant::now());
    jobs.insert(
        job_id.clone(),
        DownloadJob {
            job_id: job_id.clone(),
            stage: Stage::Downloading,
            percent: 0.0,
            asset: None,
            error: None,
            finished_at: None,
        },
    );
    job_id
}

pub fn set_download_progress(job_id: &str, percent: f32) {
    if let Some(job) = downloads().get_mut(job_id) {
        job.percent = percent;
    }
}

pub fn finish_download(job_id: &str, result: Result<Option<MediaAsset>, String>) {
    if let Some(job) = downloads().get_mut(job_id) {
        job.finished_at = Some(Instant::now());
        match result {
            Ok(asset) => {
                job.stage = Stage::Done;
                job.percent = 100.0;
                job.asset = asset;
            }
            Err(message) => {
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
        let running = start_download();
        let finished = start_download();
        finish_download(&finished, Err("refused".into()));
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
        let id = start_download();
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
    fn work_can_start_again_only_after_it_ends() {
        let key = || "jobs test".to_string();
        let first = Exclusive::start(key()).expect("nothing is running");
        assert!(Exclusive::start(key()).is_none());
        drop(first);
        assert!(Exclusive::start(key()).is_some());
    }
}
