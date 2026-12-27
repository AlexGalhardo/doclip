//! Shows what the robot can see: opens DoClip in a sandbox, navigates to a screen, optionally acts on it,
//! and prints the UIA controls that changed. This is how a scenario is written or repaired after the app changes.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use anyhow::Result;

use crate::driver::{Driver, InputMode, Press, any, button, field};
use crate::sandbox::{Binaries, PASSWORD, Sandbox, USERNAME};
use crate::win32;

/// Maps a short page slug (from `page:<slug>`) to its sidebar label in DoClip.
fn sidebar_label(page: &str) -> Option<&'static str> {
    match page.to_ascii_lowercase().as_str() {
        "library" | "home" => Some("Library"),
        "download" => Some("Download"),
        "edit" | "edit-video" | "edit_video" => Some("Edit Video"),
        "split60" | "60s" | "60-seconds" => Some("60 Seconds"),
        "history" => Some("History"),
        "assistants" | "mcp" => Some("Assistants"),
        "settings" | "configuracoes" => Some("Settings"),
        _ => None,
    }
}

/// `steps`: `page:<screen>` (or `route:<screen>`) opens DoClip and navigates there (`page:first-run` stops on
/// account creation); `click:<name>`, `field:<name>`, `at:<x>,<y>`, `type:<text>`, `resize:<w>x<h>`, `enter`,
/// `escape`, `tab`, `wait` act; every step prints what appeared.
pub fn run(binaries: Binaries, steps: &[String]) -> Result<()> {
    let mut sandbox = Sandbox::start(binaries)?;
    let _fixtures = sandbox.fixtures()?;
    let window = sandbox.open_app(&[])?;
    let mut ui = Driver::new(
        window,
        InputMode::Background,
        Duration::from_millis(450),
        Arc::new(AtomicBool::new(false)),
    )?;
    let mut signed_in = false;
    let mut seen = HashSet::new();

    for step in steps {
        let (verb, value) = step.split_once(':').unwrap_or((step.as_str(), ""));

        match verb {
            "page" | "route" => {
                if !value.eq_ignore_ascii_case("first-run")
                    && !value.eq_ignore_ascii_case("register")
                    && !signed_in
                {
                    if ui.has(&button("Create account")) {
                        ui.fill(&field("Username"), USERNAME)?;
                        ui.fill(&field("Password"), PASSWORD)?;
                        ui.click(&button("Create account"))?;
                        ui.click(&button("Enter DoClip"))?;
                    } else if ui.has(&button("Sign in")) {
                        ui.replace(&field("Username"), 40, USERNAME)?;
                        ui.replace(&field("Password"), 64, PASSWORD)?;
                        ui.click(&button("Sign in"))?;
                    }
                    ui.wait(&any("Library").in_sidebar())?;
                    signed_in = true;
                }
                if let Some(label) = sidebar_label(value) {
                    ui.click(&any(label).in_sidebar())?;
                    seen.clear();
                }
            }
            "click" => ui.click(&any(value))?,
            "field" => ui.click(&field(value))?,
            "at" => {
                let (x, y) = value.split_once(',').unwrap_or(("0", "0"));
                ui.click_at(x.parse()?, y.parse()?)?;
            }
            "resize" => {
                let (w, h) = value.split_once('x').unwrap_or(("1280", "720"));
                ui.resize(w.parse()?, h.parse()?)?;
            }
            "type" => ui.type_text(value)?,
            "enter" => ui.press(Press::Enter)?,
            "escape" => ui.press(Press::Escape)?,
            "tab" => ui.press(Press::Tab)?,
            _ => {}
        }

        ui.pause(Duration::from_secs(2))?;
        let mut now = HashSet::new();
        println!("=== {step}");

        for node in ui.snapshot()? {
            let line = format!(
                "{} '{}' @{},{}{}",
                node.role,
                node.name,
                node.rect[0],
                node.rect[1],
                if node.enabled { "" } else { " off" }
            );

            if !seen.contains(&line)
                && ![
                    "Minimize",
                    "Maximize",
                    "Restore",
                    "Close",
                    "Sistema",
                    "Minimizar",
                    "Restaurar",
                    "Fechar",
                ]
                .contains(&node.name.as_str())
            {
                println!("{line}");
            }

            now.insert(line);
        }

        seen = now;
        win32::screenshot(ui.window(), &sandbox.dir.join("last.bmp"))?;
    }

    println!("files in {}", sandbox.dir.display());

    Ok(())
}
