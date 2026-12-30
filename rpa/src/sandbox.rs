//! The throwaway world of a run: its own SQLite database, `exports/`, `uploads/`, and FFmpeg-generated
//! test files under `%TEMP%\doclip-rpa\<stamp>`. Never touches the repository's `exports/`, `uploads/`,
//! `shared/doclip.sqlite`, `C:\DoClip`, or any already-running DoClip instance.

use std::fs;
use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result, bail};
use serde_json::Value;

use crate::{mcp, win32};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The account every run creates on first run through the UI of the app (never `alex`).
pub const USERNAME: &str = "qarobot";
pub const PASSWORD: &str = "Qa-Robot-2026!";

/// Paths to the compiled DoClip desktop binary under test.
#[derive(Clone, Debug)]
pub struct Binaries {
    pub app: PathBuf,
}

impl Binaries {
    /// Uses an explicit path to `doclip-desktop.exe`.
    pub fn from_app(app: PathBuf) -> Result<Self> {
        if app.is_file() {
            return Ok(Self { app });
        }

        bail!("doclip-desktop.exe not found at {}", app.display())
    }

    /// Locates `doclip-desktop.exe` built by `rpa/run.ps1` or Cargo.
    pub fn of(repo: &Path) -> Result<Self> {
        if let Some(app) = std::env::var_os("DOCLIP_RPA_APP") {
            return Self::from_app(PathBuf::from(app));
        }

        let mut candidates = Vec::new();
        if let Some(target_dir) = std::env::var_os("CARGO_TARGET_DIR") {
            let base = PathBuf::from(target_dir);
            candidates.push(base.join("debug/doclip-desktop.exe"));
            candidates.push(base.join("release/doclip-desktop.exe"));
        }
        candidates.push(repo.join("desktop/target/debug/doclip-desktop.exe"));
        candidates.push(repo.join("desktop/target/release/doclip-desktop.exe"));
        candidates.push(repo.join("desktop/doclip-desktop.exe"));

        if let Some(app) = candidates.into_iter().find(|p| p.is_file()) {
            return Ok(Self { app });
        }

        bail!(
            "doclip-desktop.exe is missing under {}: pass --app <path>, set DOCLIP_RPA_APP, or build with rpa/run.ps1",
            repo.display()
        )
    }
}

/// Synthetic media fixtures generated locally with FFmpeg for every run.
#[derive(Clone, Debug)]
pub struct TestFixtures {
    pub video_20s: PathBuf,
    pub video_150s: PathBuf,
    pub video_vertical: PathBuf,
    pub audio_mp3: PathBuf,
    pub cover_png: PathBuf,
    pub not_media: PathBuf,
}

pub struct Sandbox {
    pub dir: PathBuf,
    pub db_path: PathBuf,
    binaries: Binaries,
    app: Option<Child>,
}

impl Sandbox {
    pub fn start(binaries: Binaries) -> Result<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let dir = std::env::temp_dir()
            .join("doclip-rpa")
            .join(format!("{stamp}-{}", std::process::id()));
        fs::create_dir_all(dir.join("files"))?;
        fs::create_dir_all(dir.join("exports"))?;
        fs::create_dir_all(dir.join("uploads"))?;
        let db_path = dir.join("doclip.sqlite");

