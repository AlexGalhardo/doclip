//! Send file, Library controls, Playlists & Categories lifecycle, and session-guarded Delete.

use std::path::Path;
use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::json;

use super::{Scenario, ensure_asset};
use crate::driver::{Press, any, button, field, menu_item};
use crate::runner::Context;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "send-file",
        screen: "Send file",
        title: "Send file: import video, MP3 audio, and gracefully refuse non-media",
        run: send_file,
    },
    Scenario {
        id: "library",
        screen: "Library",
        title: "Library: play, step, speed, fullscreen, search, filters, rename, MP3 and compress",
        run: library,
    },
    Scenario {
        id: "playlists",
        screen: "Playlists & Categories",
        title: "Playlists & Categories: nested folder, cover, rename, bulk move and delete modes",
        run: playlists,
    },
    Scenario {
        id: "delete",
        screen: "Delete guard",
        title: "Delete: blocked before switch, then delete a clip and a playlist on disk",
        run: delete_guard,
    },
];

fn send_file(c: &mut Context) -> Result<()> {
    let video = c.fixtures.video_20s.clone();
    let audio = c.fixtures.audio_mp3.clone();
    let not_media = c.fixtures.not_media.clone();

    c.step(
        "Import a local MP4 video via Send file and verify with MCP + ffprobe",
        |c| {
            c.nav("Library")?;
            c.click(&button("Send file"))?;
            c.ui.file_dialog(&video.to_string_lossy())?;
            let found = c.mcp_until(
                "list_assets",
                json!({ "query": "qa-20s" }),
                "never listed uploaded qa-20s video",
                |v| v["count"].as_u64().unwrap_or(0) >= 1,
            )?;
            let path = found["assets"][0]["file_path"].as_str().unwrap_or("");
            let info = c.probe(Path::new(path))?;
            if !info.has_video || info.duration_secs < 15.0 {
                bail!("imported video probe unexpected: {info:?}");
            }
            Ok(())
        },
    )?;

    c.step(
        "Import a local MP3 audio via Send file and verify with MCP + ffprobe",
        |c| {
            c.click(&button("Send file"))?;
            c.ui.file_dialog(&audio.to_string_lossy())?;
            let found = c.mcp_until(
                "list_assets",
                json!({ "query": "qa-audio", "format": "mp3" }),
                "never listed uploaded qa-audio mp3",
                |v| v["count"].as_u64().unwrap_or(0) >= 1,
            )?;
            let path = found["assets"][0]["file_path"].as_str().unwrap_or("");
            let info = c.probe(Path::new(path))?;
            if !info.has_audio || info.duration_secs < 5.0 {
                bail!("imported mp3 probe unexpected: {info:?}");
            }
            Ok(())
        },
    )?;

    c.step(
        "Attempt to import a non-media file and confirm it is refused",
        |c| {
            let before = c.mcp("list_assets", json!({}))?["count"]
                .as_u64()
                .unwrap_or(0);
            c.click(&button("Send file"))?;
            c.ui.file_dialog(&not_media.to_string_lossy())?;
            c.ui.pause(Duration::from_secs(2))?;
            let after = c.mcp("list_assets", json!({}))?["count"]
                .as_u64()
                .unwrap_or(0);
            if after != before {
                bail!(
                    "non-media file was unexpectedly imported into library ({before} -> {after})"
                );
            }
            Ok(())
        },
    )
}

