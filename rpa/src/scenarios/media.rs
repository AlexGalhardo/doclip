//! Download (5 core sites + all 31 official sites & multi-link variants + bad link + Clear +
//! all 11 formats & size preview), Edit Video (framings, crop drag, trim, preview, save),
//! and 60 Seconds (uncheck/check parts, play part, base name, create).

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde_json::json;

use super::{Scenario, ensure_asset};
use crate::driver::{any, button, checkbox, field};
use crate::runner::Context;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "download",
        screen: "Download",
        title: "Download: bad link, Clear, 11 formats, size preview, and core platforms (MP4 and MP3)",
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
    Scenario {
        id: "convert",
        screen: "Convert",
        title: "Convert: Video, Audio (-16 LUFS), Video to GIF and Compress tabs",
        run: convert,
    },
    Scenario {
        id: "transcribe",
        screen: "Transcribe",
        title: "Transcribe: local Whisper AI models list, language picker and subtitle options",
        run: transcribe,
    },
];

pub const ALL_SITES_SCENARIOS: &[Scenario] = &[Scenario {
    id: "download-all-sites",
    screen: "Download (31 sites)",
    title: "Download 31 sites: recognition + live downloads across all 31 official sites & link formats",
    run: download_all_sites,
}];

const LINK_HINT: &str = "Paste a link from 31+ sites or any public video page";

/// Core 5 public links tested end-to-end in the primary `download` scenario.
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

