//! One scenario or more for every screen of DoClip Desktop, plus whole-task workflows.
//! Each step does what a person does and then verifies the result through UI Automation,
//! the app's MCP server (`doclip-desktop.exe --mcp --db <run>`), files on disk, or `ffprobe`.

mod auth;
mod library;
mod media;
mod navigation;
mod system;
mod workflows;

use std::path::Path;

use anyhow::{Context as _, Result};
use serde_json::{Value, json};

use crate::runner::Context;

#[derive(Clone, Copy)]
pub struct Scenario {
    pub id: &'static str,
    /// The screen or workflow it tests, as shown in the robot window.
    pub screen: &'static str,
    pub title: &'static str,
    pub run: fn(&mut Context) -> Result<()>,
}

/// Creates the first account on a fresh database so subsequent scenarios can sign in.
pub const FIRST_RUN: &str = "first-run";

/// All 18 screen scenarios and 4 whole-task human workflows in execution order.
/// `download-all-sites` runs last so remote probe notices never overlap subsequent UI screens.
#[must_use]
pub fn all() -> Vec<Scenario> {
    [
        auth::SCENARIOS,
        navigation::EARLY_SCENARIOS,
        library::SCENARIOS,
        media::SCENARIOS,
        system::SCENARIOS,
        navigation::LATE_SCENARIOS,
        workflows::SCENARIOS,
        media::ALL_SITES_SCENARIOS,
    ]
    .concat()
}

/// Ensures a media fixture is present in the sandbox library (importing via MCP if running a
/// single scenario via `--only` without running `send-file` first). Returns the asset JSON object.
pub(crate) fn ensure_asset(c: &Context<'_>, file_path: &Path, custom_name: &str) -> Result<Value> {
    let listed = c.mcp("list_assets", json!({ "query": custom_name }))?;
    if let Some(existing) = listed["assets"]
        .as_array()
        .and_then(|arr| arr.iter().find(|a| a["title"] == custom_name))
    {
        return Ok(existing.clone());
    }

    let uploaded = c.mcp(
        "upload_local_media",
        json!({
            "file_path": file_path.to_string_lossy(),
            "custom_name": custom_name,
        }),
    )?;
    uploaded
        .get("asset")
        .cloned()
        .context("upload_local_media did not return asset")
}

/// Returns the first vault ID from MCP `list_vaults`.
pub(crate) fn first_vault_id(c: &Context<'_>) -> Result<i64> {
    let vaults = c.mcp("list_vaults", json!({}))?;
    vaults["vaults"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|v| v["id"].as_i64())
        .context("sandbox has no vaults")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::all;

    #[test]
    fn all_plan_033_scenarios_are_registered_with_unique_ids() {
        let list = all();
        let ids: BTreeSet<&str> = list.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), list.len(), "duplicate scenario id");

        for expected in [
            "first-run",
            "sign-in",
            "recovery",
            "two-factor",
            "sidebar",
            "library",
            "playlists",
            "delete",
            "send-file",
            "download",
            "download-all-sites",
            "edit",
            "split60",
            "convert",
            "transcribe",
            "history",
            "assistants",
            "licenses",
            "report-bug",
            "settings",
            "mini-player",
            "sizes",
            "mini-short",
            "mini-reels",
            "mini-music",
            "mini-assistant",
        ] {
            assert!(ids.contains(expected), "missing scenario `{expected}`");
        }
    }
}
