use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt as _;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// PCM chunk size fed to the OS audio output queue (4096 bytes ~23ms at 44.1kHz stereo s16le).
const AUDIO_CHUNK_BYTES: usize = 8192;
/// Number of ring buffers kept in flight for smooth audio playback.
#[cfg(any(target_os = "windows", target_os = "macos"))]
const AUDIO_RING_BUFS: usize = 4;

/// Negotiated PCM audio format parameters for FFmpeg decoding and WinMM playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormatSpec {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
}

impl AudioFormatSpec {
    pub const DEFAULT_STEREO_44K: Self = Self {
        sample_rate: 44_100,
        channels: 2,
        bits_per_sample: 16,
    };

    #[must_use]
    pub const fn block_align(self) -> u16 {
        self.channels * (self.bits_per_sample / 8)
    }

    #[must_use]
    pub const fn bytes_per_sec(self) -> u64 {
        (self.sample_rate as u64) * (self.block_align() as u64)
    }
}

/// Ordered fallback PCM formats tried when opening Windows `waveOut`.
pub const AUDIO_FORMAT_CANDIDATES: &[AudioFormatSpec] = &[
    AudioFormatSpec {
        sample_rate: 44_100,
        channels: 2,
        bits_per_sample: 16,
    },
    AudioFormatSpec {
        sample_rate: 48_000,
        channels: 2,
        bits_per_sample: 16,
    },
    AudioFormatSpec {
        sample_rate: 44_100,
        channels: 1,
        bits_per_sample: 16,
    },
    AudioFormatSpec {
        sample_rate: 48_000,
        channels: 1,
        bits_per_sample: 16,
    },
];

/// Builds the ordered list of WinMM device IDs to try (`WAVE_MAPPER` first, then `0..num_devs`).
#[must_use]
pub fn candidate_wave_device_ids(num_devs: u32) -> Vec<u32> {
    let mut ids = Vec::with_capacity((num_devs as usize).saturating_add(1));
    ids.push(0xFFFF_FFFF);
    for dev_id in 0..num_devs {
        ids.push(dev_id);
    }
    ids
}

/// Real-time background MP3/audio player backed by FFmpeg PCM decoding and native OS audio output
/// (Windows `winmm.dll` `waveOut` and macOS CoreAudio `AudioToolbox` `AudioQueue`), with automatic
/// sample-rate/device negotiation and silent-clock fallback when no audio endpoint is active.
pub struct LiveAudioPlayer {
    stop_flag: Arc<AtomicBool>,
    paused_flag: Arc<AtomicBool>,
    ended_flag: Arc<AtomicBool>,
    volume_pct: Arc<AtomicU32>,
    position_ms: Arc<AtomicU64>,
    error_msg: Arc<std::sync::Mutex<Option<String>>>,
    notice_msg: Arc<std::sync::Mutex<Option<String>>>,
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
        let notice_msg = Arc::new(std::sync::Mutex::new(None));

        let stop_bg = Arc::clone(&stop_flag);
        let paused_bg = Arc::clone(&paused_flag);
        let ended_bg = Arc::clone(&ended_flag);
        let vol_bg = Arc::clone(&vol);
        let pos_bg = Arc::clone(&pos_ms);
        let err_bg = Arc::clone(&error_msg);
        let notice_bg = Arc::clone(&notice_msg);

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
                    &notice_bg,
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
            notice_msg,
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

