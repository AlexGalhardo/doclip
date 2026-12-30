//! Playlist and channel downloads through the real job, library and MCP code, with a stand-in for
//! `yt-dlp` and FFmpeg: no network and no real media.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use app::domain::{DownloadFormat, MAX_CATEGORIES, MediaAsset, VaultFolder};
use app::services::backend::DesktopBackend;
use app::services::mcp::handle_jsonrpc_request;
use app::services::playlist_jobs::{self, JobRequest, JobState, JobStatus};
use serde_json::{Value, json};

/// Compiled once per run.
fn fake_tool() -> &'static Path {
    static TOOL: OnceLock<PathBuf> = OnceLock::new();
    TOOL.get_or_init(|| {
        let exe = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "fake_media_tool_{}{}",
            std::process::id(),
            std::env::consts::EXE_SUFFIX
        ));
        let status = Command::new("rustc")
            .args(["--edition", "2024", "-C", "debuginfo=0", "-o"])
            .arg(&exe)
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/support/fake_media_tool.rs"
            ))
            .status()
            .expect("run rustc");
        assert!(status.success(), "the stand-in tool did not compile");
        exe
    })
}

/// A library of its own and a site that answers what each test writes down.
struct Site {
    backend: DesktopBackend,
    tools: PathBuf,
    tmp: tempfile::TempDir,
}

impl Site {
    fn new() -> Self {
        // Beside the stand-in, so that it can be hard linked: a copy just written may still be
        // open in a child of another test, and Linux then refuses to run it.
        let tmp = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
        let tools = tmp.path().join("tools");
        std::fs::create_dir(&tools).expect("tools dir");
        for name in ["yt-dlp", "ffprobe", "ffmpeg"] {
            let link = tools.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            std::fs::hard_link(fake_tool(), link).expect("link the stand-in");
        }
        let backend =
            DesktopBackend::boot(tmp.path().join("library.sqlite")).expect("boot backend");
        let mut prefs = backend.load_prefs().expect("prefs");
        let tool = |name: &str| {
            tools
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
                .to_string_lossy()
                .into_owned()
        };
        prefs.yt_dlp_path = tool("yt-dlp");
        prefs.ffprobe_path = tool("ffprobe");
        prefs.ffmpeg_path = tool("ffmpeg");
        prefs.error_reports = false;
        backend.save_prefs(&prefs).expect("save prefs");
        Self {
            backend,
            tools,
            tmp,
        }
    }

    fn listing(&self, url: &str, listing: &Value) {
        let key: String = url.chars().filter(char::is_ascii_alphanumeric).collect();
        std::fs::write(self.tools.join(format!("{key}.json")), listing.to_string())
            .expect("write listing");
    }

    /// Publishes a playlist of `(id, title)` videos and returns its address.
    fn playlist(&self, id: &str, title: &str, videos: &[(&str, &str)]) -> String {
        let url = format!("https://www.youtube.com/playlist?list={id}");
        let entries: Vec<Value> = videos
            .iter()
            .map(|(video, name)| {
                json!({
                    "ie_key": "Youtube",
                    "id": video,
                    "title": name,
                    "duration": 180,
                    "url": format!("https://www.youtube.com/watch?v={video}"),
                })
            })
            .collect();
        self.listing(
            &url,
            &json!({ "title": title, "channel": "The Channel", "entries": entries }),
        );
        url
    }

    /// Publishes the playlists page of a channel and returns its address.
    fn channel(&self, playlists: &[(&str, &str)]) -> String {
        let url = "https://www.youtube.com/@channel/playlists".to_string();
        let entries: Vec<Value> = playlists
            .iter()
            .map(|(title, address)| json!({ "ie_key": "YoutubeTab", "title": title, "url": address }))
            .collect();
        self.listing(
            &url,
            &json!({ "title": "The Channel - Playlists", "channel": "The Channel", "entries": entries }),
        );
        url
    }

    /// How the download of one video goes: `fail`, `throttle <times>` or `slow <ms>`.
    fn script(&self, video: &str, script: &str) {
        std::fs::write(self.tools.join(format!("{video}.script")), script).expect("write script");
    }

