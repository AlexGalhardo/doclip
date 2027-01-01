use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui_kit::RenderImage;
use image::{Frame, RgbaImage};

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const PLAYBACK_FPS: f64 = 15.0;
/// How far behind the picture may fall and still hurry to catch up with the sound.
const MAX_CATCH_UP: Duration = Duration::from_secs(1);

/// Decode resolution: small for the inline panel, up to 1080p when covering the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoQuality {
    Inline,
    Fullscreen,
}

impl VideoQuality {
    const fn max_size(self) -> (f64, f64) {
        match self {
            Self::Inline => (512.0, 300.0),
            Self::Fullscreen => (1920.0, 1080.0),
        }
    }

    const fn unknown_source_size(self) -> (f64, f64) {
        match self {
            Self::Inline => (480.0, 270.0),
            Self::Fullscreen => (1280.0, 720.0),
        }
    }
}

/// Latest decoded BGRA frame ready for GPUI rendering.
pub struct DecodedFrame {
    pub image: Arc<RenderImage>,
    pub timestamp_secs: f64,
    pub seq: u64,
}

#[derive(Default)]
struct SharedSlot {
    latest: Option<DecodedFrame>,
    ended: bool,
    error: Option<String>,
}

/// Real-time background FFmpeg frame streamer feeding GPUI `RenderImage` with Play/Pause,
/// Seek, and 0.5x–2.0x playback speed control.
pub struct LiveVideoStream {
    stop_flag: Arc<AtomicBool>,
    paused_flag: Arc<AtomicBool>,
    speed_x100: Arc<AtomicU32>,
    slot: Arc<Mutex<SharedSlot>>,
    quality: VideoQuality,
}

impl LiveVideoStream {
    /// Starts streaming decoded BGRA video frames from `start_secs` at `speed`.
    pub fn start(
        ffmpeg: PathBuf,
        video_path: PathBuf,
        start_secs: f64,
        source_width: u32,
        source_height: u32,
        speed: f32,
        quality: VideoQuality,
    ) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let paused_flag = Arc::new(AtomicBool::new(false));
        let speed_x100 = Arc::new(AtomicU32::new((speed * 100.0).round() as u32));
        let slot = Arc::new(Mutex::new(SharedSlot::default()));

        let (out_w, out_h) = compute_preview_dimensions(source_width, source_height, quality);

        let stop_bg = Arc::clone(&stop_flag);
        let paused_bg = Arc::clone(&paused_flag);
        let speed_bg = Arc::clone(&speed_x100);
        let slot_bg = Arc::clone(&slot);

        std::thread::Builder::new()
            .name("doclip-video-decoder".into())
            .spawn(move || {
                run_decoder_thread(
                    &ffmpeg,
                    &video_path,
                    start_secs.max(0.0),
                    out_w,
                    out_h,
                    &stop_bg,
                    &paused_bg,
                    &speed_bg,
                    &slot_bg,
                );
            })
            .ok();

        Self {
            stop_flag,
            paused_flag,
            speed_x100,
            slot,
            quality,
        }
    }

    #[must_use]
    pub const fn quality(&self) -> VideoQuality {
        self.quality
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused_flag.store(paused, Ordering::Relaxed);
    }

    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.paused_flag.load(Ordering::Relaxed)
    }

    pub fn set_speed(&self, speed: f32) {
        let clamped = speed.clamp(0.25, 2.0);
        self.speed_x100
            .store((clamped * 100.0).round() as u32, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }

    /// Takes the latest decoded frame if newer than `last_seq`, plus `(ended, error)`.
    pub fn poll_frame(&self, last_seq: u64) -> (Option<DecodedFrame>, bool, Option<String>) {
        let Ok(mut guard) = self.slot.lock() else {
            return (None, true, None);
        };
        let frame = if guard.latest.as_ref().is_some_and(|f| f.seq > last_seq) {
            guard.latest.take()
        } else {
            None
        };
        (frame, guard.ended, guard.error.clone())
    }
}

