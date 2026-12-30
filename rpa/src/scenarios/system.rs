//! History, Assistants (MCP configs + HTTP /health), and Settings (every section and row).

use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::{Value, json};

use super::Scenario;
use crate::driver::{Press, any, button, field, menu_item};
use crate::mcp;
use crate::runner::Context;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "history",
        screen: "History",
        title: "History: filters, search, preview clip, menu actions and deleted-file entry",
        run: history,
    },
    Scenario {
        id: "assistants",
        screen: "Agents",
        title: "Agents: every assistant config, clipboard JSON check and HTTP /health",
        run: assistants,
    },
    Scenario {
        id: "licenses",
        screen: "Licenses",
        title: "Licenses: open-source credits, SPDX badges and project links",
        run: licenses,
    },
    Scenario {
        id: "report-bug",
        screen: "Report Bug",
        title: "Report Bug: GitHub Issues CTA, Copy all error logs and automatic error reports toggle",
        run: report_bug,
    },
    Scenario {
        id: "settings",
        screen: "Settings",
        title: "Settings: theme, 6 colours, text size, 3 languages, fullscreen, logout, tools and updates",
        run: settings,
    },
];

fn history(c: &mut Context) -> Result<()> {
    c.step("Open History and cycle all 7 filter chips", |c| {
        c.nav("History")?;
        for label in [
            "Downloads",
            "Edits",
            "60 seconds",
            "Audio",
            "Sent files",
            "Organisation",
            "All",
        ] {
            c.click(&button(label).containing())?;
        }
        c.click(&button("Refresh"))
    })?;

    c.step(
        "Search History, inspect clip menu, and check gone-file entry",
        |c| {
            c.fill("Search history...", "qa_")?;
            c.ui.pause(Duration::from_millis(600))?;
            c.ui.replace(&field("Search history..."), 20, "")?;

            // Click a media entry and exercise its "..." menu & Cut into 60 s button.
            if c.ui.has(&any("qa_split_source")) {
                c.click(&any("qa_split_source"))?;
                if c.ui.has_enabled(&button("Cut into 60 s")) {
                    c.click(&button("Cut into 60 s"))?;
                    c.nav("History")?;
                }
            }
            if c.ui.has(&button("More actions for ").containing()) {
                c.click(&button("More actions for ").containing())?;
                c.see(&menu_item("Copy file path"))?;
                c.click(&menu_item("Copy file path"))?;
            }
            if c.ui.has_enabled(&button("More actions for ").containing()) {
                c.click(&button("More actions for ").containing())?;
                if c.ui.has(&menu_item("Show in the library")) {
                    c.click(&menu_item("Show in the library"))?;
                    c.nav("History")?;
                } else {
                    c.press(Press::Escape)?;
                }
            }
            if c.ui.has_enabled(&button("Edit")) {
                c.click(&button("Edit"))?;
                c.nav("History")?;
            }
            if c.ui.has_enabled(&button("60 s")) {
                c.click(&button("60 s"))?;
                c.nav("History")?;
            }

            // Verify deleted-clip history entry displays cleanly without crashing.
            if c.ui.has(&any("qa_delete_target")) {
                c.click(&any("qa_delete_target"))?;
                c.see(&any("no longer in the library").containing())?;
            }
            Ok(())
        },
    )?;

    c.step(
        "Export History via UI dropdown in all 5 formats (.txt, .csv, .json, .xlsx, .pdf)",
        |c| {
            let formats: [(&str, &str, &[u8]); 5] = [
                ("TXT (.txt)", "qa_hist.txt", b"DoClip"),
                ("CSV (.csv)", "qa_hist.csv", "\u{feff}Date/Time".as_bytes()),
                ("JSON (.json)", "qa_hist.json", b"{"),
                ("XLSX (.xlsx)", "qa_hist.xlsx", b"PK\x03\x04"),
                ("PDF (.pdf)", "qa_hist.pdf", b"%PDF-1.4"),
            ];
            for (menu_label, filename, magic) in formats {
                let out_path = c.sandbox.files().join(filename);
                c.click(&button("Export"))?;
                c.click(&menu_item(menu_label))?;
                c.ui.file_dialog(&out_path.to_string_lossy())?;
                c.ui.pause(Duration::from_secs(1))?;
                let bytes = std::fs::read(&out_path).map_err(|err| {
                    anyhow::anyhow!(
                        "History export {menu_label} not written to {}: {err}",
                        out_path.display()
                    )
                })?;
                if !bytes.starts_with(magic) {
                    bail!(
                        "History export {menu_label} has unexpected header ({} bytes)",
                        bytes.len()
                    );
                }
            }
            Ok(())
        },
    )
}