    /// Takes a non-fatal notice (e.g., silent fallback when no speakers/headphones are plugged in).
    #[must_use]
    pub fn take_notice(&self) -> Option<String> {
        self.notice_msg.lock().ok().and_then(|mut g| g.take())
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

/// Spawns FFmpeg decoding `audio_path` from `start_secs` at `speed` into signed 16-bit little-endian PCM.
fn spawn_ffmpeg_pcm_decoder(
    ffmpeg: &Path,
    audio_path: &Path,
    start_secs: f64,
    speed: f32,
    spec: AudioFormatSpec,
) -> Result<(Child, ChildStdout), String> {
    let mut cmd = Command::new(ffmpeg);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::null())
        .args([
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
        &spec.sample_rate.to_string(),
        "-ac",
        &spec.channels.to_string(),
        "pipe:1",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

    let mut child = cmd
        .spawn()
        .map_err(|err| format!("Failed to start FFmpeg audio decoder: {err}"))?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Failed to open FFmpeg audio stdout.".into());
    };
    Ok((child, stdout))
}

/// Real-time paced silent playback fallback when no OS audio output device is available.
#[allow(clippy::too_many_arguments)]
fn run_silent_clock_loop(
    mut stdout: ChildStdout,
    start_secs: f64,
    speed: f32,
    spec: AudioFormatSpec,
    stop_flag: &AtomicBool,
    paused_flag: &AtomicBool,
    position_ms: &AtomicU64,
) {
    let bytes_per_sec = spec.bytes_per_sec().max(1);
    let frame_align = usize::from(spec.block_align()).max(2);
    let mut buf = [0u8; AUDIO_CHUNK_BYTES];
    let mut total_bytes: u64 = 0;
    let mut clock = Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        if paused_flag.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(25));
            clock = Instant::now();
            continue;
        }
        match stdout.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let aligned = n - (n % frame_align);
                if aligned == 0 {
                    continue;
                }
                total_bytes = total_bytes.saturating_add(aligned as u64);
                let chunk_dur = Duration::from_secs_f64((aligned as f64) / (bytes_per_sec as f64));
                let elapsed = clock.elapsed();
                if elapsed < chunk_dur {
                    std::thread::sleep(chunk_dur - elapsed);
                }
                clock = Instant::now();

                let decoded_secs = (total_bytes as f64) / (bytes_per_sec as f64);
                let media_secs = start_secs + decoded_secs * f64::from(speed);
                position_ms.store((media_secs * 1000.0).round() as u64, Ordering::Relaxed);
            }
        }
    }
}

#[cfg(windows)]
#[allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]
mod winmm {
    use std::ffi::c_void;

    pub type HWAVEOUT = *mut c_void;
    pub type MMRESULT = u32;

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
        pub fn waveOutGetNumDevs() -> u32;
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
enum AudioOutputMode {
    WaveOut {
        handle: winmm::HWAVEOUT,
        spec: AudioFormatSpec,
    },
    SilentClock {
        spec: AudioFormatSpec,
        notice: String,
    },
}

/// Attempts to open the best available Windows `waveOut` device across `WAVE_MAPPER` and enumerated
/// device IDs (`44.1kHz`/`48kHz`, stereo/mono). Falls back to silent real-time playback instead of
/// erroring with `waveOutOpen code 2` (`MMSYSERR_BADDEVICEID`) when Windows has zero active audio endpoints.
#[cfg(windows)]
fn open_best_wave_out() -> AudioOutputMode {
    use winmm::{HWAVEOUT, WAVE_FORMAT_PCM, WAVEFORMATEX, waveOutGetNumDevs, waveOutOpen};

    // SAFETY: `waveOutGetNumDevs` is a stateless WinMM query.
    let num_devs = unsafe { waveOutGetNumDevs() };
    let device_ids = candidate_wave_device_ids(num_devs);

    let mut last_code: u32 = 2; // MMSYSERR_BADDEVICEID
    for dev_id in device_ids {
        for &spec in AUDIO_FORMAT_CANDIDATES {
            let fmt = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM,
                nChannels: spec.channels,
                nSamplesPerSec: spec.sample_rate,
                nAvgBytesPerSec: spec.bytes_per_sec() as u32,
                nBlockAlign: spec.block_align(),
                wBitsPerSample: spec.bits_per_sample,
                cbSize: 0,
            };
            let mut hwo: HWAVEOUT = std::ptr::null_mut();
            // SAFETY: `fmt` is a fully initialized `WAVEFORMATEX` and `hwo` receives the opened handle.
            let res = unsafe { waveOutOpen(&mut hwo, dev_id, &fmt, 0, 0, 0) };
            if res == 0 && !hwo.is_null() {
                return AudioOutputMode::WaveOut { handle: hwo, spec };
            }
            last_code = res;
        }
    }

