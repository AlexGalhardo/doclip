//! `app.css` carries a copy of `shared/design.rs`: these tests keep the two equal.

use std::collections::HashMap;

use app::design::{DARK, LIGHT, Palette, height, radius, text};

const CSS: &str = include_str!("../resources/css/app.css");

/// The custom properties of every block whose selector line is exactly `selector`.
fn declarations(selector: &str) -> HashMap<&'static str, &'static str> {
    let opening = format!("{selector} {{");
    let mut inside = false;
    let mut found = HashMap::new();
    for line in CSS.lines() {
        if line == opening {
            inside = true;
        } else if line == "}" {
            inside = false;
        } else if inside
            && let Some(declaration) = line.trim().strip_prefix("--")
            && let Some((name, value)) = declaration.split_once(':')
        {
            found.insert(name, value.trim().trim_end_matches(';'));
        }
    }
    found
}

fn check_colors(selector: &str, palette: Palette) {
    let css = declarations(selector);
    for (name, color) in palette.colors() {
        let expected = format!("#{color:06x}");
        assert_eq!(
            css.get(name),
            Some(&expected.as_str()),
            "{selector} --{name}"
        );
    }
    let [_, red, green, blue] = palette.scrim.to_be_bytes();
    let alpha = f64::from(palette.scrim_alpha) / 255.0;
    let scrim = format!(
        "rgb({red} {green} {blue} / {})",
        (alpha * 100.0).round() / 100.0
    );
    assert_eq!(
        css.get("scrim"),
        Some(&scrim.as_str()),
        "{selector} --scrim"
    );
}

#[test]
fn style_sheet_colors_match_the_shared_palettes() {
    check_colors("html", DARK);
    check_colors("html:not(.dark)", LIGHT);
}

#[test]
fn style_sheet_sizes_match_the_shared_tokens() {
    let css = declarations("@theme inline");
    // `rem`, so every size follows the root size set for the monitor and the zoom.
    let rem = |pixels: u16| format!("{}rem", f64::from(pixels) / 16.0);
    for (name, pixels) in [
        ("text-title", text::TITLE),
        ("text-section", text::SECTION),
        ("text-body", text::BODY),
        ("text-support", text::SUPPORT),
        ("text-label", text::LABEL),
        ("text-floor", text::FLOOR),
    ] {
        let expected = format!("max({}, {}px)", rem(pixels), text::FLOOR);
        assert_eq!(css.get(name), Some(&expected.as_str()), "--{name}");
    }
    for (name, pixels) in [
        ("radius-control", radius::CONTROL),
        ("radius-panel", radius::PANEL),
        ("spacing-button", height::BUTTON),
        ("spacing-field", height::FIELD),
    ] {
        assert_eq!(css.get(name), Some(&rem(pixels).as_str()), "--{name}");
    }
}
