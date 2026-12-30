//! End-to-end integration tests for the `doclip` CLI binary against an isolated SQLite database.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

fn doclip_bin() -> &'static str {
    env!("CARGO_BIN_EXE_doclip")
}

fn run_cli(db: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(doclip_bin())
        .arg("--db")
        .arg(db)
        .args(args)
        .output()
        .expect("execute doclip binary");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn cli_sites_version_stats_settings_playlists_categories_and_exports_work_end_to_end() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let db = tmp.path().join("cli_test.sqlite");

    // 1. Version & Sites (no DB required)
    let (code, out, err) = run_cli(&db, &["version", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let ver: Value = serde_json::from_str(&out).expect("version json");
    assert_eq!(ver["version"], app::VERSION);

    let (code, out, err) = run_cli(&db, &["sites", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let sites: Value = serde_json::from_str(&out).expect("sites json");
    assert_eq!(sites["named_sites_count"], 31);
    assert_eq!(sites["total_remote_targets"], 33);

    // 2. Bad usage returns exit code 2
    let (code, _, _) = run_cli(&db, &["unknown-cmd-xyz"]);
    assert_eq!(code, 2);
    let (code, _, _) = run_cli(&db, &["asset", "delete", "1"]);
    assert_eq!(code, 2, "delete without --yes must fail with usage code 2");

    // 3. Stats & Settings round-trip (fresh DB starts with 0 playlists until user creates them)
    let (code, out, err) = run_cli(&db, &["stats", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let stats: Value = serde_json::from_str(&out).expect("stats json");
    assert_eq!(stats["playlists"].as_u64(), Some(0));

    let (code, _, err) = run_cli(&db, &["settings", "lang", "pt"]);
    assert_eq!(code, 0, "stderr: {err}");
    let (code, out, err) = run_cli(&db, &["settings", "lang", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let lang_val: Value = serde_json::from_str(&out).expect("settings json");
    assert_eq!(lang_val["value"], "pt");

    // 4. Playlist & Artist hierarchy + Category lifecycle
    let (code, out, err) = run_cli(&db, &["playlist", "create", "artist_alpha", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let pl: Value = serde_json::from_str(&out).expect("playlist json");
    assert_eq!(pl["playlist"]["name"], "artist_alpha");

    let (code, out, err) = run_cli(
        &db,
        &[
            "playlist",
            "create",
            "album_one",
            "--parent",
            "artist_alpha",
            "--json",
        ],
    );
    assert_eq!(code, 0, "stderr: {err}");
    let child_pl: Value = serde_json::from_str(&out).expect("child playlist json");
    assert_eq!(child_pl["playlist"]["name"], "artist_alpha/album_one");

    let (code, out, err) = run_cli(&db, &["category", "create", "CLI TEST", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let cat: Value = serde_json::from_str(&out).expect("category json");
    assert_eq!(cat["category"]["name"], "CLI TEST");

    // 5. Synthetic FFmpeg media workflow: import -> info -> list -> edit (trim+crop) -> audio -> gif -> split60 -> archive export -> history export -> delete
    let tools = app::media::discover_tools("", "", "");
    if let Some(ffmpeg) = tools.ffmpeg.as_deref() {
        let raw_video = tmp.path().join("synthetic_65s.mp4");
        let status = Command::new(ffmpeg)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=65:size=320x240:rate=10",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=65",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&raw_video)
            .status()
            .expect("generate synthetic video");
        assert!(status.success(), "ffmpeg synthetic video");

        // Local file info
        let (code, out, err) = run_cli(&db, &["info", &raw_video.display().to_string(), "--json"]);
        assert_eq!(code, 0, "stderr: {err}");
        let info: Value = serde_json::from_str(&out).expect("info json");
        assert_eq!(info["kind"], "local");
        assert_eq!(info["width"], 320);
        assert_eq!(info["height"], 240);

        // Import into nested child playlist
        let (code, out, err) = run_cli(
            &db,
            &[
                "import",
                &raw_video.display().to_string(),
                "--name",
                "cli_demo_video",
                "--playlist",
                "artist_alpha/album_one",
                "--category",
                "CLI TEST",
                "--json",
            ],
        );
        assert_eq!(code, 0, "import stderr: {err}");
        let imp: Value = serde_json::from_str(&out).expect("import json");
        let asset_id = imp["assets"][0]["asset_id"].as_i64().expect("asset id");

        // List scoped by parent artist folder finds child playlist clip!
        let (code, out, err) = run_cli(&db, &["list", "--playlist", "artist_alpha", "--json"]);
        assert_eq!(code, 0, "list stderr: {err}");
        let listed: Value = serde_json::from_str(&out).expect("list json");
        assert_eq!(listed["count"], 1);

        // Edit: trim + crop
        let (code, out, err) = run_cli(
            &db,
            &[
                "edit",
                &asset_id.to_string(),
                "--start",
                "0:01",
                "--end",
                "0:04",
                "--crop",
                "16,16,160,120",
                "--name",
                "cli_demo_cut",
                "--json",
            ],
        );
        assert_eq!(code, 0, "edit stderr: {err}");
        let edited: Value = serde_json::from_str(&out).expect("edit json");
        assert_eq!(edited["width"], 160);
        assert_eq!(edited["height"], 120);
        let edited_id = edited["asset_id"].as_i64().expect("edited id");

        // Audio extraction (verifies --name is honored for library asset IDs)
        let (code, out, err) = run_cli(
            &db,
            &[
                "audio",
                &edited_id.to_string(),
                "--name",
                "cli_demo_cut_mp3",
                "--json",
            ],
        );
        assert_eq!(code, 0, "audio stderr: {err}");
        let mp3: Value = serde_json::from_str(&out).expect("audio json");
        assert_eq!(mp3["format"], "mp3");
        assert_eq!(mp3["title"], "cli_demo_cut_mp3");

        // GIF conversion
        let gif_out = tmp.path().join("cli_demo.gif");
        let (code, out, err) = run_cli(
            &db,
            &[
                "gif",
                &edited_id.to_string(),
                "--width",
                "160",
                "--fps",
                "8",
                "-o",
                &gif_out.display().to_string(),
                "--json",
            ],
        );
        assert_eq!(code, 0, "gif stderr: {err}");
        let gif_val: Value = serde_json::from_str(&out).expect("gif json");
        assert!(gif_val["size_bytes"].as_u64().unwrap_or(0) > 100);
        assert!(
            std::fs::read(&gif_out)
                .expect("gif bytes")
                .starts_with(b"GIF89a")
        );

        // 60s split with --parts 2
        let (code, out, err) = run_cli(
            &db,
            &[
                "split60",
                &asset_id.to_string(),
                "--base-name",
                "cli_reels_demo",
                "--parts",
                "2",
                "--json",
            ],
        );
        assert_eq!(code, 0, "split60 stderr: {err}");
        let split_val: Value = serde_json::from_str(&out).expect("split json");
        assert_eq!(split_val["count"], 1);

        // Export entire parent artist folder as .zip (and .rar if WinRAR/rar is installed)
        let zip_out = tmp.path().join("artist_alpha.zip");
        let (code, out, err) = run_cli(
            &db,
            &[
                "playlist",
                "export",
                "artist_alpha",
                "-f",
                "zip",
                "-o",
                &zip_out.display().to_string(),
                "--json",
            ],
        );
        assert_eq!(code, 0, "zip export stderr: {err}");
        let zip_val: Value = serde_json::from_str(&out).expect("zip json");
        assert_eq!(zip_val["vault_count"], 2);
        assert!(
            std::fs::read(&zip_out)
                .expect("zip bytes")
                .starts_with(b"PK\x03\x04")
        );

        // Rename & Delete asset with --yes
        let (code, _, err) = run_cli(
            &db,
            &[
                "asset",
                "rename",
                &edited_id.to_string(),
                "cli_demo_renamed",
            ],
        );
        assert_eq!(code, 0, "rename stderr: {err}");
        let (code, _, err) = run_cli(&db, &["asset", "delete", &edited_id.to_string(), "--yes"]);
        assert_eq!(code, 0, "delete stderr: {err}");
    }

    // 6. Export history in all 5 formats (.txt, .csv, .json, .xlsx, .pdf)
    for (fmt, magic) in [
        ("txt", b"DoClip".as_slice()),
        ("csv", "\u{feff}Date/Time".as_bytes()),
        ("json", b"{".as_slice()),
        ("xlsx", b"PK\x03\x04".as_slice()),
        ("pdf", b"%PDF-1.4".as_slice()),
    ] {
        let out_file = tmp.path().join(format!("history.{fmt}"));
        let (code, out, err) = run_cli(
            &db,
            &[
                "history",
                "--export",
                fmt,
                "-o",
                &out_file.display().to_string(),
                "--json",
            ],
        );
        assert_eq!(code, 0, "history export {fmt} stderr: {err}");
        let parsed: Value = serde_json::from_str(&out).expect("export json");
        assert_eq!(parsed["format"], fmt);
        let bytes = std::fs::read(&out_file).expect("read history export");
        assert!(bytes.starts_with(magic), "magic mismatch for {fmt}");
    }
}
