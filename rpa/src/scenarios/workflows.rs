//! Whole-task human workflows:
//! 1. `mini-short`: download (or local fallback if site unavailable) -> cut 20 s in 9:16 -> save -> find in library
//! 2. `mini-reels`: long video into 60 s parts -> rename one -> move parts to a target playlist
//! 3. `mini-music`: MP3 into a newly created playlist with a square cover
//! 4. `mini-assistant`: perform work via MCP while the desktop window is open and confirm the window shows it

use std::path::Path;
use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::json;

use super::{Scenario, ensure_asset, first_vault_id};
use crate::driver::{any, button, field, menu_item};
use crate::runner::Context;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "mini-short",
        screen: "Workflow: Short 9:16",
        title: "Whole task: download/import, cut in 9:16, save and find in Library",
        run: mini_short,
    },
    Scenario {
        id: "mini-reels",
        screen: "Workflow: Reels 60s",
        title: "Whole task: split long video into parts, rename one and move them",
        run: mini_reels,
    },
    Scenario {
        id: "mini-music",
        screen: "Workflow: Music playlist",
        title: "Whole task: MP3 collection into a playlist with a custom square cover",
        run: mini_music,
    },
    Scenario {
        id: "mini-assistant",
        screen: "Workflow: AI Assistant",
        title: "Whole task: MCP operations while window is open and visible in UI",
        run: mini_assistant,
    },
];

fn mini_short(c: &mut Context) -> Result<()> {
    let fallback = c.fixtures.video_20s.clone();

    c.step(
        "Prepare source video and cut a 9:16 short in Edit Video",
        |c| {
            let _ = ensure_asset(c, &fallback, "mini_short_src")?;
            c.nav("Edit Video")?;
            if c.ui.has(&button("Change video")) {
                c.click(&button("Change video"))?;
            }
            c.ui.replace(&field("Search by name..."), 40, "mini_short_src")?;
            c.ui.pause(Duration::from_millis(400))?;
            c.click(&any("mini_short_src"))?;
            c.click(&any("9:16"))?;
            c.ui.replace(&field("00:00"), 10, "00:01")?;
            c.ui.replace(&field("00:30"), 10, "00:15")?;
            c.ui.replace(&field("Name"), 64, "mini_short_final")?;
            c.click(&button("Save clip").containing())?;

            let found = c.mcp_until(
                "list_assets",
                json!({ "query": "mini_short_final" }),
                "mini_short_final never appeared",
                |v| v["count"].as_u64().unwrap_or(0) >= 1,
            )?;
            let path = found["assets"][0]["file_path"].as_str().unwrap_or("");
            let info = c.probe(Path::new(path))?;
            if !info.has_video || info.width >= info.height {
                bail!("mini-short output is not vertical 9:16: {info:?}");
            }
            Ok(())
        },
    )?;

    c.step("Find the saved 9:16 short in the Library", |c| {
        c.nav("Library")?;
        c.fill("Search by name", "mini_short_final")?;
        c.ui.pause(Duration::from_millis(600))?;
        c.see(&any("mini_short_final"))?;
        c.ui.replace(&field("Search by name"), 32, "")
    })
}

fn mini_reels(c: &mut Context) -> Result<()> {
    let long = c.fixtures.video_150s.clone();

    c.step(
        "Create target playlist and split long video into 60 s Reels",
        |c| {
            let _ = c.mcp("create_vault", json!({ "name": "mini_reels_dest" }))?;
            let _ = ensure_asset(c, &long, "mini_reels_src")?;

            c.nav("60 Seconds")?;
            if c.ui.has(&button("Change video")) {
                c.click(&button("Change video"))?;
            }
            c.ui.replace(&field("Search by name..."), 40, "mini_reels_src")?;
            c.ui.pause(Duration::from_millis(400))?;
            c.click(&any("mini_reels_src"))?;
            c.ui.replace(&field("Base name"), 64, "mini_reel_part")?;
            c.click(&button("Create 3 clips"))?;

            c.mcp_until(
                "list_assets",
                json!({ "query": "mini_reel_part" }),
                "mini-reels did not create 3 parts",
                |v| v["count"].as_u64().unwrap_or(0) >= 3,
            )?;
            Ok(())
        },
    )?;

    c.step("Rename one Reel part and move it to mini_reels_dest", |c| {
        c.nav("Library")?;
        c.fill("Search by name", "mini_reel_part")?;
        c.ui.pause(Duration::from_millis(600))?;
        c.click(&any("mini_reel_part").containing())?;
        c.click(&button("Rename or move"))?;
        c.ui.replace(&field("Name"), 64, "mini_reel_hero")?;
        c.click(&button("Playlist"))?;
        c.click(&menu_item("mini_reels_dest"))?;
        c.click(&button("Save"))?;

        c.mcp_until(
            "list_assets",
            json!({ "query": "mini_reel_hero" }),
            "renamed reel never moved to mini_reels_dest",
            |v| {
                v["assets"].as_array().is_some_and(|arr| {
                    arr.iter().any(|a| {
                        a["title"] == "mini_reel_hero" && a["vault_name"] == "mini_reels_dest"
                    })
                })
            },
        )?;
        c.ui.replace(&field("Search by name"), 32, "")
    })
}