    fn log(&self, name: &str) -> Vec<String> {
        std::fs::read_to_string(self.tools.join(name))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    fn downloads_of(&self, video: &str) -> usize {
        let address = format!("watch?v={video}");
        self.log("downloads.log")
            .iter()
            .filter(|call| call.ends_with(&address))
            .count()
    }

    fn start(&self, request: JobRequest) -> u64 {
        playlist_jobs::start(&self.backend, request)
            .expect("start the job")
            .job_id
    }

    fn finish(&self, job_id: u64) -> JobStatus {
        let status = self
            .backend
            .playlist_jobs()
            .status(Some(job_id), Duration::from_secs(120))
            .expect("job status");
        assert!(status.state.is_over(), "{status:?}");
        status
    }

    fn run(&self, url: &str) -> JobStatus {
        self.finish(self.start(request(url)))
    }

    fn clips(&self) -> Vec<MediaAsset> {
        self.backend.load_snapshot().expect("snapshot").assets
    }

    fn folders(&self) -> Vec<VaultFolder> {
        let mut folders = self.backend.load_snapshot().expect("snapshot").vaults;
        folders.retain(|folder| folder.name.starts_with("the_channel"));
        folders.sort_by(|a, b| a.name.cmp(&b.name));
        folders
    }

    fn clips_of(&self, folder: &str) -> Vec<String> {
        let mut titles: Vec<String> = self
            .clips()
            .into_iter()
            .filter(|clip| clip.vault_name == folder)
            .map(|clip| clip.title)
            .collect();
        titles.sort();
        titles
    }

    fn category_count(&self) -> usize {
        self.backend
            .load_snapshot()
            .expect("snapshot")
            .categories
            .len()
    }

    /// Every file of the exports folder.
    fn files(&self) -> Vec<PathBuf> {
        fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, files);
                } else {
                    files.push(path);
                }
            }
        }
        let mut files = Vec::new();
        walk(&self.tmp.path().join("exports"), &mut files);
        files.sort();
        files
    }

    /// Every file is a clip of the library and every clip has its file.
    fn assert_no_half_files(&self) {
        let mut registered: Vec<PathBuf> = self
            .clips()
            .iter()
            .map(|clip| PathBuf::from(&clip.file_path))
            .collect();
        registered.sort();
        assert_eq!(self.files(), registered);
    }
}

fn request(url: &str) -> JobRequest {
    JobRequest {
        url: url.to_string(),
        format: DownloadFormat::Mp3,
        parent_name: None,
        category_id: None,
        parallel: None,
        items: None,
        throttle_pause: Duration::from_millis(50),
    }
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
}

fn call(backend: &DesktopBackend, tool: &str, arguments: Value) -> Result<Value, String> {
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    });
    let result = handle_jsonrpc_request(backend, &request).expect("response")["result"].clone();
    let text = result["content"][0]["text"].as_str().expect("text");
    if result["isError"] == true {
        return Err(text.to_string());
    }
    Ok(serde_json::from_str(text).expect("tool payload is JSON"))
}

