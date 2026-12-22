use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{StyledExt as _, v_flex};
use gpui_kit::{App, Hsla, IntoElement, ParentElement as _, Styled, Window, div, px, rgb};

use crate::domain::{AccentColor, DisplayProfile, MediaPlatform, normalize_zoom_pct};
use crate::i18n::{Lang, tr};

/// All sidebar destinations (Home, Library + 5 download platforms + Edit Video + 60s + History + MCP + Settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    Vault,
    Library,
    YouTube,
    X,
    Reddit,
    Instagram,
    TikTok,
    EditVideo,
    Split60,
    History,
    Mcp,
    Configuracoes,
}

impl PageId {
    #[must_use]
    pub fn label_for(self, lang: Lang) -> &'static str {
        match self {
            Self::Vault => tr(lang, "nav.home"),
            Self::Library => tr(lang, "nav.library"),
            Self::YouTube => "YouTube",
            Self::X => "X.com",
            Self::Reddit => "Reddit",
            Self::Instagram => "Instagram",
            Self::TikTok => "TikTok",
            Self::EditVideo => tr(lang, "nav.edit_video"),
            Self::Split60 => tr(lang, "nav.split60"),
            Self::History => tr(lang, "nav.history"),
            Self::Mcp => tr(lang, "nav.mcp"),
            Self::Configuracoes => tr(lang, "nav.settings"),
        }
    }

    #[must_use]
    pub fn subtitle_for(self, lang: Lang) -> &'static str {
        match self {
            Self::Vault => tr(lang, "sub.home"),
            Self::Library => tr(lang, "sub.library"),
            Self::YouTube | Self::X | Self::Reddit | Self::Instagram | Self::TikTok => {
                tr(lang, "sub.download")
            }
            Self::EditVideo => tr(lang, "edit.steps"),
            Self::Split60 => tr(lang, "split.intro"),
            Self::History => tr(lang, "history.intro"),
            Self::Mcp => tr(lang, "sub.mcp"),
            Self::Configuracoes => tr(lang, "sub.settings"),
        }
    }

    #[must_use]
    pub const fn download_platform(self) -> Option<MediaPlatform> {
        match self {
            Self::YouTube => Some(MediaPlatform::YouTube),
            Self::X => Some(MediaPlatform::X),
            Self::Reddit => Some(MediaPlatform::Reddit),
            Self::Instagram => Some(MediaPlatform::Instagram),
            Self::TikTok => Some(MediaPlatform::TikTok),
            Self::Vault
            | Self::Library
            | Self::EditVideo
            | Self::Split60
            | Self::History
            | Self::Mcp
            | Self::Configuracoes => None,
        }
    }
}

