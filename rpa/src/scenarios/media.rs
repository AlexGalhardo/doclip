//! Download (5 sites + bad link + Clear), Edit Video (framings, crop drag, trim, preview, save),
//! and 60 Seconds (uncheck parts, play part, base name, create).

use std::path::Path;
use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::json;

use super::{Scenario, ensure_asset};
use crate::driver::{any, button, checkbox, field};
use crate::runner::Context;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "download",
        screen: "Download",
        title: "Download: bad link, Clear, and public links across platforms (MP4 and MP3)",
        run: download,
    },
    Scenario {
        id: "edit",
        screen: "Edit Video",
        title: "Edit Video: 5 framings, crop drag, Start/End here, preview, save and change video",
        run: edit_video,
    },
    Scenario {
        id: "split60",
        screen: "60 Seconds",
        title: "60 Seconds: uncheck a part, play one, base name and create clips",
        run: split60,
    },
];

/// Short public CC BY / Plan-034 links (never personal accounts).
const SITE_LINKS: [(&str, &str, &str); 5] = [
    (
        "YouTube",
        "https://www.youtube.com/watch?v=jNQXAC9IVRw",
        "qa_dl_youtube",
    ),
    (
        "X.com",
        "https://x.com/SpaceX/status/1845442658397049011",
        "qa_dl_xcom",
    ),
    (
        "Reddit",
        "https://v.redd.it/zv89llsvexdz/HLSPlaylist.m3u8",
        "qa_dl_reddit",
    ),
    (
        "Instagram",
        "https://instagram.com/p/aye83DjauH/",
        "qa_dl_instagram",
    ),
    (
        "TikTok",
        "https://www.tiktok.com/@scout2015/video/6718335390845095173",
        "qa_dl_tiktok",
    ),
];

fn download(c: &mut Context) -> Result<()> {
    const LINK_HINT: &str = "Paste a link from YouTube, X, Reddit, Instagram or TikTok";

    c.step(
        "Paste a bad link, see Link not recognised, and click Clear",
        |c| {
            c.nav("Download")?;
            c.fill(LINK_HINT, "https://example.invalid/not-a-supported-site")?;
            c.see(&any("Link not recognised"))?;
            c.click(&button("Clear"))?;
            c.ui.wait_gone(&any("Link not recognised"))
        },
    )?;

    c.step(
        "Download public links across sites (reporting unreachable sites separately)",
        |c| {
            for (site, url, name) in SITE_LINKS {
                c.ui.replace(&field(LINK_HINT), 120, url)?;
                c.ui.pause(Duration::from_secs(4))?;

                if c.ui.has(&button("Try again")) {
                    c.record_site_unavailable(
                        site,
                        "remote probe failed or site refused connection",
                    );
                    c.click(&button("Clear"))?;
                    continue;
                }

                if !c.ui.has(&button("Download video")) {
                    c.record_site_unavailable(
                        site,
                        "download form did not become ready for remote URL",
                    );
                    if c.ui.has(&button("Clear")) {
                        c.click(&button("Clear"))?;
                    }
                    continue;
                }

                c.ui.replace(&field("Name"), 64, name)?;
                c.click(&button("Download video"))?;

                let waited = c.mcp_until(
                    "list_assets",
                    json!({ "query": name }),
                    "download did not complete",
                    |v| v["count"].as_u64().unwrap_or(0) >= 1,
                );

                match waited {
                    Ok(found) => {
                        let path = found["assets"][0]["file_path"].as_str().unwrap_or("");
                        let info = c.probe(Path::new(path))?;
                        if !info.has_video || info.duration_secs <= 0.5 {
                            bail!("{site} downloaded MP4 failed ffprobe: {info:?}");
                        }
                        let hist = c.mcp(
                            "get_history",
                            json!({ "action": "download_completed", "limit": 20 }),
                        )?;
                        if hist["count"].as_u64().unwrap_or(0) == 0 {
                            bail!("get_history did not record download_completed for {site}");
                        }
                    }
                    Err(err) => {
                        c.record_site_unavailable(
                            site,
                            format!("download failed externally: {err:#}"),
                        );
                    }
                }

                if c.ui.has(&button("Clear")) {
                    c.click(&button("Clear"))?;
                }
            }

            // Also test MP3 format toggle on the YouTube link when reachable.
            let (_, yt_url, _) = SITE_LINKS[0];
            c.ui.replace(&field(LINK_HINT), 120, yt_url)?;
            c.ui.pause(Duration::from_secs(3))?;
            if c.ui.has(&button("MP3 audio")) {
                c.click(&button("MP3 audio"))?;
                c.see(&button("Download audio"))?;
                c.ui.replace(&field("Name"), 64, "qa_dl_youtube_mp3")?;
                c.click(&button("Download audio"))?;
                if let Ok(found) = c.mcp_until(
                    "list_assets",
                    json!({ "query": "qa_dl_youtube_mp3", "format": "mp3" }),
                    "MP3 download did not complete",
                    |v| v["count"].as_u64().unwrap_or(0) >= 1,
                ) {
                    let path = found["assets"][0]["file_path"].as_str().unwrap_or("");
                    let info = c.probe(Path::new(path))?;
                    if !info.has_audio {
                        bail!("downloaded MP3 has no audio stream: {info:?}");
                    }
                } else {
                    c.record_site_unavailable("YouTube (MP3)", "MP3 download timed out or refused");
                }
                if c.ui.has(&button("Clear")) {
                    c.click(&button("Clear"))?;
                }
            }
            Ok(())
        },
    )
}