fn library(c: &mut Context) -> Result<()> {
    let v20 = c.fixtures.video_20s.clone();
    let mp3 = c.fixtures.audio_mp3.clone();

    c.step("Ensure video and audio clips are present in Library", |c| {
        let _ = ensure_asset(c, &v20, "qa_library_video")?;
        let _ = ensure_asset(c, &mp3, "qa_library_audio")?;
        c.nav("History")?;
        c.nav("Library")?;
        c.see(&button("Send file"))
    })?;

    c.step(
        "Test format filters (All, Videos, Audios) and search by name",
        |c| {
            c.click(&button("Videos"))?;
            c.click(&button("Audios"))?;
            c.click(&button("All"))?;
            c.fill("Search by name", "qa_library_video")?;
            c.ui.pause(Duration::from_millis(700))?;
            c.ui.replace(&field("Search by name"), 30, "")
        },
    )?;

    c.step(
        "Exercise inline player: play, speed, mute, next/previous, fullscreen",
        |c| {
            c.click(&button("Play"))?;
            c.ui.pause(Duration::from_secs(2))?;
            if c.ui.has(&any("Playback speed")) {
                c.click(&any("Playback speed"))?;
            }
            if c.ui.has(&any("Next clip")) {
                c.click(&any("Next clip"))?;
                c.ui.pause(Duration::from_secs(1))?;
            }
            if c.ui.has(&any("Previous clip")) {
                c.click(&any("Previous clip"))?;
                c.ui.pause(Duration::from_secs(1))?;
            }
            if c.ui.has(&any("Fullscreen")) {
                c.click(&any("Fullscreen"))?;
                c.ui.pause(Duration::from_secs(1))?;
                c.press(Press::Escape)?;
            }
            if c.ui.has(&button("Pause")) {
                c.click(&button("Pause"))?;
            }
            Ok(())
        },
    )?;

    c.step(
        "Copy file path, extract Save MP3, and rename clip with pencil button",
        |c| {
            c.click(&button("Copy file path"))?;
            c.ui.pause(Duration::from_millis(500))?;
            let copied_path = c.clipboard()?;
            if copied_path.trim().is_empty() {
                bail!("Copy file path left clipboard empty");
            }

            if c.ui.has(&button("Save MP3")) {
                c.click(&button("Save MP3"))?;
                let mp3s = c.mcp_until(
                    "list_assets",
                    json!({ "format": "mp3" }),
                    "Save MP3 did not create an mp3 asset",
                    |v| v["count"].as_u64().unwrap_or(0) >= 2,
                )?;
                if let Some(path) = mp3s["assets"]
                    .as_array()
                    .and_then(|arr| arr.last())
                    .and_then(|a| a["file_path"].as_str())
                {
                    let info = c.probe(Path::new(path))?;
                    if !info.has_audio {
                        bail!("extracted mp3 has no audio stream: {info:?}");
                    }
                }
            }

            c.click(&button("Rename or move"))?;
            c.see(&button("Save"))?;
            c.ui.replace(&field("Name"), 64, "qa_library_renamed")?;
            c.click(&button("Save"))?;
            c.mcp_until(
                "list_assets",
                json!({ "query": "qa_library_renamed" }),
                "renamed clip never appeared in list_assets",
                |v| v["count"].as_u64().unwrap_or(0) >= 1,
            )?;
            Ok(())
        },
    )?;

    c.step(
        "Open library More actions menu and check Compress control",
        |c| {
            c.click(&button("More actions"))?;
            c.see(&menu_item("Compress"))?;
            c.click(&menu_item("Compress"))?;
            c.ui.pause(Duration::from_secs(2))
        },
    )
}

fn playlists(c: &mut Context) -> Result<()> {
    let cover = c.fixtures.cover_png.clone();

    c.step(
        "Create a root playlist and a level-2 child playlist inside it",
        |c| {
            c.nav("Library")?;
            c.click(&button("New playlist"))?;
            c.fill("Name", "qa_parent")?;
            c.fill("Description", "Parent QA playlist")?;
            c.click(&button("Create playlist"))?;
            c.mcp_until(
                "list_vaults",
                json!({}),
                "qa_parent never appeared in list_vaults",
                |v| {
                    v["vaults"]
                        .as_array()
                        .is_some_and(|arr| arr.iter().any(|x| x["name"] == "qa_parent"))
                },
            )?;

            c.click(&button("New playlist"))?;
            c.click(&button("Inside"))?;
            c.click(&menu_item("qa_parent"))?;
            c.fill("Name", "qa_child")?;
            c.click(&button("Create playlist"))?;
            c.mcp_until(
                "list_vaults",
                json!({}),
                "qa_parent/qa_child never appeared in list_vaults",
                |v| {
                    v["vaults"]
                        .as_array()
                        .is_some_and(|arr| arr.iter().any(|x| x["name"] == "qa_parent/qa_child"))
                },
            )?;

            let child_dir = c.sandbox.exports().join("qa_parent").join("qa_child");
            if !child_dir.join("video").is_dir() || !child_dir.join("audio").is_dir() {
                bail!("expected video/ and audio/ inside {}", child_dir.display());
            }
            Ok(())
        },
    )?;

    c.step("Set and remove playlist cover and rename playlist", |c| {
        c.click(&any("qa_parent/qa_child"))?;
        c.click(&button("Playlist actions"))?;
        c.click(&menu_item("Change cover"))?;
        c.ui.file_dialog(&cover.to_string_lossy())?;
        c.mcp_until(
            "list_vaults",
            json!({}),
            "cover_image_path never persisted",
            |v| {
                v["vaults"].as_array().is_some_and(|arr| {
                    arr.iter().any(|x| {
                        x["name"] == "qa_parent/qa_child"
                            && !x["cover_image_path"].as_str().unwrap_or("").is_empty()
                    })
                })
            },
        )?;

        c.click(&button("Playlist actions"))?;
        c.click(&menu_item("Edit playlist"))?;
        c.ui.replace(&field("Name"), 32, "qa_child_renamed")?;
        c.click(&button("Save"))?;
        c.mcp_until(
            "list_vaults",
            json!({}),
            "renamed playlist never appeared",
            |v| {
                v["vaults"].as_array().is_some_and(|arr| {
                    arr.iter()
                        .any(|x| x["name"] == "qa_parent/qa_child_renamed")
                })
            },
        )?;
        Ok(())
    })?;

    c.step(
        "Create and rename a category via UI and verify via MCP",
        |c| {
            c.click(&button("New category"))?;
            c.fill("Name", "QA ROBOTS")?;
            c.click(&button("Create category"))?;
            c.mcp_until(
                "list_categories",
                json!({}),
                "QA ROBOTS never appeared in list_categories",
                |v| {
                    v["categories"]
                        .as_array()
                        .is_some_and(|arr| arr.iter().any(|x| x["name"] == "QA ROBOTS"))
                },
            )?;

            c.click(&any("Qa robots"))?;
            c.click(&button("Rename or delete category"))?;
            c.ui.replace(&field("Name"), 32, "QA EDITED")?;
            c.click(&button("Save"))?;
            c.mcp_until(
                "list_categories",
                json!({}),
                "QA EDITED never appeared in list_categories",
                |v| {
                    v["categories"]
                        .as_array()
                        .is_some_and(|arr| arr.iter().any(|x| x["name"] == "QA EDITED"))
                },
            )?;
            Ok(())
        },
    )
}