fn mini_music(c: &mut Context) -> Result<()> {
    let mp3 = c.fixtures.audio_mp3.clone();
    let cover = c.fixtures.cover_png.clone();

    c.step(
        "Create a music playlist with a custom square cover and import MP3",
        |c| {
            c.nav("Library")?;
            c.click(&button("New playlist"))?;
            c.fill("Name", "mini_music_mix")?;
            c.click(&button("Create artist"))?;
            c.mcp_until("list_vaults", json!({}), "mini_music_mix missing", |v| {
                v["vaults"]
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|x| x["name"] == "mini_music_mix"))
            })?;

            c.click_row_action(&any("mini_music_mix"), &button("Playlist actions"))?;
            c.click(&menu_item("Change cover"))?;
            c.ui.file_dialog(&cover.to_string_lossy())?;

            c.click(&button("Send file"))?;
            c.ui.file_dialog(&mp3.to_string_lossy())?;

            let vaults = c.mcp("list_vaults", json!({}))?;
            let mix = vaults["vaults"]
                .as_array()
                .and_then(|arr| arr.iter().find(|x| x["name"] == "mini_music_mix"));
            let Some(mix) = mix else {
                bail!("mini_music_mix disappeared");
            };
            if mix["cover_image_path"].as_str().unwrap_or("").is_empty() {
                bail!("mini_music_mix cover_image_path is empty");
            }
            let vid = mix["id"].as_i64().unwrap_or(0);
            c.mcp_until(
                "list_assets",
                json!({ "vault_id": vid, "format": "mp3" }),
                "MP3 never appeared in mini_music_mix",
                |v| v["count"].as_u64().unwrap_or(0) >= 1,
            )?;
            Ok(())
        },
    )
}

fn mini_assistant(c: &mut Context) -> Result<()> {
    let clip = c.fixtures.video_vertical.clone();

    c.step(
        "Run MCP tools while the desktop window stays open on Library",
        |c| {
            c.nav("Library")?;
            let created = c.mcp(
                "create_vault",
                json!({
                    "name": "mcp_assistant_box",
                    "description": "Created by AI assistant over MCP"
                }),
            )?;
            let vid = created["vault"]["id"]
                .as_i64()
                .unwrap_or_else(|| first_vault_id(c).unwrap_or(1));

            let uploaded = c.mcp(
                "upload_local_media",
                json!({
                    "file_path": clip.to_string_lossy(),
                    "custom_name": "mcp_vertical_take",
                    "vault_id": vid
                }),
            )?;
            let aid = uploaded["asset"]["id"].as_i64().unwrap_or(0);
            if aid <= 0 {
                bail!("MCP upload_local_media returned invalid id: {uploaded}");
            }
            let _ = c.mcp(
                "rename_or_move_asset",
                json!({
                    "asset_id": aid,
                    "new_name": "mcp_vertical_live"
                }),
            )?;
            Ok(())
        },
    )?;

    c.step(
        "Verify the open desktop window shows the MCP-created playlist and clip",
        |c| {
            // Trigger a clean UI refresh via History -> Refresh -> Library so SQLite writes load.
            c.nav("History")?;
            c.click(&button("Refresh"))?;
            c.nav("Library")?;
            c.see(&any("mcp_assistant_box"))?;
            c.click(&any("mcp_assistant_box"))?;
            c.see(&any("mcp_vertical_live"))
        },
    )
}
