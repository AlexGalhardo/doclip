use std::borrow::Cow;

use gpui_kit::component::theme::{Theme, ThemeColor, ThemeMode};
use gpui_kit::{App, Hsla, Window, px, rgb};

use crate::design::{DARK, LIGHT, Palette, radius};
use crate::domain::{AccentColor, DisplayProfile, normalize_zoom_pct};
use crate::i18n::{Lang, tr};
use crate::learn;

/// All sidebar destinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    Library,
    Download,
    EditVideo,
    Split60,
    Convert,
    Transcribe,
    History,
    Mcp,
    Configuracoes,
    Changelog,
    Learn,
    Licenses,
    ReportBug,
}

impl PageId {
    #[must_use]
    pub fn label_for(self, lang: Lang) -> &'static str {
        match self {
            Self::Library => tr(lang, "nav.library"),
            Self::Download => tr(lang, "ui.nav.download"),
            Self::EditVideo => tr(lang, "nav.edit_video"),
            Self::Split60 => tr(lang, "nav.split60"),
            Self::Convert => tr(lang, "nav.convert"),
            Self::Transcribe => tr(lang, "nav.transcribe"),
            Self::History => tr(lang, "nav.history"),
            Self::Mcp => tr(lang, "ui.nav.assistants"),
            Self::Configuracoes => tr(lang, "nav.settings"),
            Self::Changelog => tr(lang, "ui.nav.changelog"),
            Self::Learn => tr(lang, "ui.nav.learn"),
            Self::Licenses => tr(lang, "nav.licenses"),
            Self::ReportBug => tr(lang, "nav.report_bug"),
        }
    }

    #[must_use]
    pub fn subtitle_for(self, lang: Lang) -> &'static str {
        match self {
            Self::Library => tr(lang, "sub.library"),
            Self::Download => tr(lang, "ui.sub.download"),
            Self::EditVideo => tr(lang, "ui.sub.edit"),
            Self::Split60 => tr(lang, "ui.sub.split"),
            Self::Convert => tr(lang, "sub.convert"),
            Self::Transcribe => tr(lang, "sub.transcribe"),
            Self::History => tr(lang, "ui.sub.history"),
            Self::Mcp => tr(lang, "ui.sub.assistants"),
            Self::Configuracoes => "",
            Self::Changelog => tr(lang, "ui.sub.changelog"),
            // Of the first tab: the header shows the one of the open tab.
            Self::Learn => learn::content(lang).tabs[0].subtitle,
            Self::Licenses => tr(lang, "sub.licenses"),
            Self::ReportBug => tr(lang, "sub.report_bug"),
        }
    }

    #[must_use]
    pub const fn telemetry_area(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Download => "download",
            Self::EditVideo => "edit",
            Self::Split60 => "split",
            Self::Convert => "convert",
            Self::Transcribe => "transcribe",
            Self::History => "history",
            Self::Mcp => "mcp",
            Self::Configuracoes => "settings",
            Self::Changelog => "changelog",
            Self::Learn => "learn",
            Self::Licenses => "licenses",
            Self::ReportBug => "report_bug",
        }
    }
}

pub const FONT_FAMILY: &str = "Inter";
/// The three weights the design uses, under the licence in `assets/fonts/Inter-OFL.txt`.
const FONTS: [&[u8]; 3] = [
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Inter-Bold.ttf"),
];

/// Registers the embedded fonts. Without them the text falls back to a system font.
///
/// # Errors
/// Returns the reason when the text system rejects a font.
pub fn load_fonts(cx: &App) -> Result<(), String> {
    cx.text_system()
        .add_fonts(FONTS.iter().map(|font| Cow::Borrowed(*font)).collect())
        .map_err(|err| format!("Cannot load the interface font: {err}"))
}

fn color(value: u32) -> Hsla {
    Hsla::from(rgb(value))
}

/// The colors of one theme, from the tokens of `shared/design.rs` and the chosen accent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ui {
    pub bg: Hsla,
    pub side: Hsla,
    pub card: Hsla,
    pub raised: Hsla,
    pub line: Hsla,
    pub field: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub dim: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    pub warn: Hsla,
    pub warn_soft: Hsla,
    pub ok: Hsla,
    pub ok_soft: Hsla,
    pub info: Hsla,
    pub info_soft: Hsla,
    pub scrim: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    /// Background of a selection.
    pub soft: Hsla,
}