fn assistants(c: &mut Context) -> Result<()> {
    c.step(
        "Select each assistant and validate copied config on clipboard",
        |c| {
            c.nav("Agents")?;
            // Close any lingering floating mini-player so it never overlaps the right-side Agents cards.
            if c.ui.has_enabled(&button("Close").on_screen().right_of(900)) {
                c.click(&button("Close").on_screen().right_of(900))?;
            }

            for (label, expect_json) in [
                ("Claude Desktop", true),
                ("Claude Code", false),
                ("Cursor", true),
                ("VS Code", true),
                ("Other", true),
            ] {
                c.click(&any(label))?;
                c.click(&button("Copy"))?;
                c.ui.pause(Duration::from_millis(400))?;
                let clip = c.clipboard()?;
                if expect_json {
                    let parsed: Value = serde_json::from_str(&clip).map_err(|err| {
                        anyhow::anyhow!(
                            "{label} setup on clipboard is not valid JSON ({err}): {clip}"
                        )
                    })?;
                    if parsed.get("mcpServers").is_none() && parsed.get("servers").is_none() {
                        bail!("{label} JSON missing mcpServers/servers key: {parsed}");
                    }
                } else if !clip.contains("claude mcp add doclip") {
                    bail!("Claude Code clipboard command unexpected: {clip}");
                }
            }
            Ok(())
        },
    )?;

    c.step(
        "Copy example request and expand/collapse MCP tools reference",
        |c| {
            c.click(&button("Copy this request"))?;
            c.click(&button("Show"))?;
            c.see(&button("Hide"))?;
            c.click(&button("Hide"))
        },
    )?;

    c.step(
        "Toggle Access over HTTP on, verify GET /health, then turn off",
        |c| {
            c.click(&any("Access over HTTP"))?;
            c.ui.pause(Duration::from_secs(1))?;
            let health = mcp::http_health(7337)?;
            if health["status"] != json!("ok") || health["server"] != json!("doclip-mcp") {
                bail!("unexpected MCP /health response: {health}");
            }
            c.click(&button("Copy the address"))?;
            let addr = c.clipboard()?;
            if !addr.contains("127.0.0.1:7337/mcp") {
                bail!("unexpected HTTP address on clipboard: {addr}");
            }
            c.click(&button("Copy HTTP setup"))?;
            // Turn HTTP access back off cleanly.
            c.click(&any("Access over HTTP"))?;
            c.ui.pause(Duration::from_millis(600))
        },
    )
}