impl Drop for LiveVideoStream {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

/// Computes an even decode resolution fitting within the quality limit while keeping aspect ratio.
fn compute_preview_dimensions(src_w: u32, src_h: u32, quality: VideoQuality) -> (u32, u32) {
    let (sw, sh) = if src_w >= 16 && src_h >= 16 {
        (src_w as f64, src_h as f64)
    } else {
        quality.unknown_source_size()
    };
    let (max_w, max_h) = quality.max_size();
    let scale = (max_w / sw).min(max_h / sh).min(1.0);
    let mut w = ((sw * scale).round() as u32).max(64);
    let mut h = ((sh * scale).round() as u32).max(64);
    if !w.is_multiple_of(2) {
        w -= 1;
    }
    if !h.is_multiple_of(2) {
        h -= 1;
    }
    (w, h)
}

#[allow(clippy::too_many_arguments)]
fn run_decoder_thread(
    ffmpeg: &Path,
    video_path: &Path,
    start_secs: f64,
    width: u32,
    height: u32,
    stop: &AtomicBool,
    paused: &AtomicBool,
    speed_x100: &AtomicU32,
    slot: &Mutex<SharedSlot>,
) {
    let vf = format!("fps={PLAYBACK_FPS},scale={width}:{height}");
    let mut cmd = Command::new(ffmpeg);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::null())
        .args(["-hide_banner", "-loglevel", "error", "-ss"])
        .arg(format!("{start_secs:.3}"))
        .arg("-i")
        .arg(video_path)
        .args(["-vf", &vf, "-an", "-f", "rawvideo", "-pix_fmt", "bgra", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            if let Ok(mut g) = slot.lock() {
                g.error = Some(format!("Erro ao iniciar player FFmpeg: {err}"));
                g.ended = true;
            }
            return;
        }
    };

    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        return;
    };

    let frame_bytes = (width as usize) * (height as usize) * 4;
    let mut seq = 0u64;
    // When the previous frame was due. Pacing against it, and not against the moment the sleep
    // really ended, keeps the picture from drifting away from the sound in long videos.
    let mut last_due: Option<Instant> = None;

    while !stop.load(Ordering::Relaxed) {
        while paused.load(Ordering::Relaxed) && !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(25));
            last_due = None;
        }
        if stop.load(Ordering::Relaxed) {
            break;
        }

        let mut buf = vec![0u8; frame_bytes];
        if stdout.read_exact(&mut buf).is_err() {
            break;
        }

        let Some(rgba) = RgbaImage::from_raw(width, height, buf) else {
            break;
        };
        let render_img = Arc::new(RenderImage::new([Frame::new(rgba)]));
        seq += 1;
        let ts = start_secs + (seq as f64) / PLAYBACK_FPS;

        // Pace frame delivery according to live playback speed (0.5x .. 2.0x)
        let rate = (f64::from(speed_x100.load(Ordering::Relaxed)) / 100.0).clamp(0.25, 2.0);
        let target_frame_dur = Duration::from_secs_f64(1.0 / (PLAYBACK_FPS * rate));
        let now = Instant::now();
        // A long gap means the computer slept, and the sound did not advance either.
        let due = last_due
            .map(|last| last + target_frame_dur)
            .filter(|due| now.saturating_duration_since(*due) < MAX_CATCH_UP)
            .unwrap_or(now);
        if let Some(early) = due.checked_duration_since(now) {
            std::thread::sleep(early);
        }
        last_due = Some(due);

        if let Ok(mut g) = slot.lock() {
            g.latest = Some(DecodedFrame {
                image: render_img,
                timestamp_secs: ts,
                seq,
            });
        }
    }

    let _ = child.kill();
    let _ = child.wait();
    if let Ok(mut g) = slot.lock() {
        g.ended = true;
    }
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use super::{LiveVideoStream, VideoQuality, compute_preview_dimensions};

    #[test]
    fn fullscreen_decodes_up_to_1080p_without_upscaling() {
        let inline = compute_preview_dimensions(3840, 2160, VideoQuality::Inline);
        assert_eq!(inline, (512, 288));
        let full = compute_preview_dimensions(3840, 2160, VideoQuality::Fullscreen);
        assert_eq!(full, (1920, 1080));
        let vertical = compute_preview_dimensions(1080, 1920, VideoQuality::Fullscreen);
        assert_eq!(vertical, (608, 1080));
        let small = compute_preview_dimensions(640, 360, VideoQuality::Fullscreen);
        assert_eq!(small, (640, 360));
    }

    #[test]
    fn streams_decoded_frames_from_synthetic_video() {
        let tools = crate::media::discover_tools("", "", "");
        let Some(ffmpeg) = tools.ffmpeg else {
            return;
        };
        let dir = tempfile::tempdir().expect("temp dir");
        let mp4_path = dir.path().join("sample.mp4");
        let status = Command::new(&ffmpeg)
            .stdin(Stdio::null())
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=1.5:size=320x180:rate=15",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&mp4_path)
            .status()
            .expect("generate synthetic mp4");
        assert!(status.success(), "ffmpeg failed to generate synthetic mp4");

        let stream =
            LiveVideoStream::start(ffmpeg, mp4_path, 0.0, 320, 180, 1.0, VideoQuality::Inline);
        let mut last_seq = 0;
        let mut last_ts = 0.0;
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            let (frame, ended, err) = stream.poll_frame(last_seq);
            assert!(err.is_none(), "video decoder reported error: {err:?}");
            if let Some(f) = frame {
                last_seq = f.seq;
                last_ts = f.timestamp_secs;
                if last_seq >= 3 {
                    break;
                }
            }
            if ended {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }

        assert!(
            last_seq >= 3 && last_ts > 0.1,
            "expected live video frames to decode (seq={last_seq}, ts={last_ts:.3})"
        );
        stream.stop();
    }
}
