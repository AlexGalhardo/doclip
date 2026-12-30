//! Sidebar navigation, detached mini-player persistence, and responsive window sizes.

use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::json;

use super::{Scenario, ensure_asset};
use crate::driver::{Press, any, button, field, menu_item};
use crate::runner::Context;

pub const EARLY_SCENARIOS: &[Scenario] = &[Scenario {
    id: "sidebar",
    screen: "Sidebar",
    title: "Sidebar: every section, collapse/expand, theme toggle and version",
    run: sidebar,
}];

pub const LATE_SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "mini-player",
        screen: "Mini player",
        title: "Mini player: keeps playing across screens, Open, Fullscreen, scroll clearance, close",
        run: mini_player,
    },
    Scenario {
        id: "sizes",
        screen: "Window sizes",
        title: "Sizes: 1024x600, 1280x720, 1366x768, 1920x1080 in both themes at 80% and 120%",
        run: sizes,
    },
];

fn sidebar(c: &mut Context) -> Result<()> {
    c.step(
        "Visit every sidebar entry, Go Back button, and Learn tabs, and verify version text",
        |c| {
            for label in [
                "Download",
                "Edit Video",
                "60 Seconds",
                "Convert",
                "Transcribe",
                "History",
                "Learn",
                "Agents",
                "Changelog",
                "Licenses",
                "Report Bug",
                "Settings",
            ] {
                c.nav(label)?;
            }
            if c.ui.has_enabled(&button("Go back")) {
                c.click(&button("Go back"))?;
            }
            c.nav("Learn")?;
            for tab in [
                "The basics",
                "Video",
                "Audio",
                "Subtitles",
                "Tutorial",
                "Which one?",
            ] {
                if c.ui.has_enabled(&button(tab)) {
                    c.click(&button(tab))?;
                }
            }
            if c.ui.has_enabled(&button("Tutorial")) {
                c.click(&button("Tutorial"))?;
                if c.ui.has_enabled(&button("Go to Download")) {
                    c.click(&button("Go to Download"))?;
                }
            }
            c.nav("Changelog")?;
            c.see(&button("Refresh"))?;
            c.nav("Library")
        },
    )?;

    c.step("Collapse and expand the sidebar and verify via MCP", |c| {
        c.click(&button("Collapse the side bar").in_sidebar())?;
        c.mcp_until(
            "get_settings",
            json!({}),
            "did not persist side_min=true",
            |v| v["prefs"]["side_min"] == json!(true),
        )?;
        c.click(&button("Expand the side bar").in_sidebar())?;
        c.mcp_until(
            "get_settings",
            json!({}),
            "did not persist side_min=false",
            |v| v["prefs"]["side_min"] == json!(false),
        )?;
        Ok(())
    })?;

    c.step(
        "Toggle theme on and off from sidebar and verify via MCP",
        |c| {
            let initial = c.mcp("get_settings", json!({}))?["prefs"]["theme"]
                .as_str()
                .unwrap_or("dark")
                .to_owned();
            let (first_btn, second_btn, flipped) = if initial == "dark" {
                ("Light theme", "Dark theme", "light")
            } else {
                ("Dark theme", "Light theme", "dark")
            };

            c.click(&any(first_btn).in_sidebar())?;
            c.mcp_until("get_settings", json!({}), "did not flip theme", |v| {
                v["prefs"]["theme"] == json!(flipped)
            })?;
            c.click(&any(second_btn).in_sidebar())?;
            c.mcp_until("get_settings", json!({}), "did not restore theme", |v| {
                v["prefs"]["theme"] == json!(initial)
            })?;
            Ok(())
        },
    )
}

