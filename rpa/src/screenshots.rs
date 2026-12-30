//! Captures fresh native Desktop (`doclip-desktop.exe`) screenshots against an isolated
//! AI-generated demo sandbox (using the AI scene images in `site/public/images/scenes/`).

use std::collections::HashMap;
use std::fs;
use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use serde_json::json;

use crate::driver::{Driver, InputMode, any, button, field};
use crate::sandbox::{Binaries, Sandbox};
use crate::win32;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DEMO_USER: &str = "demo";
const DEMO_PASS: &str = "Demo-Clips-2026!";

struct DemoClip {
    name: &'static str,
    scene: &'static str,
    duration_secs: u32,
    vault_key: &'static str,
    category: &'static str,
}

const DEMO_CLIPS: &[DemoClip] = &[
    DemoClip {
        name: "citrus_splash",
        scene: "wall-13.webp",
        duration_secs: 25,
        vault_key: "food",
        category: "FOOD",
    },
    DemoClip {
        name: "ramen_steam",
        scene: "cover-food.webp",
        duration_secs: 30,
        vault_key: "food",
        category: "FOOD",
    },
    DemoClip {
        name: "sunset_skate",
        scene: "wall-8.webp",
        duration_secs: 48,
        vault_key: "sports",
        category: "SPORTS",
    },
    DemoClip {
        name: "surf_barrel",
        scene: "cover-sports.webp",
        duration_secs: 35,
        vault_key: "sports",
        category: "SPORTS",
    },
    DemoClip {
        name: "alpine_sunrise",
        scene: "cover-travel.webp",
        duration_secs: 40,
        vault_key: "travel",
        category: "TRAVEL",
    },
    DemoClip {
        name: "snow_fox_leap",
        scene: "agent-clip.webp",
        duration_secs: 45,
        vault_key: "travel",
        category: "TRAVEL",
    },
    DemoClip {
        name: "stage_lights",
        scene: "wall-4.webp",
        duration_secs: 52,
        vault_key: "music",
        category: "MUSIC",
    },
    DemoClip {
        name: "underwater_dance",
        scene: "cover-music.webp",
        duration_secs: 42,
        vault_key: "music",
        category: "MUSIC",
    },
    DemoClip {
        name: "chrome_editorial",
        scene: "cover-fashion.webp",
        duration_secs: 38,
        vault_key: "studio_nova/fashion",
        category: "FASHION",
    },
    DemoClip {
        name: "neon_night_walk",
        scene: "wall-6.webp",
        duration_secs: 96,
        vault_key: "studio_nova/fashion",
        category: "FASHION",
    },
    DemoClip {
        name: "helmet_reflection",
        scene: "part-2.webp",
        duration_secs: 45,
        vault_key: "studio_nova/cinematic",
        category: "CINEMATIC",
    },
    DemoClip {
        name: "astronaut_bloom",
        scene: "clip.webp",
        duration_secs: 150,
        vault_key: "studio_nova/cinematic",
        category: "CINEMATIC",
    },
];

fn ffmpeg_cmd() -> std::ffi::OsString {
    std::env::var_os("DOCLIP_FFMPEG").unwrap_or_else(|| "ffmpeg".into())
}

