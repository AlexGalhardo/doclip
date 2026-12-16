#[cfg(windows)]
use std::io::Read as _;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
const SAMPLE_RATE: u32 = 44_100;
#[cfg(windows)]
const CHANNELS: u16 = 2;
#[cfg(windows)]
const BITS_PER_SAMPLE: u16 = 16;
#[cfg(windows)]
const BYTES_PER_SEC: u64 =
    (SAMPLE_RATE as u64) * (CHANNELS as u64) * ((BITS_PER_SAMPLE / 8) as u64);

/// Real-time background MP3/audio player backed by FFmpeg PCM decoding and Windows `winmm.dll` `waveOut`.
/// Supports Play, Pause/Resume, Seek (restart at exact timestamp), Volume (0..100%), Mute, and Speed (0.5x–2x).
pub struct LiveAudioPlayer {
    stop_flag: Arc<AtomicBool>,
    paused_flag: Arc<AtomicBool>,
    ended_flag: Arc<AtomicBool>,
    volume_pct: Arc<AtomicU32>,
    position_ms: Arc<AtomicU64>,
    error_msg: Arc<std::sync::Mutex<Option<String>>>,
}

impl LiveAudioPlayer {
    /// Starts playing an `.mp3` (or video audio track) from `start_secs` at `speed` and `volume_pct` (0..=100).
    pub fn start(
        ffmpeg: PathBuf,
        audio_path: PathBuf,
        start_secs: f64,
        speed: f32,
        volume_pct: u32,
    ) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let paused_flag = Arc::new(AtomicBool::new(false));
        let ended_flag = Arc::new(AtomicBool::new(false));
        let vol = Arc::new(AtomicU32::new(volume_pct.min(100)));
        let pos_ms = Arc::new(AtomicU64::new((start_secs.max(0.0) * 1000.0).round() as u64));
        let error_msg = Arc::new(std::sync::Mutex::new(None));

        let stop_bg = Arc::clone(&stop_flag);
        let paused_bg = Arc::clone(&paused_flag);
        let ended_bg = Arc::clone(&ended_flag);
        let vol_bg = Arc::clone(&vol);
        let pos_bg = Arc::clone(&pos_ms);
        let err_bg = Arc::clone(&error_msg);

        std::thread::Builder::new()
            .name("doclip-audio-player".into())
            .spawn(move || {
                if let Err(err) = run_audio_thread(
                    &ffmpeg,
                    &audio_path,
                    start_secs.max(0.0),
                    speed.clamp(0.5, 2.0),
                    &stop_bg,
                    &paused_bg,
                    &vol_bg,
                    &pos_bg,
                ) && let Ok(mut guard) = err_bg.lock()
                {
                    *guard = Some(err);
                }
                ended_bg.store(true, Ordering::Relaxed);
            })
            .ok();