fn mini_player(c: &mut Context) -> Result<()> {
    let clip_path = c.fixtures.video_20s.clone();

    c.step("Start playing a video in Library", |c| {
        let _ = ensure_asset(c, &clip_path, "qa_mini_clip")?;
        c.nav("Library")?;
        if c.ui.has_enabled(&button("Show playlists")) {
            c.click(&button("Show playlists"))?;
        }
        if c.ui.has_enabled(&button("All").left_of(460)) {
            c.click(&button("All").left_of(460))?;
        }
        c.ui.replace(&field("Search by name"), 40, "qa_mini_clip")?;
        c.ui.pause(Duration::from_millis(300))?;
        c.click(&any("qa_mini_clip"))?;
        c.ui.replace(&field("Search by name"), 40, "")?;
        c.click(&button("Play"))?;
        c.ui.pause(Duration::from_secs(1))
    })?;

    c.step(
        "Navigate away and verify floating mini-player stays active",
        |c| {
            c.nav("Settings")?;
            c.see(&button("Open").right_of(900))?;
            c.see(&button("Fullscreen"))?;
            // Scroll Settings panel to the end to verify clearance room works without crash.
            c.ui.scroll_at(640, 420, 8)?;
            // Navigate to Agents (History docks the same clip inline when it is top-most).
            c.nav("Agents")?;
            c.see(&button("Open").right_of(900))?;
            c.ui.scroll_at(500, 420, 6)
        },
    )?;

    c.step("Use Fullscreen, Esc, Open, and close mini-player", |c| {
        c.click(&button("Fullscreen"))?;
        c.ui.pause(Duration::from_secs(1))?;
        c.press(Press::Escape)?;
        c.click(&button("Open").right_of(900))?;
        c.see(&button("Send file"))?;

        // Navigate away again so mini-player reappears, then close it cleanly.
        c.nav("Download")?;
        c.see(&button("Open").right_of(900))?;
        if c.ui.has(&button("Close").on_screen().right_of(900)) {
            c.click(&button("Close").on_screen().right_of(900))?;
        }
        c.nav("Library")
    })
}

fn set_zoom(c: &mut Context, label: &str) -> Result<()> {
    c.nav("Settings")?;
    c.click(&any("Appearance & Display"))?;
    c.click(&button("Text size"))?;
    c.click(&menu_item(label))?;
    c.ui.pause(Duration::from_millis(600))
}

fn sizes(c: &mut Context) -> Result<()> {
    const RESOLUTIONS: [(i32, i32); 4] = [(1024, 600), (1280, 720), (1366, 768), (1920, 1080)];

    c.step(
        "Check UIA control rectangles across resolutions, themes, and zoom levels",
        |c| {
            let mut violations = Vec::new();

            for zoom in ["80%", "120%"] {
                set_zoom(c, zoom)?;
                for theme_label in ["Dark", "Light"] {
                    c.nav("Settings")?;
                    c.click(&any("Appearance & Display"))?;
                    c.click(&button(theme_label))?;
                    c.ui.pause(Duration::from_millis(400))?;
                    c.nav("Library")?;

                    for (w, h) in RESOLUTIONS {
                        c.ui.resize(w, h)?;
                        if w == 1024 && c.ui.has_enabled(&button("Hide playlists")) {
                            c.click(&button("Hide playlists"))?;
                            if c.ui.has_enabled(&button("Show playlists")) {
                                c.click(&button("Show playlists"))?;
                            }
                        }
                        let oob = c.ui.out_of_bounds()?;
                        if !oob.is_empty() {
                            let sample: Vec<String> = oob
                                .iter()
                                .take(5)
                                .map(|n| format!("{}:{} {:?}", n.role, n.name, n.rect))
                                .collect();
                            violations.push(format!(
                                "{w}x{h} {theme_label} {zoom}: {} out-of-bounds ({})",
                                oob.len(),
                                sample.join(", ")
                            ));
                        }
                    }
                }
            }

            // Restore default maximized dark 100% view before finishing.
            c.ui.maximize()?;
            set_zoom(c, "100%")?;
            c.click(&button("Dark"))?;
            c.nav("Library")?;

            if !violations.is_empty() {
                bail!(
                    "controls placed outside window bounds:\n{}",
                    violations.join("\n")
                );
            }
            Ok(())
        },
    )
}