fn run_ffmpeg(args: &[String]) -> Result<()> {
    let output = Command::new(ffmpeg_cmd())
        .arg("-v")
        .arg("error")
        .arg("-y")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .context("FFmpeg not available on PATH")?;
    if !output.status.success() {
        bail!(
            "ffmpeg failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

fn video_encoder() -> &'static str {
    let output = Command::new(ffmpeg_cmd())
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

fn make_square_cover(src_webp: &Path, dst_png: &Path) -> Result<()> {
    run_ffmpeg(&[
        "-i".into(),
        src_webp.to_string_lossy().into_owned(),
        "-vf".into(),
        "scale=512:512:force_original_aspect_ratio=increase,crop=512:512".into(),
        "-frames:v".into(),
        "1".into(),
        dst_png.to_string_lossy().into_owned(),
    ])
}

fn make_demo_video(
    src_webp: &Path,
    dst_mp4: &Path,
    duration_secs: u32,
    encoder: &str,
) -> Result<()> {
    if dst_mp4.is_file() {
        return Ok(());
    }
    let dur = duration_secs.to_string();
    let mut args = vec![
        "-loop".into(),
        "1".into(),
        "-framerate".into(),
        "2".into(),
        "-i".into(),
        src_webp.to_string_lossy().into_owned(),
        "-f".into(),
        "lavfi".into(),
        "-i".into(),
        "sine=frequency=440:sample_rate=44100".into(),
        "-t".into(),
        dur,
        "-vf".into(),
        "scale=1280:720:force_original_aspect_ratio=increase,crop=1280:720,format=yuv420p".into(),
        "-r".into(),
        "2".into(),
        "-c:v".into(),
        encoder.into(),
        "-c:a".into(),
        "aac".into(),
        "-b:a".into(),
        "64k".into(),
        "-shortest".into(),
        "-movflags".into(),
        "+faststart".into(),
    ];
    if encoder == "libx264" {
        args.extend([
            "-preset".into(),
            "ultrafast".into(),
            "-tune".into(),
            "stillimage".into(),
        ]);
    }
    args.push(dst_mp4.to_string_lossy().into_owned());
    run_ffmpeg(&args)
}

fn capture_png(window: isize, tmp_dir: &Path, out_png: &Path) -> Result<()> {
    let bmp = tmp_dir.join("shot.bmp");
    win32::screenshot(window, &bmp)?;
    run_ffmpeg(&[
        "-i".into(),
        bmp.to_string_lossy().into_owned(),
        out_png.to_string_lossy().into_owned(),
    ])?;
    let _ = fs::remove_file(&bmp);
    println!("  captured {}", out_png.display());
    Ok(())
}

fn resize_to_client(window: isize, target_w: i32, target_h: i32) {
    win32::resize(window, target_w, target_h);
    std::thread::sleep(Duration::from_millis(300));
    let (cw, ch) = win32::client_size(window);
    if cw > 0 && ch > 0 {
        let dx = target_w - cw;
        let dy = target_h - ch;
        win32::resize(window, target_w + dx, target_h + dy);
        std::thread::sleep(Duration::from_millis(450));
    }
}

pub fn capture_all(repo: &Path, binaries: Binaries, out_dir: &Path) -> Result<()> {
    win32::set_dpi_aware();
    fs::create_dir_all(out_dir)?;

    let scenes_dir = repo.join("site/public/images/scenes");
    if !scenes_dir.is_dir() {
        bail!("AI scenes directory not found at {}", scenes_dir.display());
    }

    let mut sandbox = Sandbox::start(binaries)?;
    let media_cache = std::env::temp_dir()
        .join("doclip-rpa")
        .join("demo-screenshots-cache-v1");
    fs::create_dir_all(&media_cache)?;

    let encoder = video_encoder();
    println!("Synthesizing 12 AI-generated demo videos (encoder: {encoder})...");
    let mut clip_paths: Vec<(&DemoClip, PathBuf)> = Vec::with_capacity(DEMO_CLIPS.len());
    for clip in DEMO_CLIPS {
        let src = scenes_dir.join(clip.scene);
        let dst = media_cache.join(format!("{}.mp4", clip.name));
        make_demo_video(&src, &dst, clip.duration_secs, encoder)?;
        clip_paths.push((clip, dst));
    }

    let covers = [
        ("food", "cover-food.webp"),
        ("music", "cover-music.webp"),
        ("sports", "cover-sports.webp"),
        ("travel", "cover-travel.webp"),
        ("studio_nova/cinematic", "cover-cinematic.webp"),
        ("studio_nova/fashion", "cover-fashion.webp"),
    ];
    let mut cover_paths: HashMap<&str, PathBuf> = HashMap::new();
    for (vault_key, scene) in covers {
        let dst = media_cache.join(format!("cover_{}.png", vault_key.replace('/', "_")));
        if !dst.is_file() {
            make_square_cover(&scenes_dir.join(scene), &dst)?;
        }
        cover_paths.insert(vault_key, dst);
    }

    // Step 1: First-run account creation as `demo`
    println!("Booting isolated DoClip Desktop to create demo account...");
    let stop = Arc::new(AtomicBool::new(false));
    let window = sandbox.open_app(&[])?;
    resize_to_client(window, 1366, 705);
    let mut ui = Driver::new(
        window,
        InputMode::Background,
        Duration::from_millis(120),
        stop.clone(),
    )?;
    ui.fill(&field("Username"), DEMO_USER)?;
    ui.fill(&field("Password"), DEMO_PASS)?;
    ui.click(&button("Create account"))?;
    ui.wait(&button("Enter DoClip"))?;
    ui.click(&button("Enter DoClip"))?;
    ui.wait(&any("Library").in_sidebar())?;
    sandbox.close_app();

    // Step 2: Seed clean English demo vaults, covers, categories & clips via MCP
    println!("Seeding AI demo library via MCP...");
    let existing_vaults = sandbox.mcp("list_vaults", json!({}))?;
    if let Some(arr) = existing_vaults["vaults"].as_array() {
        for v in arr {
            if let Some(id) = v["id"].as_i64() {
                let _ = sandbox.mcp("delete_vault", json!({ "vault_id": id }));
            }
        }
    }

    let mut cat_ids: HashMap<&str, i64> = HashMap::new();
    for cat in [
        "MUSIC",
        "TRAVEL",
        "SPORTS",
        "FOOD",
        "CINEMATIC",
        "FASHION",
        "STUDIO NOVA",
    ] {
        let res = sandbox.mcp("create_category", json!({ "name": cat }))?;
        let id = res["category"]["id"]
            .as_i64()
            .or_else(|| res["id"].as_i64())
            .with_context(|| format!("create_category {cat} returned {res}"))?;
        cat_ids.insert(cat, id);
    }

    let mut vault_ids: HashMap<&str, i64> = HashMap::new();
    for name in ["food", "music", "sports", "travel", "studio_nova"] {
        let res = sandbox.mcp("create_vault", json!({ "name": name }))?;
        let id = res["vault"]["id"]
            .as_i64()
            .or_else(|| res["id"].as_i64())
            .with_context(|| format!("create_vault {name} returned {res}"))?;
        vault_ids.insert(name, id);
    }
    let parent_id = vault_ids["studio_nova"];
    for (key, name) in [
        ("studio_nova/cinematic", "cinematic"),
        ("studio_nova/fashion", "fashion"),
    ] {
        let res = sandbox.mcp(
            "create_vault",
            json!({ "name": name, "parent_vault_id": parent_id }),
        )?;
        let id = res["vault"]["id"]
            .as_i64()
            .or_else(|| res["id"].as_i64())
            .with_context(|| format!("create_vault {key} returned {res}"))?;
        vault_ids.insert(key, id);
    }

    for (key, cover) in &cover_paths {
        if let Some(&vid) = vault_ids.get(key) {
            let _ = sandbox.mcp(
                "set_playlist_cover",
                json!({ "vault_id": vid, "image_path": cover.to_string_lossy() }),
            );
        }
    }

    for (clip, path) in &clip_paths {
        let vid = vault_ids[clip.vault_key];
        let cid = cat_ids[clip.category];
        sandbox.mcp(
            "upload_local_media",
            json!({
                "file_path": path.to_string_lossy(),
                "custom_name": clip.name,
                "vault_id": vid,
                "category_id": cid,
            }),
        )?;
    }

    // Step 3: Relaunch Desktop app, sign in as `demo`, capture all 8 v0.20.0 screens
    println!("Launching DoClip Desktop v0.20.0 to capture screenshots...");
    let window = sandbox.open_app(&[])?;
    resize_to_client(window, 1366, 705);
    let mut ui = Driver::new(
        window,
        InputMode::Background,
        Duration::from_millis(180),
        stop,
    )?;

    if ui.has(&button("Sign in")) {
        ui.fill(&field("Username"), DEMO_USER)?;
        ui.fill(&field("Password"), DEMO_PASS)?;
        ui.click(&button("Sign in"))?;
    }
    ui.wait(&any("Library").in_sidebar())?;
    ui.pause(Duration::from_millis(1200))?;

    let tmp_dir = sandbox.dir.clone();

    // 1. doclip-library.png (astronaut_bloom selected)
    if ui.has(&any("astronaut_bloom")) {
        let _ = ui.click(&any("astronaut_bloom"));
        ui.pause(Duration::from_millis(900))?;
    }
    capture_png(window, &tmp_dir, &out_dir.join("doclip-library.png"))?;

    // 2. doclip-home.png (neon_night_walk selected & playing)
    if ui.has(&any("neon_night_walk")) {
        let _ = ui.click(&any("neon_night_walk"));
        ui.pause(Duration::from_millis(500))?;
    }
    if ui.has_enabled(&button("Play")) {
        let _ = ui.click(&button("Play"));
        ui.pause(Duration::from_millis(1500))?;
    }
    capture_png(window, &tmp_dir, &out_dir.join("doclip-home.png"))?;

    // 3. doclip-download.png (Download screen with floating mini-player)
    ui.click(&any("Download").in_sidebar())?;
    ui.pause(Duration::from_millis(900))?;
    capture_png(window, &tmp_dir, &out_dir.join("doclip-download.png"))?;

    // Close floating mini-player before capturing other screens
    if ui.has_enabled(&button("Close").on_screen().right_of(900)) {
        let _ = ui.click(&button("Close").on_screen().right_of(900));
        ui.pause(Duration::from_millis(400))?;
    }

    // 4. doclip-editor.png (Edit Video with astronaut_bloom + 9:16 crop box)
    ui.click(&any("Edit Video").in_sidebar())?;
    ui.pause(Duration::from_millis(700))?;
    if ui.has_enabled(&button("Change video")) {
        let _ = ui.click(&button("Change video"));
        ui.pause(Duration::from_millis(400))?;
    }
    if ui.has(&any("astronaut_bloom")) {
        let _ = ui.click(&any("astronaut_bloom"));
        ui.pause(Duration::from_millis(1200))?;
    }
    if ui.has_enabled(&button("9:16")) {
        let _ = ui.click(&button("9:16"));
        ui.pause(Duration::from_millis(500))?;
    }
    capture_png(window, &tmp_dir, &out_dir.join("doclip-editor.png"))?;

    // 5. doclip-reels-mobile.png (60 Seconds with astronaut_bloom 3 parts)
    ui.click(&any("60 Seconds").in_sidebar())?;
    ui.pause(Duration::from_millis(700))?;
    if ui.has_enabled(&button("Change video")) {
        let _ = ui.click(&button("Change video"));
        ui.pause(Duration::from_millis(400))?;
    }
    if ui.has(&any("astronaut_bloom")) {
        let _ = ui.click(&any("astronaut_bloom"));
        ui.pause(Duration::from_millis(1200))?;
    }
    capture_png(window, &tmp_dir, &out_dir.join("doclip-reels-mobile.png"))?;

    // 6. doclip-convert.png (NEW v0.20.0 Convert screen)
    ui.click(&any("Convert").in_sidebar())?;
    ui.pause(Duration::from_millis(800))?;
    capture_png(window, &tmp_dir, &out_dir.join("doclip-convert.png"))?;

    // 7. doclip-transcribe.png (NEW v0.20.0 Transcribe screen)
    ui.click(&any("Transcribe").in_sidebar())?;
    ui.pause(Duration::from_millis(800))?;
    capture_png(window, &tmp_dir, &out_dir.join("doclip-transcribe.png"))?;

    // 8. doclip-learn.png (Learn screen)
    ui.click(&any("Learn").in_sidebar())?;
    ui.pause(Duration::from_millis(800))?;
    capture_png(window, &tmp_dir, &out_dir.join("doclip-learn.png"))?;

    sandbox.close_app();
    println!(
        "All 8 DoClip v0.20.0 desktop screenshots saved to {}",
        out_dir.display()
    );
    Ok(())
}