#[test]
fn a_channel_becomes_one_folder_with_a_folder_per_playlist() {
    let site = Site::new();
    let first = site.playlist(
        "PL1",
        "First Album",
        &[("aaa", "Heart of Courage"), ("bbb", "Victory")],
    );
    let second = site.playlist(
        "PL2",
        "Second Album",
        &[("bbb", "Victory"), ("ccc", "Protectors")],
    );
    let channel = site.channel(&[("First Album", &first), ("Second Album", &second)]);
    let categories_before = site.category_count();

    let status = site.run(&channel);

    assert_eq!(status.state, JobState::Finished, "{status:?}");
    assert_eq!(status.parent_folder, "the_channel");
    let videos = status.videos;
    assert_eq!(
        (
            videos.total,
            videos.done,
            videos.copied,
            videos.skipped,
            videos.failed
        ),
        (4, 3, 1, 0, 0),
        "{status:?}"
    );
    assert_eq!((status.playlists.total, status.playlists.done), (2, 2));
    let names: Vec<String> = site.folders().into_iter().map(|f| f.name).collect();
    assert_eq!(
        names,
        [
            "the_channel",
            "the_channel/first_album",
            "the_channel/second_album"
        ]
    );
    assert_eq!(site.folders()[1].description, "First Album");
    // `bbb` is in both playlists: downloaded once, and the copy got the next free name.
    assert_eq!(site.downloads_of("bbb"), 1);
    let mut victories: Vec<String> = site
        .clips()
        .into_iter()
        .map(|clip| clip.title)
        .filter(|title| title.starts_with("Victory"))
        .collect();
    victories.sort();
    assert_eq!(victories, ["Victory", "Victory_2"]);
    site.assert_no_half_files();

    // Playlists never auto-create categories; clips stay uncategorized unless requested.
    assert_eq!(site.category_count(), categories_before);
    assert!(
        site.clips()
            .iter()
            .all(|clip| clip.category_id.is_none() && clip.compressed),
        "{:?}",
        site.clips()
    );
    // MP3 is encoded once, by the downloader.
    assert!(
        site.log("downloads.log")
            .iter()
            .all(|call| call.contains("--audio-quality\t5")),
        "{:?}",
        site.log("downloads.log")
    );
    assert_eq!(site.log("ffmpeg.log"), Vec::<String>::new());

    // The same request again finds everything there.
    let folders = site.folders().len();
    let again = site.run(&channel);
    assert_eq!(
        (again.videos.skipped, again.videos.done, again.videos.copied),
        (4, 0, 0),
        "{again:?}"
    );
    assert_eq!(site.log("downloads.log").len(), 3);
    assert_eq!(site.folders().len(), folders);
    assert_eq!(site.clips().len(), 4);

    // Opening the library again does not auto-create any categories for playlists.
    let reopened =
        DesktopBackend::boot(site.tmp.path().join("library.sqlite")).expect("reopen the library");
    let categories = reopened.load_snapshot().expect("snapshot").categories;
    assert_eq!(categories.len(), categories_before, "{categories:?}");
}

#[test]
fn a_video_of_another_folder_is_copied_instead_of_downloaded() {
    let site = Site::new();
    let first = site.playlist("PL1", "First Album", &[("aaa", "Heart of Courage")]);
    let second = site.playlist("PL2", "Second Album", &[("aaa", "Heart of Courage")]);
    site.run(&first);

    let status = site.run(&second);

    assert_eq!(
        (status.videos.copied, status.videos.done),
        (1, 0),
        "{status:?}"
    );
    assert_eq!(site.downloads_of("aaa"), 1);
    assert_eq!(
        site.clips_of("the_channel/second_album"),
        ["Heart_of_Courage_2"]
    );
    site.assert_no_half_files();
}

#[test]
fn videos_with_the_same_title_downloaded_together_get_their_own_names() {
    let site = Site::new();
    let videos: Vec<(String, String)> = (0..40)
        .map(|n| (format!("id{n:02}"), "Intro".to_string()))
        .collect();
    let videos: Vec<(&str, &str)> = videos
        .iter()
        .map(|(id, title)| (id.as_str(), title.as_str()))
        .collect();
    let playlist = site.playlist("PL1", "Intros", &videos);

    let status = site.run(&playlist);

    assert_eq!(status.workers, cores());
    assert_eq!(
        (status.videos.done, status.videos.failed),
        (40, 0),
        "{status:?}"
    );
    let mut names: Vec<String> = site.clips().into_iter().map(|clip| clip.title).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 40);
    site.assert_no_half_files();
}

#[test]
fn a_failing_video_does_not_stop_the_job() {
    let site = Site::new();
    let playlist = site.playlist(
        "PL1",
        "Album",
        &[
            ("aaa", "Heart of Courage"),
            ("bad", "Broken"),
            ("ccc", "Protectors"),
        ],
    );
    site.script("bad", "fail");

    let status = site.run(&playlist);

    assert_eq!(status.state, JobState::Finished);
    assert_eq!(
        (status.videos.done, status.videos.failed),
        (2, 1),
        "{status:?}"
    );
    let [failure] = status.failures.as_slice() else {
        panic!("one failure: {status:?}");
    };
    assert_eq!(failure.title, "Broken");
    assert_eq!(failure.url, "https://www.youtube.com/watch?v=bad");
    assert!(
        failure.reason.contains("no longer available"),
        "{failure:?}"
    );
    site.assert_no_half_files();
}

