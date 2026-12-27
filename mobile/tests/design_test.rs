//! `ui/tokens.slint` is a copy of `shared/design.rs`; these tests fail when the two drift.

use app::design::{DARK, LIGHT, height, radius, text};
use app::domain::AccentColor;

const TOKENS: &str = include_str!("../ui/tokens.slint");

fn assert_declares(line: &str) {
    assert!(
        TOKENS.lines().any(|found| found.trim() == line),
        "ui/tokens.slint must declare `{line}`"
    );
}

#[test]
fn every_color_of_both_themes_matches_the_shared_tokens() {
    for ((name, dark), (_, light)) in DARK.colors().into_iter().zip(LIGHT.colors()) {
        assert_declares(&format!(
            "out property <color> {name}: root.dark ? #{dark:06x} : #{light:06x};"
        ));
    }
    assert_declares(&format!(
        "out property <color> scrim: root.dark ? #{:06x}{:02x} : #{:06x}{:02x};",
        DARK.scrim, DARK.scrim_alpha, LIGHT.scrim, LIGHT.scrim_alpha
    ));
}

#[test]
fn sizes_match_the_shared_tokens() {
    for (name, value) in [
        ("touch", height::TOUCH),
        ("radius-control", radius::CONTROL),
        ("radius-panel", radius::PANEL),
    ] {
        assert_declares(&format!("out property <length> {name}: {value}px;"));
    }
    // Text grows with the font size of the phone and never shrinks below the floor.
    assert_declares(&format!(
        "out property <length> text-caption: {}px * root.font-scale;",
        text::FLOOR
    ));
}

#[test]
fn the_accent_before_rust_fills_it_is_the_default_one() {
    let dark = AccentColor::default().tone(true);
    let light = AccentColor::default().tone(false);
    for (name, value) in [
        ("dark", dark.accent),
        ("dark-on", dark.foreground),
        ("dark-soft", dark.soft),
        ("dark-outline", dark.outline),
        ("light", light.accent),
        ("light-on", light.foreground),
        ("light-soft", light.soft),
        ("light-outline", light.outline),
    ] {
        assert_declares(&format!("{name}: #{value:06x},"));
    }
}