        Self {
            stop_flag,
            paused_flag,
            ended_flag,
            volume_pct: vol,
            position_ms: pos_ms,
            error_msg,
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused_flag.store(paused, Ordering::Relaxed);
    }

    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.paused_flag.load(Ordering::Relaxed)
    }

    pub fn set_volume_pct(&self, pct: u32) {
        self.volume_pct.store(pct.min(100), Ordering::Relaxed);
    }

    #[must_use]
    pub fn current_secs(&self) -> f64 {
        (self.position_ms.load(Ordering::Relaxed) as f64) / 1000.0
    }

    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.ended_flag.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn take_error(&self) -> Option<String> {
        self.error_msg.lock().ok().and_then(|mut g| g.take())
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

impl Drop for LiveAudioPlayer {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]
mod winmm {
    use std::ffi::c_void;

    pub type HWAVEOUT = *mut c_void;
    pub type MMRESULT = u32;

    pub const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
    pub const WAVE_FORMAT_PCM: u16 = 1;
    pub const WHDR_DONE: u32 = 0x0000_0001;
    pub const WHDR_PREPARED: u32 = 0x0000_0002;

    #[repr(C)]
    pub struct WAVEFORMATEX {
        pub wFormatTag: u16,
        pub nChannels: u16,
        pub nSamplesPerSec: u32,
        pub nAvgBytesPerSec: u32,
        pub nBlockAlign: u16,
        pub wBitsPerSample: u16,
        pub cbSize: u16,
    }

    #[repr(C)]
    pub struct WAVEHDR {
        pub lpData: *mut u8,
        pub dwBufferLength: u32,
        pub dwBytesRecorded: u32,
        pub dwUser: usize,
        pub dwFlags: u32,
        pub dwLoops: u32,
        pub lpNext: *mut WAVEHDR,
        pub reserved: usize,
    }

    #[link(name = "winmm")]
    unsafe extern "system" {
        pub fn waveOutOpen(
            phwo: *mut HWAVEOUT,
            uDeviceID: u32,
            pwfx: *const WAVEFORMATEX,
            dwCallback: usize,
            dwInstance: usize,
            fdwOpen: u32,
        ) -> MMRESULT;
        pub fn waveOutPrepareHeader(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> MMRESULT;
        pub fn waveOutWrite(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> MMRESULT;
        pub fn waveOutUnprepareHeader(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> MMRESULT;
        pub fn waveOutPause(hwo: HWAVEOUT) -> MMRESULT;
        pub fn waveOutRestart(hwo: HWAVEOUT) -> MMRESULT;
        pub fn waveOutReset(hwo: HWAVEOUT) -> MMRESULT;
        pub fn waveOutClose(hwo: HWAVEOUT) -> MMRESULT;
        pub fn waveOutSetVolume(hwo: HWAVEOUT, dwVolume: u32) -> MMRESULT;
    }
}

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn run_audio_thread(
    ffmpeg: &Path,
    audio_path: &Path,
    start_secs: f64,
    speed: f32,
    stop_flag: &AtomicBool,
    paused_flag: &AtomicBool,
    volume_pct: &AtomicU32,
    position_ms: &AtomicU64,
) -> Result<(), String> {
    use winmm::*;

    let mut cmd = Command::new(ffmpeg);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-ss",
        &format!("{start_secs:.3}"),
        "-i",
    ])
    .arg(audio_path)
    .args(["-vn"]);

    if (speed - 1.0).abs() > 0.01 {
        cmd.args(["-af", &format!("atempo={speed:.2}")]);
    }
    cmd.args([
        "-f",
        "s16le",
        "-ar",
        &SAMPLE_RATE.to_string(),
        "-ac",
        &CHANNELS.to_string(),
        "pipe:1",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

    let mut child = cmd
        .spawn()
        .map_err(|err| format!("Failed to start FFmpeg audio decoder: {err}"))?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        return Err("Failed to open FFmpeg audio stdout.".into());
    };

    let fmt = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM,
        nChannels: CHANNELS,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: BYTES_PER_SEC as u32,
        nBlockAlign: CHANNELS * (BITS_PER_SAMPLE / 8),
        wBitsPerSample: BITS_PER_SAMPLE,
        cbSize: 0,
    };

    let mut hwo: HWAVEOUT = std::ptr::null_mut();
    // SAFETY: `fmt` is a valid initialized `WAVEFORMATEX` and `hwo` receives the opened handle.
    let res = unsafe { waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) };
    if res != 0 || hwo.is_null() {
        let _ = child.kill();
        return Err(format!(
            "Failed to open Windows audio output device (waveOutOpen code {res})."
        ));
    }

    const NUM_BUFS: usize = 4;
    const CHUNK_BYTES: usize = 8192;

    let mut buffers: Vec<Box<[u8; CHUNK_BYTES]>> = (0..NUM_BUFS)
        .map(|_| Box::new([0u8; CHUNK_BYTES]))
        .collect();
    let mut headers: Vec<Box<WAVEHDR>> = (0..NUM_BUFS)
        .map(|i| {
            Box::new(WAVEHDR {
                lpData: buffers[i].as_mut_ptr(),
                dwBufferLength: CHUNK_BYTES as u32,
                dwBytesRecorded: 0,
                dwUser: 0,
                dwFlags: WHDR_DONE,
                dwLoops: 0,
                lpNext: std::ptr::null_mut(),
                reserved: 0,
            })
        })
        .collect();

    let mut last_vol = u32::MAX;
    let mut last_paused = false;
    let mut total_bytes_played: u64 = 0;
    let mut eof = false;

    let apply_volume = |vol: u32, h: HWAVEOUT| {
        let clamped = vol.min(100);
        let ch = ((clamped * 0xFFFF) / 100) & 0xFFFF;
        let stereo = (ch << 16) | ch;
        // SAFETY: `h` is a valid open `HWAVEOUT` handle on this thread.
        unsafe {
            let _ = waveOutSetVolume(h, stereo);
        }
    };

    let mut slot = 0usize;
    while !stop_flag.load(Ordering::Relaxed) {
        let cur_vol = volume_pct.load(Ordering::Relaxed);
        if cur_vol != last_vol {
            apply_volume(cur_vol, hwo);
            last_vol = cur_vol;
        }

        let is_paused = paused_flag.load(Ordering::Relaxed);
        if is_paused != last_paused {
            // SAFETY: `hwo` is a valid open `HWAVEOUT` handle.
            unsafe {
                if is_paused {
                    let _ = waveOutPause(hwo);
                } else {
                    let _ = waveOutRestart(hwo);
                }
            }
            last_paused = is_paused;
        }

        if is_paused {
            std::thread::sleep(Duration::from_millis(25));
            continue;
        }

        if eof {
            let all_done = headers.iter().all(|h| (h.dwFlags & WHDR_DONE) != 0);
            if all_done {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }

        // Wait for current ring slot to finish playback
        if (headers[slot].dwFlags & WHDR_DONE) == 0 {
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }

        // Unprepare if previously prepared
        if (headers[slot].dwFlags & WHDR_PREPARED) != 0 {
            // SAFETY: `headers[slot]` was previously prepared with `waveOutPrepareHeader` and has finished (`WHDR_DONE`).
            unsafe {
                let _ = waveOutUnprepareHeader(
                    hwo,
                    headers[slot].as_mut(),
                    std::mem::size_of::<WAVEHDR>() as u32,
                );
            }
        }

        // Read PCM bytes from FFmpeg
        let mut filled = 0usize;
        while filled < CHUNK_BYTES && !stop_flag.load(Ordering::Relaxed) {
            match stdout.read(&mut buffers[slot][filled..]) {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(n) => filled += n,
                Err(_) => {
                    eof = true;
                    break;
                }
            }
        }

        if filled == 0 {
            continue;
        }

        // Align to stereo 16-bit frame (4 bytes)
        let aligned = filled - (filled % 4);
        if aligned == 0 {
            continue;
        }

        headers[slot].lpData = buffers[slot].as_mut_ptr();
        headers[slot].dwBufferLength = aligned as u32;
        headers[slot].dwFlags = 0;

        // SAFETY: `headers[slot]` and its backing `buffers[slot]` remain boxed and pinned in memory
        // until `waveOutReset` / `waveOutUnprepareHeader` completes before exiting this function.
        unsafe {
            let prep = waveOutPrepareHeader(
                hwo,
                headers[slot].as_mut(),
                std::mem::size_of::<WAVEHDR>() as u32,
            );
            if prep == 0 {
                let _ = waveOutWrite(
                    hwo,
                    headers[slot].as_mut(),
                    std::mem::size_of::<WAVEHDR>() as u32,
                );
            }
        }

        total_bytes_played = total_bytes_played.saturating_add(aligned as u64);
        let decoded_secs = (total_bytes_played as f64) / (BYTES_PER_SEC as f64);
        let media_secs = start_secs + decoded_secs * f64::from(speed);
        position_ms.store((media_secs * 1000.0).round() as u64, Ordering::Relaxed);

        slot = (slot + 1) % NUM_BUFS;
    }

    let _ = child.kill();
    let _ = child.wait();

    // SAFETY: Reset stops all active buffers immediately, then we unprepare all headers and close `hwo`.
    unsafe {
        let _ = waveOutReset(hwo);
        for hdr in &mut headers {
            if (hdr.dwFlags & WHDR_PREPARED) != 0 {
                let _ = waveOutUnprepareHeader(
                    hwo,
                    hdr.as_mut(),
                    std::mem::size_of::<WAVEHDR>() as u32,
                );
            }
        }
        let _ = waveOutClose(hwo);
    }

    Ok(())
}

#[cfg(not(windows))]
#[allow(clippy::too_many_arguments)]
fn run_audio_thread(
    _ffmpeg: &Path,
    _audio_path: &Path,
    _start_secs: f64,
    _speed: f32,
    _stop_flag: &AtomicBool,
    _paused_flag: &AtomicBool,
    _volume_pct: &AtomicU32,
    _position_ms: &AtomicU64,
) -> Result<(), String> {
    Ok(())
}