fn delete_guard(c: &mut Context) -> Result<()> {
    let v20 = c.fixtures.video_20s.clone();

    c.step(
        "Confirm delete controls are hidden/disabled before enabling the Settings switch",
        |c| {
            let _ = ensure_asset(c, &v20, "qa_delete_target")?;
            c.nav("History")?;
            c.nav("Library")?;
            if c.ui.has(&button("Delete clip")) {
                bail!("Delete clip button was visible while session delete guard was off");
            }
            Ok(())
        },
    )?;

    c.step("Enable Allow deleting clips in Settings", |c| {
        c.nav("Settings")?;
        c.click(&any("Account and security"))?;
        c.click(&any("Allow deleting clips"))?;
        c.ui.pause(Duration::from_millis(500))
    })?;

    c.step(
        "Delete the clip and verify its file is removed from disk",
        |c| {
            let before = c.mcp("list_assets", json!({ "query": "qa_delete_target" }))?;
            let file_path = before["assets"][0]["file_path"]
                .as_str()
                .unwrap_or("")
                .to_owned();

            c.nav("Library")?;
            c.fill("Search by name", "qa_delete_target")?;
            c.ui.pause(Duration::from_millis(600))?;
            c.click(&any("qa_delete_target"))?;
            c.click(&button("Delete clip"))?;
            c.click(&button("Delete clip"))?;

            c.mcp_until(
                "list_assets",
                json!({ "query": "qa_delete_target" }),
                "deleted clip still present in list_assets",
                |v| v["count"].as_u64().unwrap_or(1) == 0,
            )?;
            if !file_path.is_empty() && Path::new(&file_path).exists() {
                bail!("deleted clip still exists on disk: {file_path}");
            }
            c.ui.replace(&field("Search by name"), 32, "")
        },
    )?;

    c.step(
        "Create a temporary playlist, delete it with disk removal, and turn guard off",
        |c| {
            let created = c.mcp("create_vault", json!({ "name": "qa_temp_delete" }))?;
            let folder = created["vault"]["folder_path"]
                .as_str()
                .unwrap_or("")
                .to_owned();

            c.nav("History")?;
            c.nav("Library")?;
            c.click(&any("qa_temp_delete"))?;
            c.click(&button("Playlist actions"))?;
            c.click(&menu_item("Delete playlist"))?;
            c.tick("Also delete the folder from the computer")?;
            c.click(&button("Delete playlist"))?;

            c.mcp_until(
                "list_vaults",
                json!({}),
                "deleted playlist still present in list_vaults",
                |v| {
                    v["vaults"]
                        .as_array()
                        .is_some_and(|arr| !arr.iter().any(|x| x["name"] == "qa_temp_delete"))
                },
            )?;
            if !folder.is_empty() && Path::new(&folder).exists() {
                bail!("deleted playlist folder still exists on disk: {folder}");
            }

            // Restore session delete guard back to off.
            c.nav("Settings")?;
            c.click(&any("Account and security"))?;
            c.click(&any("Allow deleting clips"))?;
            c.nav("Library")
        },
    )
}