/// Applies the DoClip theme (high-contrast monochrome Dark mode; soft, airy gray-toned Light mode),
/// subtle architectural border radii (`4px` / `6px`), and monitor-adaptive UI typography + zoom.
pub fn apply_theme_and_zoom(
    dark: bool,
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

    let pct = normalize_zoom_pct(zoom_pct);
    let scale = f32::from(pct) / 100.0;
    let base_rem = px(display.base_font_px * scale);
    let mono_rem = px(display.mono_font_px * scale);
    {
        let theme = Theme::global_mut(cx);
        theme.font_size = base_rem;
        theme.mono_font_size = mono_rem;
        // Subtle, crisp corner radii across buttons, inputs, cards, and popovers
        theme.radius = px(4.0);
        theme.radius_lg = px(6.0);
        let pure_black = gpui_kit::black();
        let pure_white = gpui_kit::white();
        if dark {
            let surface = Hsla::from(rgb(0x0a0a0a));
            let border = Hsla::from(rgb(0x262626));
            let muted = Hsla::from(rgb(0xd4d4d4));
            theme.background = pure_black;
            theme.secondary = surface;
            theme.sidebar = pure_black;
            theme.popover = surface;
            theme.border = border;
            theme.input = border;
            theme.foreground = pure_white;
            theme.muted_foreground = muted;
            theme.secondary_foreground = pure_white;
            theme.accent_foreground = pure_white;
            theme.popover_foreground = pure_white;
            theme.sidebar_foreground = pure_white;
            theme.info_foreground = pure_white;
            theme.primary = pure_white;
            theme.primary_hover = Hsla::from(rgb(0xe5e5e5));
            theme.primary_active = Hsla::from(rgb(0xd4d4d4));
            theme.primary_foreground = pure_black;
        } else {
            let canvas = pure_white;
            let surface = Hsla::from(rgb(0xf8f9fb));
            let border = Hsla::from(rgb(0xe2e6ec));
            let input_border = Hsla::from(rgb(0xd5dbe3));
            let ink = Hsla::from(rgb(0x1e293b));
            let muted = Hsla::from(rgb(0x64748b));
            theme.background = canvas;
            theme.secondary = surface;
            theme.sidebar = surface;
            theme.popover = pure_white;
            theme.border = border;
            theme.input = input_border;
            theme.foreground = ink;
            theme.muted_foreground = muted;
            theme.secondary_foreground = ink;
            theme.accent_foreground = ink;
            theme.popover_foreground = ink;
            theme.sidebar_foreground = ink;
            theme.info_foreground = ink;
            theme.primary = ink;
            theme.primary_hover = Hsla::from(rgb(0x334155));
            theme.primary_active = Hsla::from(rgb(0x475569));
            theme.primary_foreground = pure_white;
        }
    }
    window.set_rem_size(base_rem);
    window.refresh();
}

/// Primary foreground/accent color (white in dark mode; soft slate-800 in light mode).
#[must_use]
pub fn accent_fg(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        Hsla::from(rgb(0x1e293b))
    }
}

/// Neutral muted accent for subtle highlights.
#[must_use]
pub fn indigo() -> Hsla {
    Hsla::from(rgb(0x94a3b8))
}

#[must_use]
pub fn indigo_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x1a1a1a))
    } else {
        Hsla::from(rgb(0xeef2f6))
    }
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
    let color = |value: u32| Hsla::from(rgb(value));
    Highlight {
        color: color(tone.accent),
        foreground: color(tone.foreground),
        soft: color(tone.soft),
        outline: color(tone.outline),
    }
}

/// Status text: monochrome in dark mode, accented in light mode.
#[must_use]
pub fn status_text(accent: AccentColor, dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        highlight(accent, false).color
    }
}

#[must_use]
pub fn status_soft(accent: AccentColor, dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x171717))
    } else {
        highlight(accent, false).soft
    }
}

#[must_use]
pub fn amber_text(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        Hsla::from(rgb(0xb45309))
    }
}

#[must_use]
pub fn red_danger() -> Hsla {
    Hsla::from(rgb(0xdc2626))
}

#[must_use]
pub fn red_danger_hover() -> Hsla {
    Hsla::from(rgb(0xb91c1c))
}

#[must_use]
pub fn red_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x1c1c1c))
    } else {
        Hsla::from(rgb(0xfef2f2))
    }
}

#[must_use]
pub fn red_text(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        Hsla::from(rgb(0xdc2626))
    }
}

/// Parses a `#RRGGBB` hex string into an `Hsla` color (falls back to neutral slate if malformed).
#[must_use]
pub fn parse_hex_color(hex: &str) -> Hsla {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() == 6
        && let Ok(val) = u32::from_str_radix(trimmed, 16)
    {
        return Hsla::from(rgb(val));
    }
    Hsla::from(rgb(0x10b981))
}

/// Consistent labeled input/control wrapper.
pub fn labeled_field(label: &str, control: impl IntoElement, muted: Hsla) -> gpui_kit::Div {
    v_flex()
        .gap_1()
        .min_w_0()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(muted)
                .child(label.to_string()),
        )
        .child(control)
}
