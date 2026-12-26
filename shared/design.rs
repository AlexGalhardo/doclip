//! Design tokens shared by the desktop, web and Android versions (`design/v2`).
//!
//! The accent is not here: the user picks it, so it lives in `domain::AccentColor`. Its tone gives
//! the button color and text (`accent`, `foreground`) and the background of a selection (`soft`).

/// Neutral and status colors of one theme, as `0xRRGGBB`.
///
/// `text`, `muted`, `dim` and the status colors are readable on `bg`, `side`, `card` and `raised`.
/// On a selection and on a status background (`*_soft`) use only `text`, `muted` or that status
/// color. Accent text goes on `bg`, `side`, `card` or its own `soft`, not on `raised`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Window background and the inside of fields.
    pub bg: u32,
    /// Side bar, or the tab bar on Android.
    pub side: u32,
    /// Panels, dialogs and sheets.
    pub card: u32,
    /// Secondary buttons, the active segment and hovered rows.
    pub raised: u32,
    /// Dividers and panel edges. Too faint to be the only sign of a control: use `field` there.
    pub line: u32,
    /// Border of fields and other controls, on `bg`, `side` or `card`.
    pub field: u32,
    pub text: u32,
    pub muted: u32,
    /// Hints, placeholders and disabled labels.
    pub dim: u32,
    pub danger: u32,
    pub danger_soft: u32,
    pub warn: u32,
    pub warn_soft: u32,
    pub ok: u32,
    pub ok_soft: u32,
    pub info: u32,
    pub info_soft: u32,
    /// Cover behind a dialog or sheet, drawn with `scrim_alpha`.
    pub scrim: u32,
    pub scrim_alpha: u8,
}

pub const DARK: Palette = Palette {
    bg: 0x0b0d10,
    side: 0x101317,
    card: 0x14181d,
    raised: 0x1f252d,
    line: 0x272e37,
    field: 0x667080,
    text: 0xf4f6f8,
    muted: 0xa3adba,
    dim: 0x8590a0,
    danger: 0xff7b7b,
    danger_soft: 0x331a1c,
    warn: 0xf5b942,
    warn_soft: 0x30260f,
    ok: 0x4ade80,
    ok_soft: 0x12301f,
    info: 0x7ab8ff,
    info_soft: 0x14263a,
    scrim: 0x000000,
    scrim_alpha: 0xb3,
};

pub const LIGHT: Palette = Palette {
    bg: 0xf4f6f8,
    side: 0xffffff,
    card: 0xffffff,
    raised: 0xe9edf2,
    line: 0xdbe0e7,
    field: 0x848e9c,
    text: 0x14181d,
    muted: 0x525c6a,
    dim: 0x5f6a78,
    danger: 0xc21c1c,
    danger_soft: 0xfdecec,
    warn: 0x8a5300,
    warn_soft: 0xfdf1d8,
    ok: 0x136c34,
    ok_soft: 0xe3f3e8,
    info: 0x1d5fbf,
    info_soft: 0xe5effc,
    scrim: 0x14181d,
    scrim_alpha: 0x99,
};

impl Palette {
    /// Every opaque color with the name it has in style sheets, so each app can check its copy.
    #[must_use]
    pub const fn colors(&self) -> [(&'static str, u32); 17] {
        [
            ("bg", self.bg),
            ("side", self.side),
            ("card", self.card),
            ("raised", self.raised),
            ("line", self.line),
            ("field", self.field),
            ("text", self.text),
            ("muted", self.muted),
            ("dim", self.dim),
            ("danger", self.danger),
            ("danger-soft", self.danger_soft),
            ("warn", self.warn),
            ("warn-soft", self.warn_soft),
            ("ok", self.ok),
            ("ok-soft", self.ok_soft),
            ("info", self.info),
            ("info-soft", self.info_soft),
        ]
    }
}

/// Text sizes in logical pixels.
pub mod text {
    /// Title of the screen.
    pub const TITLE: u16 = 28;
    /// Title of a section.
    pub const SECTION: u16 = 21;
    /// Clip names, buttons, fields and running text.
    pub const BODY: u16 = 17;
    /// Playlist, size, date and other support text.
    pub const SUPPORT: u16 = 15;
    /// Field labels and times.
    pub const LABEL: u16 = 14;
    /// No text is smaller than this, on any screen.
    pub const FLOOR: u16 = 12;
}

/// Corner radii in logical pixels.
pub mod radius {
    /// Buttons, fields and rows.
    pub const CONTROL: u16 = 6;
    /// Panels and dialogs.
    pub const PANEL: u16 = 8;
}

/// Gaps and paddings in logical pixels, from tightest to widest.
pub const SPACING: [u16; 6] = [4, 8, 12, 16, 20, 24];

/// Heights of controls in logical pixels.
pub mod height {
    /// Buttons on a computer.
    pub const BUTTON: u16 = 44;
    /// Fields on a computer.
    pub const FIELD: u16 = 48;
    /// Smallest touch target on Android.
    pub const TOUCH: u16 = 48;
}

#[cfg(test)]
mod tests {
    use super::{DARK, LIGHT, Palette};
    use crate::domain::AccentColor;