impl Ui {
    #[must_use]
    pub fn new(dark: bool, accent: AccentColor) -> Self {
        let palette: Palette = if dark { DARK } else { LIGHT };
        let tone = accent.tone(dark);
        let mut scrim = color(palette.scrim);
        scrim.a = f32::from(palette.scrim_alpha) / 255.0;
        Self {
            bg: color(palette.bg),
            side: color(palette.side),
            card: color(palette.card),
            raised: color(palette.raised),
            line: color(palette.line),
            field: color(palette.field),
            text: color(palette.text),
            muted: color(palette.muted),
            dim: color(palette.dim),
            danger: color(palette.danger),
            danger_soft: color(palette.danger_soft),
            warn: color(palette.warn),
            warn_soft: color(palette.warn_soft),
            ok: color(palette.ok),
            ok_soft: color(palette.ok_soft),
            info: color(palette.info),
            info_soft: color(palette.info_soft),
            scrim,
            accent: color(tone.accent),
            on_accent: color(tone.foreground),
            soft: color(tone.soft),
        }
    }

    /// Maps the tokens onto the colors GPUI Kit components read.
    fn paint(self, theme: &mut ThemeColor) {
        let hover = |base: Hsla| base.blend(self.text.opacity(0.08));
        let pressed = |base: Hsla| base.blend(self.text.opacity(0.14));

        theme.background = self.bg;
        theme.foreground = self.text;
        theme.border = self.line;
        theme.input = self.field;
        theme.caret = self.text;
        theme.ring = self.accent;
        theme.selection = self.accent.opacity(0.35);
        theme.link = self.accent;
        theme.link_hover = self.accent;
        theme.link_active = self.accent;
        theme.overlay = self.scrim;

        theme.muted = self.raised;
        theme.muted_foreground = self.muted;
        theme.popover = self.card;
        theme.popover_foreground = self.text;
        theme.accent = self.raised;
        theme.accent_foreground = self.text;
        theme.secondary = self.card;
        theme.secondary_foreground = self.text;
        theme.secondary_hover = self.raised;
        theme.secondary_active = self.raised;

        theme.primary = self.accent;
        theme.primary_foreground = self.on_accent;
        theme.primary_hover = hover(self.accent);
        theme.primary_active = pressed(self.accent);
        theme.button_primary = self.accent;
        theme.button_primary_foreground = self.on_accent;
        theme.button_primary_hover = hover(self.accent);
        theme.button_primary_active = pressed(self.accent);
        theme.button = self.raised;
        theme.button_foreground = self.text;
        theme.button_hover = hover(self.raised);
        theme.button_active = pressed(self.raised);
        theme.button_secondary = self.raised;
        theme.button_secondary_foreground = self.text;
        theme.button_secondary_hover = hover(self.raised);
        theme.button_secondary_active = pressed(self.raised);

        theme.danger = self.danger;
        theme.danger_foreground = self.bg;
        theme.danger_hover = hover(self.danger);
        theme.danger_active = pressed(self.danger);
        theme.button_danger = self.danger_soft;
        theme.button_danger_foreground = self.danger;
        theme.button_danger_hover = hover(self.danger_soft);
        theme.button_danger_active = pressed(self.danger_soft);
        theme.success = self.ok;
        theme.success_foreground = self.bg;
        theme.warning = self.warn;
        theme.warning_foreground = self.bg;
        theme.info = self.info;
        theme.info_foreground = self.bg;

        theme.sidebar = self.side;
        theme.sidebar_foreground = self.text;
        theme.sidebar_border = self.line;
        theme.sidebar_accent = self.soft;
        theme.sidebar_accent_foreground = self.text;
        theme.sidebar_primary = self.accent;
        theme.sidebar_primary_foreground = self.on_accent;
        theme.title_bar = self.side;
        theme.title_bar_border = self.line;

        theme.list = self.card;
        theme.list_hover = self.raised;
        theme.list_active = self.soft;
        theme.list_active_border = self.accent;
        theme.slider_bar = self.accent;
        theme.slider_thumb = self.accent;
        theme.progress_bar = self.accent;
        theme.switch = self.field;
        theme.switch_thumb = self.on_accent;
        theme.scrollbar = gpui_kit::transparent_black();
        theme.scrollbar_thumb = self.field.opacity(0.6);
        theme.scrollbar_thumb_hover = self.field;
    }
}