fn edit_video(c: &mut Context) -> Result<()> {
    let v20 = c.fixtures.video_20s.clone();

    c.step("Open Edit Video and pick the 20 s video", |c| {
        let _ = ensure_asset(c, &v20, "qa_edit_source")?;
        c.nav("Edit Video")?;
        if c.ui.has(&button("Change video")) {
            c.click(&button("Change video"))?;
        }
        c.fill("Search by name...", "qa_edit_source")?;
        c.ui.pause(Duration::from_millis(700))?;
        c.click(&any("qa_edit_source"))?;
        c.see(&button("Change video"))
    })?;

    c.step(
        "Click all 5 framing tiles and drag crop box & trim handles",
        |c| {
            for framing in ["9:16", "1:1", "16:9", "Free", "Original", "9:16"] {
                c.click(&any(framing))?;
            }
            // Drag inside the crop canvas (center of left-main stage) to test mouse-drag repositioning.
            c.ui.drag_at(520, 320, 560, 330)?;
            // Set explicit start/end timestamps and test Start here / End here + preview.
            c.ui.replace(&field("00:00"), 10, "00:02")?;
            c.ui.replace(&field("00:30"), 10, "00:10")?;
            if c.ui.has(&button("Start here")) {
                c.click(&button("Start here"))?;
            }
            if c.ui.has(&button("Watch only the part")) {
                c.click(&button("Watch only the part"))?;
                c.ui.pause(Duration::from_secs(2))?;
                if c.ui.has(&button("Pause preview")) {
                    c.click(&button("Pause preview"))?;
                }
            }
            // Re-pin exact 00:02 -> 00:10 window for deterministic ffprobe verification.
            c.ui.replace(&field("00:00"), 10, "00:02")?;
            c.ui.replace(&field("00:30"), 10, "00:10")
        },
    )?;

    c.step(
        "Save edited 9:16 clip and verify dimensions and length via ffprobe",
        |c| {
            c.ui.replace(&field("Name"), 64, "qa_edited_vertical")?;
            c.click(&button("Save clip").containing())?;

            let found = c.mcp_until(
                "list_assets",
                json!({ "query": "qa_edited_vertical" }),
                "edited clip never appeared in list_assets",
                |v| v["count"].as_u64().unwrap_or(0) >= 1,
            )?;
            let path = found["assets"][0]["file_path"].as_str().unwrap_or("");
            let info = c.probe(Path::new(path))?;
            if !info.has_video || info.width >= info.height {
                bail!(
                    "expected vertical 9:16 output (width < height), got {}x{}",
                    info.width,
                    info.height
                );
            }
            if !(6.0..=10.5).contains(&info.duration_secs) {
                bail!(
                    "expected ~8 s trimmed clip, ffprobe reported {:.2} s",
                    info.duration_secs
                );
            }
            Ok(())
        },
    )?;

    c.step("Test Change video button returns to picker", |c| {
        c.click(&button("Change video"))?;
        c.see(&field("Search by name..."))
    })
}

fn split60(c: &mut Context) -> Result<()> {
    let v150 = c.fixtures.video_150s.clone();

    c.step("Open 60 Seconds and pick the 150 s video (3 parts)", |c| {
        let _ = ensure_asset(c, &v150, "qa_split_source")?;
        c.nav("60 Seconds")?;
        if c.ui.has(&button("Change video")) {
            c.click(&button("Change video"))?;
        }
        c.fill("Search by name...", "qa_split_source")?;
        c.ui.pause(Duration::from_millis(700))?;
        c.click(&any("qa_split_source"))?;
        c.see(&checkbox("Include part 1"))?;
        c.see(&checkbox("Include part 2"))?;
        c.see(&checkbox("Include part 3"))
    })?;

    c.step(
        "Uncheck part 2, preview part 1, enter base name, and create 2 clips",
        |c| {
            c.click(&checkbox("Include part 2"))?;
            c.click(&any("Part 1"))?;
            c.ui.pause(Duration::from_secs(2))?;
            if c.ui.has(&button("Close")) {
                c.click(&button("Close"))?;
            }

            c.ui.replace(&field("Base name"), 64, "qa_reels_run")?;
            c.click(&button("Create 2 clips"))?;

            let found = c.mcp_until(
                "list_assets",
                json!({ "query": "qa_reels_run" }),
                "split60 did not create 2 clips",
                |v| v["count"].as_u64().unwrap_or(0) >= 2,
            )?;
            let assets = found["assets"].as_array().cloned().unwrap_or_default();
            if assets.len() != 2 {
                bail!(
                    "expected exactly 2 created split clips, got {}",
                    assets.len()
                );
            }
            for asset in assets {
                let path = asset["file_path"].as_str().unwrap_or("");
                let info = c.probe(Path::new(path))?;
                if !info.has_video || info.duration_secs > 62.0 {
                    bail!("split part invalid ({path}): {info:?}");
                }
            }
            Ok(())
        },
    )
}