    const TEXT_MIN: f64 = 4.5;
    const CONTROL_MIN: f64 = 3.0;

    fn contrast_ratio(a: u32, b: u32) -> f64 {
        let luminance = |rgb: u32| {
            let channel = |shift: u32| {
                let value = f64::from((rgb >> shift) & 0xff) / 255.0;
                if value <= 0.040_45 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn themes() -> [(&'static str, bool, Palette); 2] {
        [("dark", true, DARK), ("light", false, LIGHT)]
    }

    fn assert_contrast(what: &str, color: u32, background: u32, min: f64) {
        let ratio = contrast_ratio(color, background);
        assert!(ratio >= min, "{what}: {ratio:.2} is below {min}");
    }

    #[test]
    fn text_and_status_colors_are_readable_on_every_surface() {
        for (theme, _, p) in themes() {
            let surfaces = [
                ("bg", p.bg),
                ("side", p.side),
                ("card", p.card),
                ("raised", p.raised),
            ];
            let colors = [
                ("text", p.text),
                ("muted", p.muted),
                ("dim", p.dim),
                ("danger", p.danger),
                ("warn", p.warn),
                ("ok", p.ok),
                ("info", p.info),
            ];
            for (surface, background) in surfaces {
                for (name, color) in colors {
                    let what = format!("{theme}: {name} on {surface}");
                    assert_contrast(&what, color, background, TEXT_MIN);
                }
            }
        }
    }

    #[test]
    fn messages_are_readable_on_their_status_background() {
        for (theme, _, p) in themes() {
            for (name, color, background) in [
                ("danger", p.danger, p.danger_soft),
                ("warn", p.warn, p.warn_soft),
                ("ok", p.ok, p.ok_soft),
                ("info", p.info, p.info_soft),
            ] {
                for (kind, on_top) in [("status", color), ("text", p.text), ("muted", p.muted)] {
                    let what = format!("{theme}: {kind} on {name}-soft");
                    assert_contrast(&what, on_top, background, TEXT_MIN);
                }
            }
        }
    }

    #[test]
    fn control_borders_are_visible_where_fields_are_drawn() {
        for (theme, _, p) in themes() {
            for (surface, background) in [("bg", p.bg), ("side", p.side), ("card", p.card)] {
                let what = format!("{theme}: field border on {surface}");
                assert_contrast(&what, p.field, background, CONTROL_MIN);
            }
        }
    }

    #[test]
    fn every_accent_works_on_the_surfaces_of_both_themes() {
        for (theme, dark, p) in themes() {
            for accent in AccentColor::ALL {
                let code = accent.code();
                let tone = accent.tone(dark);
                let check = |what: &str, color, background, min| {
                    assert_contrast(&format!("{theme} {code}: {what}"), color, background, min);
                };
                check("button text", tone.foreground, tone.accent, TEXT_MIN);
                check("accent text on bg", tone.accent, p.bg, TEXT_MIN);
                check("accent text on side", tone.accent, p.side, TEXT_MIN);
                check("accent text on card", tone.accent, p.card, TEXT_MIN);
                check("accent text on soft", tone.accent, tone.soft, TEXT_MIN);
                check("text on soft", p.text, tone.soft, TEXT_MIN);
                check("muted on soft", p.muted, tone.soft, TEXT_MIN);
                // Progress bars and switches; accent text is not used on this surface.
                check("accent shape on raised", tone.accent, p.raised, CONTROL_MIN);
            }
        }
    }

    #[test]
    fn color_names_are_unique() {
        let mut names: Vec<_> = DARK.colors().into_iter().map(|(name, _)| name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), DARK.colors().len());
    }
}