    let notice = if num_devs == 0 || last_code == 2 || last_code == 6 {
        "No active Windows audio output device detected — playing in silent mode (connect speakers/headphones to hear sound)."
            .to_string()
    } else {
        format!(
            "Audio output device busy/unavailable (WinMM code {last_code}) — playing in silent mode."
        )
    };
    AudioOutputMode::SilentClock {
        spec: AudioFormatSpec::DEFAULT_STEREO_44K,
        notice,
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
    notice_msg: &std::sync::Mutex<Option<String>>,
) -> Result<(), String> {
    use winmm::*;

    let mode = open_best_wave_out();
    let spec = match &mode {
        AudioOutputMode::WaveOut { spec, .. } => *spec,
        AudioOutputMode::SilentClock { spec, notice } => {
            if let Ok(mut guard) = notice_msg.lock() {
                *guard = Some(notice.clone());
            }
            *spec
        }
    };

    let (mut child, mut stdout) =
        match spawn_ffmpeg_pcm_decoder(ffmpeg, audio_path, start_secs, speed, spec) {
            Ok(pair) => pair,
            Err(err) => {
                if let AudioOutputMode::WaveOut { handle, .. } = mode {
                    // SAFETY: `handle` is an open `HWAVEOUT` with no prepared headers yet.
                    unsafe {
                        let _ = waveOutClose(handle);
                    }
                }
                return Err(err);
            }
        };

    let bytes_per_sec = spec.bytes_per_sec().max(1);
    let frame_align = usize::from(spec.block_align()).max(2);

    // Silent real-time paced fallback when Windows reports zero active audio output endpoints
    let hwo = match mode {
        AudioOutputMode::WaveOut { handle, .. } => handle,
        AudioOutputMode::SilentClock { .. } => {
            run_silent_clock_loop(
                stdout,
                start_secs,
                speed,
                spec,
                stop_flag,
                paused_flag,
                position_ms,
            );
            let _ = child.kill();
            let _ = child.wait();
            return Ok(());
        }
    };

    const NUM_BUFS: usize = AUDIO_RING_BUFS;
    const CHUNK_BYTES: usize = AUDIO_CHUNK_BYTES;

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

        let aligned = filled - (filled % frame_align);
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
        let decoded_secs = (total_bytes_played as f64) / (bytes_per_sec as f64);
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

#[cfg(target_os = "macos")]
#[allow(non_snake_case, non_camel_case_types)]
mod coreaudio {
    use std::ffi::c_void;

    pub type OSStatus = i32;
    pub type Boolean = u8;
    pub type AudioQueueRef = *mut c_void;
    pub type AudioQueueBufferRef = *mut AudioQueueBuffer;
    pub type AudioQueueParameterID = u32;
    pub type AudioQueueParameterValue = f32;

    pub const K_AUDIO_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
    pub const K_LINEAR_PCM_FORMAT_FLAG_IS_SIGNED_INTEGER: u32 = 1 << 2;
    pub const K_LINEAR_PCM_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;
    pub const K_AUDIO_QUEUE_PARAM_VOLUME: AudioQueueParameterID = 1;

    pub type AudioQueueOutputCallback = unsafe extern "C" fn(
        in_user_data: *mut c_void,
        in_aq: AudioQueueRef,
        in_buffer: AudioQueueBufferRef,
    );

    #[repr(C)]
    pub struct AudioStreamBasicDescription {
        pub m_sample_rate: f64,
        pub m_format_id: u32,
        pub m_format_flags: u32,
        pub m_bytes_per_packet: u32,
        pub m_frames_per_packet: u32,
        pub m_bytes_per_frame: u32,
        pub m_channels_per_frame: u32,
        pub m_bits_per_channel: u32,
        pub m_reserved: u32,
    }

    #[repr(C)]
    pub struct AudioQueueBuffer {
        pub m_audio_data_bytes_capacity: u32,
        pub m_audio_data: *mut u8,
        pub m_audio_data_byte_size: u32,
        pub m_user_data: *mut c_void,
        pub m_packet_description_capacity: u32,
        pub m_packet_descriptions: *mut c_void,
        pub m_packet_description_count: u32,
    }

    #[link(name = "AudioToolbox", kind = "framework")]
    unsafe extern "C" {
        pub fn AudioQueueNewOutput(
            in_format: *const AudioStreamBasicDescription,
            in_callback_proc: AudioQueueOutputCallback,
            in_user_data: *mut c_void,
            in_callback_run_loop: *mut c_void,
            in_callback_run_loop_mode: *mut c_void,
            in_flags: u32,
            out_aq: *mut AudioQueueRef,
        ) -> OSStatus;
        pub fn AudioQueueAllocateBuffer(
            in_aq: AudioQueueRef,
            in_buffer_byte_size: u32,
            out_buffer: *mut AudioQueueBufferRef,
        ) -> OSStatus;
        pub fn AudioQueueEnqueueBuffer(
            in_aq: AudioQueueRef,
            in_buffer: AudioQueueBufferRef,
            in_num_packet_descs: u32,
            in_packet_descs: *const c_void,
        ) -> OSStatus;
        pub fn AudioQueueStart(in_aq: AudioQueueRef, in_start_time: *const c_void) -> OSStatus;
        pub fn AudioQueuePause(in_aq: AudioQueueRef) -> OSStatus;
        pub fn AudioQueueStop(in_aq: AudioQueueRef, in_immediate: Boolean) -> OSStatus;
        pub fn AudioQueueDispose(in_aq: AudioQueueRef, in_immediate: Boolean) -> OSStatus;
        pub fn AudioQueueSetParameter(
            in_aq: AudioQueueRef,
            in_param_id: AudioQueueParameterID,
            in_value: AudioQueueParameterValue,
        ) -> OSStatus;
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn macos_aq_callback(
    in_user_data: *mut std::ffi::c_void,
    _in_aq: coreaudio::AudioQueueRef,
    in_buffer: coreaudio::AudioQueueBufferRef,
) {
    if in_user_data.is_null() || in_buffer.is_null() {
        return;
    }
    // SAFETY: `in_user_data` points to the heap-allocated `[AtomicBool; AUDIO_RING_BUFS]` kept alive
    // until after `AudioQueueDispose(queue, 1)` finishes stopping all callbacks; `in_buffer` is an
    // active `AudioQueueBuffer` whose `m_user_data` holds its ring slot index.
    unsafe {
        let slot = (*in_buffer).m_user_data as usize;
        if slot < AUDIO_RING_BUFS {
            let flags = &*(in_user_data.cast::<[AtomicBool; AUDIO_RING_BUFS]>());
            flags[slot].store(true, Ordering::Release);
        }
    }
}

#[cfg(target_os = "macos")]
enum MacAudioMode {
    AudioQueue {
        queue: coreaudio::AudioQueueRef,
        spec: AudioFormatSpec,
    },
    SilentClock {
        spec: AudioFormatSpec,
        notice: String,
    },
}

#[cfg(target_os = "macos")]
fn open_best_audio_queue(done_flags_ptr: *mut std::ffi::c_void) -> MacAudioMode {
    use coreaudio::*;

    let mut last_status: OSStatus = -1;
    for &spec in AUDIO_FORMAT_CANDIDATES {
        let block_align = u32::from(spec.block_align());
        let asbd = AudioStreamBasicDescription {
            m_sample_rate: f64::from(spec.sample_rate),
            m_format_id: K_AUDIO_FORMAT_LINEAR_PCM,
            m_format_flags: K_LINEAR_PCM_FORMAT_FLAG_IS_SIGNED_INTEGER
                | K_LINEAR_PCM_FORMAT_FLAG_IS_PACKED,
            m_bytes_per_packet: block_align,
            m_frames_per_packet: 1,
            m_bytes_per_frame: block_align,
            m_channels_per_frame: u32::from(spec.channels),
            m_bits_per_channel: u32::from(spec.bits_per_sample),
            m_reserved: 0,
        };
        let mut queue: AudioQueueRef = std::ptr::null_mut();
        // SAFETY: `asbd` is fully initialized, `done_flags_ptr` stays valid past `AudioQueueDispose`,
        // and null run-loop instructs CoreAudio to dispatch callbacks on its own internal thread.
        let status = unsafe {
            AudioQueueNewOutput(
                &asbd,
                macos_aq_callback,
                done_flags_ptr,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                &mut queue,
            )
        };
        if status == 0 && !queue.is_null() {
            return MacAudioMode::AudioQueue { queue, spec };
        }
        last_status = status;
    }

    MacAudioMode::SilentClock {
        spec: AudioFormatSpec::DEFAULT_STEREO_44K,
        notice: format!(
            "No active macOS audio output device detected (CoreAudio status {last_status}) — playing in silent mode."
        ),
    }
}

#[cfg(target_os = "macos")]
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
    notice_msg: &std::sync::Mutex<Option<String>>,
) -> Result<(), String> {
    use coreaudio::*;

    let done_flags: Box<[AtomicBool; AUDIO_RING_BUFS]> =
        Box::new(std::array::from_fn(|_| AtomicBool::new(true)));
    let done_flags_ptr = std::ptr::from_ref(done_flags.as_ref())
        .cast_mut()
        .cast::<std::ffi::c_void>();

    let mode = open_best_audio_queue(done_flags_ptr);
    let spec = match &mode {
        MacAudioMode::AudioQueue { spec, .. } => *spec,
        MacAudioMode::SilentClock { spec, notice } => {
            if let Ok(mut guard) = notice_msg.lock() {
                *guard = Some(notice.clone());
            }
            *spec
        }
    };

    let (mut child, mut stdout) =
        match spawn_ffmpeg_pcm_decoder(ffmpeg, audio_path, start_secs, speed, spec) {
            Ok(pair) => pair,
            Err(err) => {
                if let MacAudioMode::AudioQueue { queue, .. } = mode {
                    // SAFETY: `queue` was opened by `AudioQueueNewOutput` and has not started yet.
                    unsafe {
                        let _ = AudioQueueDispose(queue, 1);
                    }
                }
                return Err(err);
            }
        };

    let queue = match mode {
        MacAudioMode::AudioQueue { queue, .. } => queue,
        MacAudioMode::SilentClock { .. } => {
            run_silent_clock_loop(
                stdout,
                start_secs,
                speed,
                spec,
                stop_flag,
                paused_flag,
                position_ms,
            );
            let _ = child.kill();
            let _ = child.wait();
            return Ok(());
        }
    };

    let bytes_per_sec = spec.bytes_per_sec().max(1);
    let frame_align = usize::from(spec.block_align()).max(2);

    let mut buffers: [AudioQueueBufferRef; AUDIO_RING_BUFS] =
        [std::ptr::null_mut(); AUDIO_RING_BUFS];
    for (slot, buf_slot) in buffers.iter_mut().enumerate() {
        let mut buf: AudioQueueBufferRef = std::ptr::null_mut();
        // SAFETY: `queue` is a valid open `AudioQueueRef`.
        let status = unsafe { AudioQueueAllocateBuffer(queue, AUDIO_CHUNK_BYTES as u32, &mut buf) };
        if status != 0 || buf.is_null() {
            let _ = child.kill();
            let _ = child.wait();
            // SAFETY: Disposing the queue immediately also releases any already-allocated buffers.
            unsafe {
                let _ = AudioQueueDispose(queue, 1);
            }
            return Err(format!(
                "Failed to allocate macOS audio buffer (CoreAudio status {status})."
            ));
        }
        // SAFETY: `buf` was just allocated successfully by `AudioQueueAllocateBuffer`.
        unsafe {
            (*buf).m_user_data = slot as *mut std::ffi::c_void;
        }
        *buf_slot = buf;
    }

    let mut staging = [0u8; AUDIO_CHUNK_BYTES];
    let mut last_vol = u32::MAX;
    let mut last_paused = false;
    let mut queue_started = false;
    let mut total_bytes_played: u64 = 0;
    let mut eof = false;
    let mut slot = 0usize;

    while !stop_flag.load(Ordering::Relaxed) {
        let cur_vol = volume_pct.load(Ordering::Relaxed);
        if cur_vol != last_vol {
            let gain = (cur_vol.min(100) as f32) / 100.0;
            // SAFETY: `queue` is a valid open `AudioQueueRef`.
            unsafe {
                let _ = AudioQueueSetParameter(queue, K_AUDIO_QUEUE_PARAM_VOLUME, gain);
            }
            last_vol = cur_vol;
        }

        let is_paused = paused_flag.load(Ordering::Relaxed);
        if is_paused != last_paused {
            // SAFETY: `queue` is a valid open `AudioQueueRef`.
            unsafe {
                if is_paused {
                    let _ = AudioQueuePause(queue);
                } else if queue_started {
                    let _ = AudioQueueStart(queue, std::ptr::null());
                }
            }
            last_paused = is_paused;
        }

        if is_paused {
            std::thread::sleep(Duration::from_millis(25));
            continue;
        }

        if eof {
            let all_done = done_flags.iter().all(|f| f.load(Ordering::Acquire));
            if all_done {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }

        if !done_flags[slot].load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }

        let mut filled = 0usize;
        while filled < AUDIO_CHUNK_BYTES && !stop_flag.load(Ordering::Relaxed) {
            match stdout.read(&mut staging[filled..]) {
                Ok(0) | Err(_) => {
                    eof = true;
                    break;
                }
                Ok(n) => filled += n,
            }
        }

        if filled == 0 {
            continue;
        }

        let aligned = filled - (filled % frame_align);
        if aligned == 0 {
            continue;
        }

        let buf = buffers[slot];
        done_flags[slot].store(false, Ordering::Release);
        // SAFETY: `done_flags[slot]` was `true`, so CoreAudio is not reading `buf`; `aligned <= AUDIO_CHUNK_BYTES == m_audio_data_bytes_capacity`.
        let enqueue_status = unsafe {
            std::ptr::copy_nonoverlapping(staging.as_ptr(), (*buf).m_audio_data, aligned);
            (*buf).m_audio_data_byte_size = aligned as u32;
            AudioQueueEnqueueBuffer(queue, buf, 0, std::ptr::null())
        };
        if enqueue_status != 0 {
            done_flags[slot].store(true, Ordering::Release);
            break;
        }

        if !queue_started {
            // SAFETY: `queue` is valid and now has at least one buffer enqueued.
            let start_status = unsafe { AudioQueueStart(queue, std::ptr::null()) };
            if start_status != 0 {
                break;
            }
            queue_started = true;
        }

        total_bytes_played = total_bytes_played.saturating_add(aligned as u64);
        let decoded_secs = (total_bytes_played as f64) / (bytes_per_sec as f64);
        let media_secs = start_secs + decoded_secs * f64::from(speed);
        position_ms.store((media_secs * 1000.0).round() as u64, Ordering::Relaxed);

        slot = (slot + 1) % AUDIO_RING_BUFS;
    }

    let _ = child.kill();
    let _ = child.wait();

    // SAFETY: `AudioQueueStop(queue, 1)` + `AudioQueueDispose(queue, 1)` synchronously halt all
    // internal callback threads before `done_flags` is dropped at the end of this scope.
    unsafe {
        let _ = AudioQueueStop(queue, 1);
        let _ = AudioQueueDispose(queue, 1);
    }
    drop(done_flags);

    Ok(())
}

#[cfg(all(not(windows), not(target_os = "macos")))]
#[allow(clippy::too_many_arguments)]
fn run_audio_thread(
    ffmpeg: &Path,
    audio_path: &Path,
    start_secs: f64,
    speed: f32,
    stop_flag: &AtomicBool,
    paused_flag: &AtomicBool,
    _volume_pct: &AtomicU32,
    position_ms: &AtomicU64,
    notice_msg: &std::sync::Mutex<Option<String>>,
) -> Result<(), String> {
    let spec = AudioFormatSpec::DEFAULT_STEREO_44K;
    if let Ok(mut guard) = notice_msg.lock() {
        *guard = Some("Playing in silent mode on this platform.".into());
    }
    let (mut child, stdout) =
        spawn_ffmpeg_pcm_decoder(ffmpeg, audio_path, start_secs, speed, spec)?;
    run_silent_clock_loop(
        stdout,
        start_secs,
        speed,
        spec,
        stop_flag,
        paused_flag,
        position_ms,
    );
    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_audio_format_specs_and_device_candidates() {
        let stereo_44k = AudioFormatSpec::DEFAULT_STEREO_44K;
        assert_eq!(stereo_44k.block_align(), 4);
        assert_eq!(stereo_44k.bytes_per_sec(), 176_400);

        let stereo_48k = AUDIO_FORMAT_CANDIDATES[1];
        assert_eq!(stereo_48k.sample_rate, 48_000);
        assert_eq!(stereo_48k.bytes_per_sec(), 192_000);

        assert_eq!(candidate_wave_device_ids(0), vec![0xFFFF_FFFF]);
        assert_eq!(candidate_wave_device_ids(2), vec![0xFFFF_FFFF, 0, 1]);
    }

    #[test]
    fn plays_synthetic_audio_and_advances_playback_clock() {
        let tools = crate::media::discover_tools("", "", "");
        let Some(ffmpeg) = tools.ffmpeg else {
            return;
        };
        let dir = tempfile::tempdir().expect("temp dir");
        let wav_path = dir.path().join("tone.wav");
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
                "sine=frequency=440:duration=1.5",
            ])
            .arg(&wav_path)
            .status()
            .expect("generate synthetic wav");
        assert!(status.success(), "ffmpeg failed to generate synthetic wav");

        // Volume 0 keeps test runs silent while exercising the real OS audio output queue.
        let player = LiveAudioPlayer::start(ffmpeg, wav_path, 0.0, 1.0, 0);
        let deadline = Instant::now() + Duration::from_secs(8);
        while Instant::now() < deadline {
            if player.current_secs() > 0.15 {
                break;
            }
            if player.is_ended() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }

        assert!(
            player.take_error().is_none(),
            "audio playback reported an unexpected error"
        );
        assert!(
            player.current_secs() > 0.15,
            "audio playback position did not advance (pos={:.3}s, ended={})",
            player.current_secs(),
            player.is_ended()
        );

        player.set_paused(true);
        assert!(player.is_paused());
        std::thread::sleep(Duration::from_millis(80));
        let paused_pos = player.current_secs();
        std::thread::sleep(Duration::from_millis(120));
        assert!(
            (player.current_secs() - paused_pos).abs() < 0.05,
            "playback position kept advancing while paused"
        );

        player.stop();
    }
}