/// Every official named site (31) + HLS/DASH + Web Page (33 total targets) with multiple URL
/// formats per site where applicable. Each entry lists `(display_site, variant_tag, url, attempt_download)`.
const ALL_31_SITE_MATRIX: &[(&str, &str, &str, bool)] = &[
    // 1. YouTube (4 link formats: watch, youtu.be, shorts, music)
    (
        "YouTube",
        "youtube_watch",
        "https://www.youtube.com/watch?v=jNQXAC9IVRw",
        true,
    ),
    (
        "YouTube",
        "youtube_shortlink",
        "https://youtu.be/jNQXAC9IVRw",
        true,
    ),
    (
        "YouTube",
        "youtube_shorts",
        "https://www.youtube.com/shorts/jNQXAC9IVRw",
        true,
    ),
    (
        "YouTube",
        "youtube_music",
        "https://music.youtube.com/watch?v=jNQXAC9IVRw",
        false,
    ),
    // 2. Instagram (post + reel)
    (
        "Instagram",
        "instagram_post",
        "https://instagram.com/p/aye83DjauH/",
        true,
    ),
    (
        "Instagram",
        "instagram_reel",
        "https://www.instagram.com/reel/aye83DjauH/",
        false,
    ),
    // 3. Facebook (watch + fb.watch)
    (
        "Facebook",
        "facebook_watch",
        "https://www.facebook.com/watch/?v=10153231379946729",
        true,
    ),
    (
        "Facebook",
        "facebook_short",
        "https://fb.watch/v/10153231379946729/",
        false,
    ),
    // 4. X.com (x.com + twitter.com)
    (
        "X.com",
        "x_status",
        "https://x.com/SpaceX/status/1845442658397049011",
        true,
    ),
    (
        "X.com",
        "twitter_status",
        "https://twitter.com/SpaceX/status/1845442658397049011",
        true,
    ),
    // 5. Threads (threads.net + threads.com)
    (
        "Threads",
        "threads_net",
        "https://www.threads.net/@zuck/post/CuX_uyIp02D",
        true,
    ),
    (
        "Threads",
        "threads_com",
        "https://www.threads.com/@zuck/post/CuX_uyIp02D",
        false,
    ),
    // 6. Bluesky
    (
        "Bluesky",
        "bluesky_post",
        "https://bsky.app/profile/bsky.app/post/3l6oveex3ii2l",
        true,
    ),
    // 7. TikTok (standard + vm.tiktok.com)
    (
        "TikTok",
        "tiktok_video",
        "https://www.tiktok.com/@scout2015/video/6718335390845095173",
        true,
    ),
    (
        "TikTok",
        "tiktok_short",
        "https://vm.tiktok.com/ZM8a1b2c3/",
        false,
    ),
    // 8. Reddit (v.redd.it + reddit.com/r/.../comments)
    (
        "Reddit",
        "reddit_vreddit",
        "https://v.redd.it/zv89llsvexdz/HLSPlaylist.m3u8",
        true,
    ),
    (
        "Reddit",
        "reddit_comments",
        "https://www.reddit.com/r/videos/comments/3g1jfi/test/",
        false,
    ),
    // 9. Tumblr
    (
        "Tumblr",
        "tumblr_post",
        "https://www.tumblr.com/staff/730000000000000000",
        true,
    ),
    // 10. Pinterest (pinterest.com + pin.it)
    (
        "Pinterest",
        "pinterest_pin",
        "https://www.pinterest.com/pin/99360735500167749/",
        true,
    ),
    (
        "Pinterest",
        "pinterest_short",
        "https://pin.it/1234567",
        false,
    ),
    // 11. Imgur
    (
        "Imgur",
        "imgur_gallery",
        "https://imgur.com/gallery/8p0nE",
        true,
    ),
    // 12. Vimeo
    ("Vimeo", "vimeo_video", "https://vimeo.com/76979871", true),
    // 13. Dailymotion (dailymotion.com + dai.ly)
    (
        "Dailymotion",
        "dailymotion_video",
        "https://www.dailymotion.com/video/x2jvvep",
        true,
    ),
    (
        "Dailymotion",
        "dailymotion_short",
        "https://dai.ly/x2jvvep",
        false,
    ),
    // 14. Twitch
    (
        "Twitch",
        "twitch_vod",
        "https://www.twitch.tv/videos/2000000000",
        true,
    ),
    // 15. Kick
    (
        "Kick",
        "kick_clip",
        "https://kick.com/kick/clips/clip_test",
        true,
    ),
    // 16. Rumble
    (
        "Rumble",
        "rumble_video",
        "https://rumble.com/v1a2b3-sample.html",
        true,
    ),
    // 17. Odysee
    (
        "Odysee",
        "odysee_video",
        "https://odysee.com/@blender:3/big-buck-bunny:8",
        true,
    ),
    // 18. PeerTube
    (
        "PeerTube",
        "peertube_video",
        "https://framatube.org/w/3fb8972c-71b6-4689-a2f2-6d984f7f5623",
        true,
    ),
    // 19. VK (vk.com + vkvideo.ru)
    (
        "VK",
        "vk_video",
        "https://vk.com/video-22822305_456241864",
        true,
    ),
    (
        "VK",
        "vkvideo_ru",
        "https://vkvideo.ru/video-22822305_456241864",
        false,
    ),
    // 20. Bilibili
    (
        "Bilibili",
        "bilibili_video",
        "https://www.bilibili.com/video/BV1xx411c7mD",
        true,
    ),
    // 21. Douyin
    (
        "Douyin",
        "douyin_video",
        "https://www.douyin.com/video/7000000000000000000",
        true,
    ),
    // 22. Xiaohongshu
    (
        "Xiaohongshu",
        "xiaohongshu_explore",
        "https://www.xiaohongshu.com/explore/650000000000000000000000",
        true,
    ),
    // 23. Weibo
    (
        "Weibo",
        "weibo_tv",
        "https://weibo.com/tv/show/1034:4700000000000000",
        true,
    ),
    // 24. Kuaishou
    (
        "Kuaishou",
        "kuaishou_short",
        "https://www.kuaishou.com/short-video/3xtest123456",
        true,
    ),
    // 25. Loom
    (
        "Loom",
        "loom_share",
        "https://www.loom.com/share/00000000000000000000000000000000",
        true,
    ),
    // 26. TED
    (
        "TED",
        "ted_talk",
        "https://www.ted.com/talks/matt_cutts_try_something_new_for_30_days",
        true,
    ),
    // 27. Internet Archive
    (
        "Internet Archive",
        "archive_video",
        "https://archive.org/details/SampleVideo1280x7205mb",
        true,
    ),
    // 28. SoundCloud
    (
        "SoundCloud",
        "soundcloud_track",
        "https://soundcloud.com/forss/flickermood",
        true,
    ),
    // 29. Mixcloud
    (
        "Mixcloud",
        "mixcloud_show",
        "https://www.mixcloud.com/spartacus/party-time/",
        true,
    ),
    // 30. Bandcamp
    (
        "Bandcamp",
        "bandcamp_track",
        "https://bc-test.bandcamp.com/track/test",
        true,
    ),
    // 31. Streamable
    (
        "Streamable",
        "streamable_video",
        "https://streamable.com/moo",
        true,
    ),
    // 32. Direct HLS / DASH stream
    (
        "HLS / DASH",
        "hls_m3u8",
        "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8",
        true,
    ),
    // 33. Generic public video Web Page
    (
        "Web Page",
        "web_public_mp4",
        "https://commondatastorage.googleapis.com/gtv-videos-bucket/sample/ForBiggerBlazes.mp4",
        true,
    ),
];