        Ok(Self {
            dir,
            db_path,
            binaries,
            app: None,
        })
    }

    #[must_use]
    pub fn files(&self) -> PathBuf {
        self.dir.join("files")
    }

    #[must_use]
    pub fn exports(&self) -> PathBuf {
        self.dir.join("exports")
    }

    #[must_use]
    pub fn uploads(&self) -> PathBuf {
        self.dir.join("uploads")
    }

    /// Calls a DoClip MCP tool against this run's isolated SQLite database via `--mcp --db`.
    pub fn mcp(&self, tool: &str, args: Value) -> Result<Value> {
        mcp::call_tool(&self.binaries.app, &self.db_path, tool, args)
    }

    /// Picks the first H.264/MPEG-4 encoder supported by the local FFmpeg binary.
    fn video_encoder(&self) -> &'static str {
        let ffmpeg = std::env::var_os("DOCLIP_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
        let output = Command::new(&ffmpeg)
            .args(["-hide_banner", "-encoders"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(out) = output
            && out.status.success()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for candidate in ["libopenh264", "h264_mf", "libx264", "mpeg4"] {
                if text.contains(candidate) {
                    return candidate;
                }
            }
        }
        "mpeg4"
    }

    /// Generates (or reuses cached) synthetic test fixtures using FFmpeg so repeated runs start instantly.
    pub fn fixtures(&self) -> Result<TestFixtures> {
        let cache = std::env::temp_dir()
            .join("doclip-rpa")
            .join("fixtures-cache-v1");
        fs::create_dir_all(&cache)?;

        let cached_video_20s = cache.join("qa-20s.mp4");
        let cached_video_150s = cache.join("qa-150s.mp4");
        let cached_video_vertical = cache.join("qa-vertical.mp4");
        let cached_audio_mp3 = cache.join("qa-audio.mp3");
        let cached_cover_png = cache.join("qa-cover.png");
        let cached_not_media = cache.join("qa-not-media.txt");

        let need_ffmpeg = !cached_video_20s.is_file()
            || !cached_video_150s.is_file()
            || !cached_video_vertical.is_file()
            || !cached_audio_mp3.is_file()
            || !cached_cover_png.is_file();
        let vcodec = if need_ffmpeg {
            self.video_encoder()
        } else {
            "mpeg4"
        };

        if !cached_video_20s.is_file() {
            self.ffmpeg(
                &[
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=640x360:rate=24:duration=20",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=20",
                    "-c:v",
                    vcodec,
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    "-shortest",
                ],
                &cached_video_20s,
            )?;
        }

        if !cached_video_150s.is_file() {
            let seed_5s = cache.join("qa-150s-seed.mp4");
            if !seed_5s.is_file() {
                self.ffmpeg(
                    &[
                        "-f",
                        "lavfi",
                        "-i",
                        "testsrc2=size=640x360:rate=15:duration=5",
                        "-f",
                        "lavfi",
                        "-i",
                        "sine=frequency=330:duration=5",
                        "-c:v",
                        vcodec,
                        "-pix_fmt",
                        "yuv420p",
                        "-c:a",
                        "aac",
                        "-shortest",
                    ],
                    &seed_5s,
                )?;
            }
            let seed_str = seed_5s.to_string_lossy().into_owned();
            // Stream-copy looped 30x = 150 seconds in under a second.
            self.ffmpeg(
                &[
                    "-stream_loop",
                    "29",
                    "-i",
                    &seed_str,
                    "-c",
                    "copy",
                    "-t",
                    "150",
                ],
                &cached_video_150s,
            )?;
        }

        if !cached_video_vertical.is_file() {
            self.ffmpeg(
                &[
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=360x640:rate=24:duration=12",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=520:duration=12",
                    "-c:v",
                    vcodec,
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    "-shortest",
                ],
                &cached_video_vertical,
            )?;
        }

        if !cached_audio_mp3.is_file() {
            self.ffmpeg(
                &[
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=10",
                    "-c:a",
                    "libmp3lame",
                    "-b:a",
                    "128k",
                ],
                &cached_audio_mp3,
            )?;
        }

        if !cached_cover_png.is_file() {
            self.ffmpeg(
                &[
                    "-f",
                    "lavfi",
                    "-i",
                    "color=c=0x1DB954:s=512x512",
                    "-frames:v",
                    "1",
                ],
                &cached_cover_png,
            )?;
        }

        if !cached_not_media.is_file() {
            fs::write(
                &cached_not_media,
                "This plain text file is intentionally not a video or audio file.\n",
            )?;
        }

        let files = self.files();
        let stage = |src: &Path, name: &str| -> Result<PathBuf> {
            let dst = files.join(name);
            if !dst.is_file() {
                fs::copy(src, &dst)?;
            }
            Ok(dst)
        };

        Ok(TestFixtures {
            video_20s: stage(&cached_video_20s, "qa-20s.mp4")?,
            video_150s: stage(&cached_video_150s, "qa-150s.mp4")?,
            video_vertical: stage(&cached_video_vertical, "qa-vertical.mp4")?,
            audio_mp3: stage(&cached_audio_mp3, "qa-audio.mp3")?,
            cover_png: stage(&cached_cover_png, "qa-cover.png")?,
            not_media: stage(&cached_not_media, "qa-not-media.txt")?,
        })
    }

    fn ffmpeg(&self, recipe: &[&str], path: &Path) -> Result<()> {
        let ffmpeg = std::env::var_os("DOCLIP_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
        let output = Command::new(&ffmpeg)
            .args(["-v", "error", "-y"])
            .args(recipe)
            .arg(path)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .context("FFmpeg is not available on PATH")?;

        if !output.status.success() {
            bail!(
                "FFmpeg did not make {}: {}",
                path.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }

        Ok(())
    }

    /// Opens the DoClip desktop app isolated to this sandbox (`--no-auto-upgrade --db <run>`)
    /// and waits for its visible top-level window.
    pub fn open_app(&mut self, extra_args: &[&str]) -> Result<isize> {
        self.close_app();
        let mut command = Command::new(&self.binaries.app);

        for (name, _) in std::env::vars_os() {
            let upper = name.to_string_lossy().to_uppercase();
            if upper.starts_with("DOCLIP_") || upper == "DATABASE_URL" || upper == "GITHUB_TOKEN" {
                command.env_remove(&name);
            }
        }

        let log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join("app.log"))?;

        command
            .arg("--no-auto-upgrade")
            .arg("--db")
            .arg(&self.db_path)
            .args(extra_args)
            .env("RUST_BACKTRACE", "1")
            .stdin(Stdio::null())
            .stderr(log);

        let child = command.spawn().context("DoClip desktop did not start")?;
        let process = child.id();
        self.app = Some(child);
        let end = Instant::now() + Duration::from_secs(60);

        loop {
            if let Some(window) = win32::window_of(process) {
                sleep(Duration::from_millis(450));
                return Ok(window);
            }

            if Instant::now() > end {
                bail!("DoClip desktop opened no window");
            }

            sleep(Duration::from_millis(80));
        }
    }

    /// Whether the app process is still running: a crash is a failure of its own.
    pub fn app_alive(&mut self) -> bool {
        self.app
            .as_mut()
            .is_some_and(|app| matches!(app.try_wait(), Ok(None)))
    }

    pub fn close_app(&mut self) {
        if let Some(mut app) = self.app.take() {
            let _ = app.kill();
            let _ = app.wait();
        }
    }

    /// Copies `app.log` into `report_dir` for post-mortem analysis.
    pub fn copy_logs_to(&self, report_dir: &Path) {
        let src = self.dir.join("app.log");
        if src.is_file() {
            let _ = fs::copy(&src, report_dir.join("app.log"));
        }
    }

    /// Leaves the app open for the person when the run ends.
    pub fn keep_app(&mut self) {
        self.app = None;
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.close_app();
    }
}