#[test]
fn a_refusal_for_too_many_requests_is_retried_with_fewer_downloads_at_once() {
    let site = Site::new();
    let playlist = site.playlist(
        "PL1",
        "Album",
        &[("aaa", "Heart of Courage"), ("bbb", "Victory")],
    );
    site.script("aaa", "throttle 1");

    let status = site.run(&playlist);

    assert_eq!(
        (status.videos.done, status.videos.failed),
        (2, 0),
        "{status:?}"
    );
    assert_eq!(site.downloads_of("aaa"), 2);
    assert_eq!(status.active_limit, (status.workers / 2).max(1));

    // A site that never stops refusing: the first try and three more, then the video is given up.
    let other = site.playlist("PL2", "Other", &[("ccc", "Protectors")]);
    site.script("ccc", "throttle 99");
    let status = site.run(&other);
    assert_eq!(
        (status.state, status.videos.failed),
        (JobState::Finished, 1)
    );
    assert_eq!(site.downloads_of("ccc"), 4);
}

#[test]
fn cancelling_lets_the_downloads_in_progress_finish() {
    let site = Site::new();
    let videos = [
        ("aaa", "First one"),
        ("bbb", "Second one"),
        ("ccc", "Third one"),
    ];
    let playlist = site.playlist("PL1", "Album", &videos);
    for (id, _) in videos {
        site.script(id, "slow 700");
    }
    let job_id = site.start(JobRequest {
        parallel: Some(1),
        ..request(&playlist)
    });
    let refused =
        playlist_jobs::start(&site.backend, request(&playlist)).expect_err("one at a time");
    assert!(refused.contains(&format!("#{job_id}")), "{refused}");
    let jobs = site.backend.playlist_jobs();
    let deadline = Instant::now() + Duration::from_secs(60);
    while jobs
        .status(Some(job_id), Duration::ZERO)
        .expect("status")
        .current
        .is_empty()
    {
        assert!(Instant::now() < deadline, "no download started");
        std::thread::sleep(Duration::from_millis(20));
    }

    let asked = jobs.cancel(Some(job_id)).expect("cancel");
    assert_eq!(asked.state, JobState::Cancelling);
    let status = site.finish(job_id);

    assert_eq!(status.state, JobState::Cancelled);
    assert_eq!(
        (status.videos.total, status.videos.done),
        (3, 1),
        "{status:?}"
    );
    site.assert_no_half_files();

    // The same request later brings what is missing.
    let again = site.run(&playlist);
    assert_eq!(
        (again.videos.skipped, again.videos.done),
        (1, 2),
        "{again:?}"
    );
}

#[test]
fn a_full_library_of_categories_does_not_stop_the_job() {
    let site = Site::new();
    for n in site.category_count()..MAX_CATEGORIES {
        site.backend
            .create_category(&format!("filler {n}"))
            .expect("fill the categories");
    }
    let playlist = site.playlist("PL1", "Album", &[("aaa", "Heart of Courage")]);

    let status = site.run(&playlist);

    assert_eq!(status.videos.done, 1, "{status:?}");
    assert_eq!(site.category_count(), MAX_CATEGORIES);
    assert_eq!(site.clips()[0].category_id, None);
}

#[test]
fn an_mp3_served_by_the_site_above_the_download_quality_is_compressed() {
    let site = Site::new();
    // A few bytes over a millionth of a second is far above 200 kbit/s.
    std::fs::write(site.tools.join("duration"), "0.000001").expect("write duration");
    let playlist = site.playlist("PL1", "Album", &[("aaa", "Heart of Courage")]);

    let status = site.run(&playlist);

    assert_eq!(status.videos.done, 1, "{status:?}");
    assert_eq!(site.log("ffmpeg.log").len(), 1);
    assert!(site.clips()[0].compressed);
    assert_eq!(site.clips()[0].size_bytes, 1);
    site.assert_no_half_files();
}