fn settings(c: &mut Context) -> Result<()> {
    c.step(
        "Appearance: theme, all 6 accent colours, text size and fullscreen",
        |c| {
            c.nav("Settings")?;
            c.click(&any("Appearance & Display"))?;

            // Theme switch
            c.click(&button("Light"))?;
            c.mcp_until("get_settings", json!({}), "theme not light", |v| {
                v["prefs"]["theme"] == json!("light")
            })?;
            c.click(&button("Dark"))?;
            c.mcp_until("get_settings", json!({}), "theme not dark", |v| {
                v["prefs"]["theme"] == json!("dark")
            })?;

            // All 6 accent swatches
            for (label, code) in [
                ("Blue", "blue"),
                ("Red", "red"),
                ("Orange", "orange"),
                ("Black/white", "mono"),
                ("Purple", "purple"),
                ("Green (default)", "green"),
            ] {
                c.click(&any(label))?;
                c.mcp_until(
                    "get_settings",
                    json!({}),
                    &format!("accent not {code}"),
                    |v| v["prefs"]["accent"] == json!(code),
                )?;
            }

            // Text size zoom
            for (pct_label, pct_num) in [("80%", 80), ("120%", 120), ("100%", 100)] {
                c.click(&button("Text size"))?;
                c.click(&menu_item(pct_label))?;
                c.mcp_until(
                    "get_settings",
                    json!({}),
                    &format!("zoom_pct not {pct_num}"),
                    |v| v["prefs"]["zoom_pct"] == json!(pct_num),
                )?;
            }

            // Fullscreen toggle on and back off
            c.click(&any("Full screen"))?;
            c.ui.pause(Duration::from_millis(600))?;
            c.click(&any("Full screen"))?;
            c.ui.pause(Duration::from_millis(600))
        },
    )?;

    c.step(
        "Languages: switch English -> Português -> Español -> English and verify UI text",
        |c| {
            c.click(&button("Language"))?;
            // Pause coverage capture while UI labels are in PT/ES so translated duplicates
            // of already-covered English controls do not inflate `unused_controls`.
            c.ui.set_record_coverage(false);
            c.click(&menu_item("Português"))?;
            c.see(&any("Configurações").in_sidebar())?;
            c.mcp_until("get_settings", json!({}), "lang not pt", |v| {
                v["prefs"]["lang"] == json!("pt")
            })?;

            c.click(&button("Idioma"))?;
            c.click(&menu_item("Español"))?;
            c.see(&any("Configuración").in_sidebar())?;
            c.mcp_until("get_settings", json!({}), "lang not es", |v| {
                v["prefs"]["lang"] == json!("es")
            })?;

            c.click(&button("Idioma"))?;
            c.click(&menu_item("English"))?;
            c.see(&any("Settings").in_sidebar())?;
            c.ui.set_record_coverage(true);
            c.mcp_until("get_settings", json!({}), "lang not en", |v| {
                v["prefs"]["lang"] == json!("en")
            })?;
            Ok(())
        },
    )?;

    c.step("Account: auto-logout choices", |c| {
        c.click(&any("Account and security"))?;
        for (label, mins) in [
            ("5 minutes", 5),
            ("15 minutes", 15),
            ("30 minutes", 30),
            ("1 hour", 60),
            ("Never", 0),
        ] {
            c.click(&button("Auto-logout"))?;
            c.click(&menu_item(label))?;
            c.mcp_until(
                "get_settings",
                json!({}),
                &format!("auto_logout_mins not {mins}"),
                |v| v["prefs"]["auto_logout_mins"] == json!(mins),
            )?;
        }
        Ok(())
    })?;

    c.step("Folders & tools and Updates", |c| {
        c.click(&any("Folders and tools"))?;
        c.click(&button("Check again"))?;
        c.click(&button("Copy file path"))?;
        if c.clipboard()?.trim().is_empty() {
            bail!("Settings Copy file path left clipboard empty");
        }
        c.click(&button("Account cookies"))?;
        c.press(Press::Escape)?;

        c.click(&any("Updates"))?;
        c.click(&any("Automatic updates"))?;
        c.click(&any("Automatic updates"))?;
        c.click(&button("Check now"))?;
        c.ui.pause(Duration::from_secs(2))
    })
}

fn licenses(c: &mut Context) -> Result<()> {
    c.step("Open Licenses and verify open-source credits render", |c| {
        c.nav("Licenses")?;
        c.see(&button("Open project"))?;
        if c.ui.has_enabled(&button("Go back")) {
            c.click(&button("Go back"))?;
            c.nav("Licenses")?;
        }
        Ok(())
    })
}

fn report_bug(c: &mut Context) -> Result<()> {
    c.step(
        "Open Report Bug, verify GitHub CTA, copy logs and toggle automatic reports",
        |c| {
            c.nav("Report Bug")?;
            c.see(&button("Open GitHub Issues"))?;
            c.click(&button("Copy all error logs"))?;
            c.click(&any("Automatic error reports"))?;
            c.click(&any("Automatic error reports"))?;
            Ok(())
        },
    )
}