/// Applies the design tokens, corner radii and the monitor-adaptive text size plus zoom.
pub fn apply_theme_and_zoom(
    dark: bool,
    accent: AccentColor,
    zoom_pct: u16,
    display: DisplayProfile,
    window: &mut Window,
    cx: &mut App,
) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        Some(window),
        cx,
    );

    let ui = Ui::new(dark, accent);
    let scale = f32::from(normalize_zoom_pct(zoom_pct)) / 100.0;
    // Components size their small text from the root size, which keeps it at 12 px or more.
    let base_rem = px((display.base_font_px * scale).max(14.0));
    let mono_rem = px(display.mono_font_px * scale);
    Theme::update(cx, |theme| {
        theme.font_family = FONT_FAMILY.into();
        theme.font_size = base_rem;
        theme.mono_font_size = mono_rem;
        theme.radius = px((f32::from(radius::CONTROL) * display.scale * scale).round());
        theme.radius_lg = px((f32::from(radius::PANEL) * display.scale * scale).round());
        ui.paint(&mut theme.colors);
    });
    window.set_rem_size(base_rem);
    window.refresh();
}

/// The accent chosen in Settings, resolved for one theme.
#[derive(Debug, Clone, Copy)]
pub struct Highlight {
    pub color: Hsla,
    pub foreground: Hsla,
    pub soft: Hsla,
    pub outline: Hsla,
}

/// Pass `dark = true` over black video, whatever the app theme is.
#[must_use]
pub fn highlight(accent: AccentColor, dark: bool) -> Highlight {
    let tone = accent.tone(dark);
    Highlight {
        color: color(tone.accent),
        foreground: color(tone.foreground),
        soft: color(tone.soft),
        outline: color(tone.outline),
    }
}

fn written_size(bytes: u64, lang: Lang, whole: bool) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let decimals = usize::from(unit > 0 && !(whole && unit < 3));
    let mut number = format!("{value:.decimals$}");
    if lang != Lang::En {
        number = number.replace('.', ",");
    }
    format!("{number} {}", UNITS[unit])
}

/// A size with one decimal, written as the language writes numbers: `179,9 MB` in pt and es.
#[must_use]
pub fn size_label(bytes: u64, lang: Lang) -> String {
    written_size(bytes, lang, false)
}

/// A size without decimals up to megabytes, for the narrow list of playlists: `571 MB`.
#[must_use]
pub fn short_size_label(bytes: u64, lang: Lang) -> String {
    written_size(bytes, lang, true)
}

/// Categories are stored in capitals; people read `Sci fi`.
#[must_use]
pub fn category_title(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
    })
}

/// Parses a `#RRGGBB` hex string, such as the color of a category. `None` if it is malformed.
#[must_use]
pub fn parse_hex_color(hex: &str) -> Option<Hsla> {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() != 6 {
        return None;
    }
    u32::from_str_radix(trimmed, 16).ok().map(color)
}

#[cfg(test)]
mod tests {
    // Not `super::*`, which would pull in GPUI's `test` attribute.
    use super::{FONTS, Ui, parse_hex_color, short_size_label, size_label};
    use crate::domain::AccentColor;
    use crate::i18n::Lang;

    #[test]
    fn the_theme_takes_its_colors_from_the_design_tokens() {
        for dark in [true, false] {
            let palette = if dark {
                crate::design::DARK
            } else {
                crate::design::LIGHT
            };
            for accent in AccentColor::ALL {
                let ui = Ui::new(dark, accent);
                let tone = accent.tone(dark);
                assert_eq!(Some(ui.bg), parse_hex_color(&format!("{:06x}", palette.bg)));
                assert_eq!(
                    Some(ui.accent),
                    parse_hex_color(&format!("{:06x}", tone.accent))
                );
                assert_eq!(
                    Some(ui.danger),
                    parse_hex_color(&format!("{:06x}", palette.danger))
                );
                assert_ne!(ui.danger, ui.text, "a status color keeps its meaning");
                assert_ne!(ui.warn, ui.text);
                assert_ne!(ui.ok, ui.text);
            }
        }
    }