#[test]
fn an_assistant_lists_downloads_follows_and_cancels_through_the_tools() {
    let site = Site::new();
    let album = site.playlist("PL1", "Album", &[("aaa", "Heart of Courage")]);
    let channel = site.channel(&[("Album", &album)]);
    let backend = &site.backend;

    let listed = call(backend, "list_playlist", json!({ "url": channel })).expect("list");
    assert_eq!(listed["kind"], "playlists");
    assert_eq!(listed["owner"], "The Channel");
    assert_eq!(listed["count"], 1);
    assert_eq!(listed["items"][0]["url"], album);
    let listed = call(backend, "list_playlist", json!({ "url": album })).expect("list");
    assert_eq!(listed["kind"], "playlist");
    assert_eq!(listed["items"][0]["id"], "aaa");

    let started = call(
        backend,
        "download_playlist",
        json!({ "url": channel, "parent_name": "My Music", "parallel": 999 }),
    )
    .expect("download");
    assert_eq!(started["parent_folder"], "my_music");
    assert_eq!(started["workers"], cores());

    let job_id = &started["job_id"];
    let status = call(
        backend,
        "get_download_job",
        json!({ "job_id": job_id, "wait_secs": 50 }),
    )
    .expect("status");
    assert_eq!(status["state"], "finished", "{status}");
    assert_eq!(status["videos"]["done"], 1);
    assert_eq!(status["format"], "mp3");

    let cancelled = call(backend, "cancel_download_job", json!({})).expect("cancel");
    assert_eq!(cancelled["state"], "finished");

    for (tool, argument) in [
        ("list_playlist", json!({ "url": album, "limit": 1 })),
        (
            "download_playlist",
            json!({ "url": album, "parentName": "x" }),
        ),
        ("get_download_job", json!({ "waitSecs": 1 })),
        ("cancel_download_job", json!({ "id": 1 })),
    ] {
        let err = call(backend, tool, argument).expect_err("unknown argument");
        assert!(err.contains("Unknown argument"), "{tool}: {err}");
    }
    for (tool, argument) in [
        ("list_playlist", json!({ "url": "https://vimeo.com/1" })),
        (
            "download_playlist",
            json!({ "url": "https://www.youtube.com/playlist?list=NONE" }),
        ),
        (
            "download_playlist",
            json!({ "url": album, "category_id": 999 }),
        ),
        ("get_download_job", json!({ "job_id": 99 })),
    ] {
        call(backend, tool, argument).expect_err(tool);
    }
}

/// The real program over its standard input, as an assistant runs it.
#[test]
fn the_end_of_the_assistant_stops_the_job_without_half_files() {
    let site = Site::new();
    let videos = [
        ("aaa", "First one"),
        ("bbb", "Second one"),
        ("ccc", "Third one"),
    ];
    let playlist = site.playlist("PL1", "Album", &videos);
    for (id, _) in videos {
        site.script(id, "slow 700");
    }
    let mut server = Command::new(env!("CARGO_BIN_EXE_doclip-desktop"))
        .args(["--mcp", "--db"])
        .arg(site.tmp.path().join("library.sqlite"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start the server");
    let mut input = server.stdin.take().expect("stdin");
    let stdout = server.stdout.take().expect("stdout");
    let (lines_tx, lines_rx) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut output = BufReader::new(stdout);
        let mut line = String::new();
        while output.read_line(&mut line).is_ok_and(|n| n > 0) {
            if lines_tx.send(std::mem::take(&mut line)).is_err() {
                break;
            }
        }
    });
    let mut ask = |tool: &str, arguments: Value| -> Value {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments }
        });
        writeln!(input, "{request}").expect("send");
        let line = match lines_rx.recv_timeout(Duration::from_secs(15)) {
            Ok(line) => line,
            Err(err) => {
                let _ = server.kill();
                let _ = server.wait();
                panic!("timed out waiting for MCP reply to {tool}: {err}");
            }
        };
        let reply: Value = serde_json::from_str(&line).expect("JSON reply");
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("text");
        serde_json::from_str(text).expect(text)
    };
    ask(
        "download_playlist",
        json!({ "url": playlist, "parallel": 1 }),
    );
    // Keep asking while the downloader looks at its input: it must neither see nor take these bytes.
    let deadline = Instant::now() + Duration::from_secs(60);
    while site.log("stdin.log").is_empty() {
        assert!(Instant::now() < deadline, "no download started");
        ask("get_download_job", json!({}));
        std::thread::sleep(Duration::from_millis(20));
    }

    drop(input);
    let status = server.wait().expect("server exit");
    let _ = reader.join();

    assert!(status.success());
    assert_eq!(site.log("stdin.log"), ["eof"]);
    assert_eq!(site.clips().len(), 1);
    site.assert_no_half_files();
}