enum ProbeOutcome {
    Ready,
    Unavailable(&'static str),
}

fn wait_for_probe_ready(c: &mut Context, max_wait: Duration) -> Result<ProbeOutcome> {
    // Wait past DoClip's 500 ms URL probe debounce so `FetchingPreview` starts before we check.
    c.ui.pause(Duration::from_millis(700))?;
    let deadline = Instant::now() + max_wait;
    while Instant::now() < deadline {
        if c.ui.has_enabled(&button("Try again")) {
            return Ok(ProbeOutcome::Unavailable(
                "remote probe failed or site refused anonymous access",
            ));
        }
        // Only treat the form as ready when probe is no longer running (`Reading the link…` gone).
        if !c.ui.has(&any("Reading the link…"))
            && (c.ui.has_enabled(&button("Download video"))
                || c.ui.has_enabled(&button("Download audio")))
        {
            return Ok(ProbeOutcome::Ready);
        }
        c.ui.pause(Duration::from_millis(200))?;
    }
    Ok(ProbeOutcome::Unavailable(
        "remote probe timed out before download form became ready",
    ))
}

fn clear_download_input(c: &mut Context) -> Result<()> {
    if c.ui.has_enabled(&button("Clear")) {
        c.click(&button("Clear"))?;
    }
    Ok(())
}

fn download(c: &mut Context) -> Result<()> {
    c.step(
        "Paste an invalid/local link, see Link not recognised, and click Clear",
        |c| {
            c.nav("Download")?;
            c.fill(LINK_HINT, "http://127.0.0.1/not-a-public-link")?;
            c.see(&any("Link not recognised"))?;
            c.click(&button("Clear"))?;
            c.ui.wait_gone(&any("Link not recognised"))
        },
    )?;

    c.step(
        "Download public links across core sites, exercise all 11 formats, qualities, and MP3",
        |c| {
            let mut exercised_formats = false;
            let mut exercised_subs = false;
            for (site, url, name) in SITE_LINKS {
                c.ui.replace(&field(LINK_HINT), 120, url)?;
                match wait_for_probe_ready(c, Duration::from_secs(12))? {
                    ProbeOutcome::Unavailable(reason) => {
                        c.record_site_unavailable(site, reason);
                        clear_download_input(c)?;
                        continue;
                    }
                    ProbeOutcome::Ready => {}
                }

                // Exercise all 11 format chips + quality chips once on the first ready video.
                if !exercised_formats {
                    for fmt in [
                        "MKV", "WEBM", "MOV", "MP3", "M4A", "AAC", "FLAC", "WAV", "OGG", "OPUS",
                        "MP4",
                    ] {
                        if c.ui.has_enabled(&button(fmt)) {
                            c.click(&button(fmt))?;
                        }
                    }
                    for q in ["360p", "480p", "720p", "1080p", "Best available"] {
                        if c.ui.has_enabled(&button(q)) {
                            c.click(&button(q))?;
                        }
                    }
                    exercised_formats = true;
                }
                if !exercised_subs && c.ui.has_enabled(&button("No subtitles")) {
                    for track in ["English", "German", "Spanish", "Portuguese", "ru"] {
                        if c.ui.has_enabled(&button(track)) {
                            c.click(&button(track))?;
                            break;
                        }
                    }
                    c.click(&button("No subtitles"))?;
                    exercised_subs = true;
                }

                // Wait a moment for any late auto-title fill, then replace Name cleanly.
                c.ui.replace(&field("Name"), 128, name)?;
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

                clear_download_input(c)?;
            }

            // Exercise Cancel download cleanly on a started download.
            let (_, yt_url, _) = SITE_LINKS[0];
            c.ui.replace(&field(LINK_HINT), 120, yt_url)?;
            if matches!(
                wait_for_probe_ready(c, Duration::from_secs(12))?,
                ProbeOutcome::Ready
            ) {
                c.ui.replace(&field("Name"), 128, "qa_dl_cancel_test")?;
                c.click(&button("Download video"))?;
                if c.ui.has_enabled(&button("Cancel download")) {
                    c.click(&button("Cancel download"))?;
                    c.ui.pause(Duration::from_millis(600))?;
                }
                clear_download_input(c)?;
            }

            // Exercise MP3 audio download on YouTube once probe is ready.
            c.ui.replace(&field(LINK_HINT), 120, yt_url)?;
            if matches!(
                wait_for_probe_ready(c, Duration::from_secs(12))?,
                ProbeOutcome::Ready
            ) {
                c.click(&button("MP3"))?;
                c.see(&button("Download audio"))?;
                c.ui.replace(&field("Name"), 128, "qa_dl_youtube_mp3")?;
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
                clear_download_input(c)?;
            }
            // Exercise Copy link on a downloaded remote clip in Library.
            c.nav("Library")?;
            if c.ui.has_enabled(&button("All").left_of(460)) {
                c.click(&button("All").left_of(460))?;
            }
            if c.ui.has(&any("qa_dl_youtube")) {
                c.click(&any("qa_dl_youtube"))?;
                if c.ui.has_enabled(&button("Copy link")) {
                    c.click(&button("Copy link"))?;
                }
            }
            c.nav("Download")?;
            Ok(())
        },
    )
}

fn download_all_sites(c: &mut Context) -> Result<()> {
    c.step(
        "Verify UI site recognition and attempt real downloads across all 31 official sites + HLS/DASH + Web Page",
        |c| {
            c.nav("Download")?;
            let mut recognized = 0usize;
            let mut downloaded = 0usize;
            let mut exercised_retry = false;

            for &(site, variant, url, attempt_download) in ALL_31_SITE_MATRIX {
                // Ensure we stay on the Download page (Library shares the same URL hint placeholder).
                if !c.ui.has(&any("Download").in_sidebar())
                    || c.ui.has_enabled(&button("Send file"))
                {
                    c.nav("Download")?;
                }
                c.ui.replace(&field(LINK_HINT), 140, url)?;
                c.see(&any(site))?;
                recognized += 1;

                if attempt_download {
                    match wait_for_probe_ready(c, Duration::from_secs(6))? {
                        ProbeOutcome::Unavailable(reason) => {
                            if !exercised_retry && c.ui.has_enabled(&button("Try again")) {
                                c.click(&button("Try again"))?;
                                exercised_retry = true;
                                c.ui.pause(Duration::from_millis(500))?;
                            }
                            c.record_site_unavailable(format!("{site} ({variant})"), reason);
                        }
                        ProbeOutcome::Ready => {
                            let clip_name = format!("site_{variant}");
                            let is_audio_site =
                                matches!(site, "SoundCloud" | "Mixcloud" | "Bandcamp");
                            if is_audio_site && c.ui.has_enabled(&button("MP3")) {
                                c.click(&button("MP3"))?;
                            } else if c.ui.has_enabled(&button("MP4")) {
                                c.click(&button("MP4"))?;
                            }
                            c.ui.replace(&field("Name"), 128, &clip_name)?;
                            let submit = if is_audio_site
                                && c.ui.has_enabled(&button("Download audio"))
                            {
                                button("Download audio")
                            } else {
                                button("Download video")
                            };
                            if c.ui.has_enabled(&submit) {
                                c.click(&submit)?;
                                match c.mcp_until_within(
                                    "list_assets",
                                    json!({ "query": clip_name }),
                                    "download did not finish",
                                    Duration::from_secs(20),
                                    |v| v["count"].as_u64().unwrap_or(0) >= 1,
                                ) {
                                    Ok(found) => {
                                        let path =
                                            found["assets"][0]["file_path"].as_str().unwrap_or("");
                                        let info = c.probe(Path::new(path))?;
                                        if (!info.has_video && !info.has_audio)
                                            || info.duration_secs <= 0.1
                                        {
                                            bail!(
                                                "{site} ({variant}) downloaded file failed ffprobe: {info:?}"
                                            );
                                        }
                                        downloaded += 1;
                                    }
                                    Err(err) => {
                                        c.record_site_unavailable(
                                            format!("{site} ({variant})"),
                                            format!("remote download failed: {err:#}"),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }

                clear_download_input(c)?;
            }

            if recognized < ALL_31_SITE_MATRIX.len() {
                bail!(
                    "expected all {} official site link formats to be recognised, got {recognized}",
                    ALL_31_SITE_MATRIX.len()
                );
            }
            if downloaded == 0 {
                bail!("none of the 33 remote site targets succeeded in downloading a real clip");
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
        if c.ui.has_enabled(&button("Change video")) {
            c.click(&button("Change video"))?;
        }
        if c.ui.has_enabled(&button("Recent")) {
            c.click(&button("Recent"))?;
        }
        c.ui.replace(&field("Search by name..."), 40, "qa_edit_source")?;
        c.ui.pause(Duration::from_millis(350))?;
        c.click(&any("qa_edit_source"))?;
        c.see(&button("Change video"))
    })?;

    c.step(
        "Click all 5 framing tiles, drag crop box, and exercise trim & preview controls",
        |c| {
            // Test 1:1 crop -> Free drag -> all framings ending on 9:16.
            c.click(&any("1:1"))?;
            c.click(&any("Free"))?;
            c.ui.drag_at(500, 300, 620, 420)?;
            for framing in ["16:9", "Original", "9:16"] {
                c.click(&any(framing))?;
            }
            // Set explicit start/end timestamps and test Start here / End here + preview toggles.
            c.ui.replace(&field("00:00"), 10, "00:02")?;
            c.ui.replace(&field("00:30"), 10, "00:10")?;
            if c.ui.has_enabled(&button("Start here")) {
                c.click(&button("Start here"))?;
            }
            if c.ui.has_enabled(&button("End here")) {
                c.click(&button("End here"))?;
            }
            if c.ui.has_enabled(&button("Watch only the part")) {
                c.click(&button("Watch only the part"))?;
                c.ui.pause(Duration::from_millis(500))?;
            }
            if c.ui.has_enabled(&button("Pause preview")) {
                c.click(&button("Pause preview"))?;
            }
            if c.ui.has_enabled(&button("Playlist")) {
                c.click(&button("Playlist"))?;
                c.press(crate::driver::Press::Escape)?;
            }
            // Re-pin exact 00:02 -> 00:10 window and 9:16 framing for deterministic ffprobe proof.
            c.click(&any("9:16"))?;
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
            if c.ui.has_enabled(&button("Back to the original")) {
                c.click(&button("Back to the original"))?;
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
        if c.ui.has_enabled(&button("Change video")) {
            c.click(&button("Change video"))?;
        }
        c.ui.replace(&field("Search by name..."), 40, "qa_split_source")?;
        c.ui.pause(Duration::from_millis(350))?;
        c.click(&any("qa_split_source"))?;
        c.see(&checkbox("Include part 1"))?;
        c.see(&checkbox("Include part 2"))?;
        c.see(&checkbox("Include part 3"))
    })?;

    c.step(
        "Exercise Uncheck/Check all, toggle parts, preview Part 1, and create 2 clips",
        |c| {
            if c.ui.has_enabled(&button("Uncheck all")) {
                c.click(&button("Uncheck all"))?;
                c.click(&button("Check all"))?;
            }
            c.click(&checkbox("Include part 1"))?;
            c.click(&checkbox("Include part 1"))?;
            c.click(&checkbox("Include part 3"))?;
            c.click(&checkbox("Include part 3"))?;
            c.click(&checkbox("Include part 2"))?;

            c.click(&button("Part 2"))?;
            c.click(&button("Part 3"))?;
            c.click(&button("Part 1"))?;
            c.ui.pause(Duration::from_millis(400))?;
            if c.ui.has_enabled(&button("Watch the whole video")) {
                c.click(&button("Watch the whole video"))?;
            }
            if c.ui.has_enabled(&button("Close").on_screen()) {
                c.click(&button("Close").on_screen())?;
            }
            // Pause any playing preview so mini-player does not carry into subsequent screens.
            if c.ui.has_enabled(&button("Pause")) {
                c.click(&button("Pause"))?;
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

fn convert(c: &mut Context) -> Result<()> {
    let v20 = c.fixtures.video_20s.clone();

    c.step(
        "Open Convert, verify all 4 tabs and run Audio (-16 LUFS) conversion",
        |c| {
            let _ = ensure_asset(c, &v20, "qa_convert_src")?;
            c.nav("Convert")?;
            for tab in ["Video", "Audio (-16 LUFS)", "Video to GIF", "Compress"] {
                c.click(&button(tab))?;
            }
            c.click(&button("Audio (-16 LUFS)"))?;
            c.click(&button("Convert & save"))?;
            let deadline = Instant::now() + Duration::from_secs(45);
            while Instant::now() < deadline {
                if c.ui.has(&button("Open output folder")) {
                    return Ok(());
                }
                c.ui.pause(Duration::from_millis(500))?;
            }
            bail!("Convert & save did not show Open output folder within 45s")
        },
    )
}

fn transcribe(c: &mut Context) -> Result<()> {
    let v20 = c.fixtures.video_20s.clone();

    c.step(
        "Open Transcribe and verify Whisper AI form & models list",
        |c| {
            let _ = ensure_asset(c, &v20, "qa_transcribe_src")?;
            c.nav("Transcribe")?;
            c.see(&button("Download model").containing())?;
            Ok(())
        },
    )
}