    #[test]
    fn the_embedded_font_is_truetype_and_small() {
        assert!(FONTS.iter().all(|font| font.starts_with(&[0, 1, 0, 0])));
        let total: usize = FONTS.iter().map(|font| font.len()).sum();
        assert!(total < 2 * 1024 * 1024, "{total} bytes");
    }

    fn is_key(name: &str) -> bool {
        name.contains('.')
            && !name.starts_with('.')
            && !name.ends_with('.')
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
    }

    /// The string literals written inside the call that starts at `rest`.
    fn literals_of_the_call(rest: &str) -> Vec<&str> {
        let mut depth = 1;
        let mut open = None;
        let mut literals = Vec::new();
        for (at, c) in rest.char_indices() {
            match (open, c) {
                (Some(from), '"') => {
                    literals.push(&rest[from..at]);
                    open = None;
                }
                (Some(_), _) => {}
                (None, '"') => open = Some(at + 1),
                (None, '(') => depth += 1,
                (None, ')') => depth -= 1,
                (None, _) => {}
            }
            if depth == 0 {
                break;
            }
        }
        literals
    }

    /// The text keys of one source file: what is given to `tr`, and every `ui.` literal, which
    /// also covers the keys that reach `tr` through a variable.
    fn keys_of(source: &str, keys: &mut std::collections::BTreeSet<String>) {
        for (at, call) in source.match_indices("tr(") {
            let part_of_a_name = source[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
            if !part_of_a_name {
                let literals = literals_of_the_call(&source[at + call.len()..]);
                keys.extend(
                    literals
                        .into_iter()
                        .filter(|l| is_key(l))
                        .map(str::to_string),
                );
            }
        }
        for rest in source.split("\"ui.").skip(1) {
            if let Some((name, _)) = rest.split_once('"') {
                let key = format!("ui.{name}");
                if is_key(&key) {
                    keys.insert(key);
                }
            }
        }
    }

    fn keys_under(dir: &std::path::Path, keys: &mut std::collections::BTreeSet<String>) {
        for entry in std::fs::read_dir(dir).expect("sources").flatten() {
            let path = entry.path();
            if path.is_dir() {
                keys_under(&path, keys);
            } else if path.extension().is_some_and(|e| e == "rs") {
                keys_of(&std::fs::read_to_string(path).expect("read source"), keys);
            }
        }
    }

    /// A key without a translation shows as an empty text.
    #[test]
    fn every_text_key_of_the_desktop_is_translated() {
        let mut keys = std::collections::BTreeSet::new();
        keys_under(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut keys,
        );
        assert!(keys.contains("ui.lib.search"), "{keys:?}");
        assert!(keys.contains("cfg.auto_logout_desc"), "{keys:?}");

        let missing: Vec<&String> = keys
            .iter()
            .filter(|key| {
                crate::i18n::Lang::all()
                    .iter()
                    .any(|&lang| crate::i18n::tr(lang, key).is_empty())
            })
            .collect();
        assert!(missing.is_empty(), "add to shared/i18n.rs: {missing:?}");
    }

    #[test]
    fn sizes_are_written_as_the_language_writes_numbers() {
        const MB: u64 = 1024 * 1024;
        let bytes = 179 * MB + 921 * 1024;
        assert_eq!(size_label(bytes, Lang::En), "179.9 MB");
        assert_eq!(size_label(bytes, Lang::Pt), "179,9 MB");
        assert_eq!(size_label(bytes, Lang::Es), "179,9 MB");
        assert_eq!(short_size_label(571 * MB + 300 * 1024, Lang::Pt), "571 MB");
        assert_eq!(short_size_label(1536 * MB, Lang::Pt), "1,5 GB");
        assert_eq!(size_label(0, Lang::Pt), "0 B");
    }

    #[test]
    fn category_colors_are_parsed_or_refused() {
        assert!(parse_hex_color("#2dd4a7").is_some());
        assert!(parse_hex_color("2dd4a7").is_some());
        assert!(parse_hex_color("#fff").is_none());
        assert!(parse_hex_color("green!").is_none());
    }
}
