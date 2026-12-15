use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{StyledExt as _, v_flex};
use gpui_kit::{App, Hsla, IntoElement, ParentElement as _, Styled, Window, div, px, rgb};

use crate::domain::{MediaPlatform, normalize_zoom_pct};
use crate::i18n::{Lang, tr};

/// All sidebar destinations (8 core MemeVault sections + Configurações in footer).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    Vault,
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
            Self::YouTube | Self::X | Self::Reddit | Self::Instagram | Self::TikTok => {
                tr(lang, "sub.download")
            }
            Self::EditVideo => tr(lang, "sub.edit_video"),
            Self::Split60 => tr(lang, "sub.split60"),
            Self::History => tr(lang, "sub.history"),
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
            | Self::EditVideo
            | Self::Split60
            | Self::History
            | Self::Mcp
            | Self::Configuracoes => None,
        }
    }
}

/// Applies dark/light theme, forces high-contrast pure black text in light mode, and sets UI zoom.
pub fn apply_theme_and_zoom(dark: bool, zoom_pct: u16, window: &mut Window, cx: &mut App) {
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
    let base_rem = px(16.0 * scale);
    let mono_rem = px(13.0 * scale);
    {
        let theme = Theme::global_mut(cx);
        theme.font_size = base_rem;
        theme.mono_font_size = mono_rem;
        if !dark {
            // Task 18: crisp black text across the entire Light theme for effortless readability
            let black = gpui_kit::black();
            let deep_black = gpui_kit::hsla(0.0, 0.0, 0.08, 1.0);
            theme.foreground = black;
            theme.muted_foreground = deep_black;
            theme.secondary_foreground = black;
            theme.accent_foreground = black;
            theme.popover_foreground = black;
            theme.sidebar_foreground = black;
            theme.info_foreground = black;
        }
    }
    window.set_rem_size(base_rem);
    window.refresh();
}

#[must_use]
pub fn indigo() -> Hsla {
    Hsla::from(rgb(0x4f46e5))
}

#[must_use]
pub fn indigo_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x1e1b4b))
    } else {
        Hsla::from(rgb(0xeef2ff))
    }
}

#[must_use]
pub fn emerald_text(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x34d399))
    } else {
        Hsla::from(rgb(0x047857))
    }
}

#[must_use]
pub fn emerald_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x064e3b))
    } else {
        Hsla::from(rgb(0xd1fae5))
    }
}

#[must_use]
pub fn amber_text(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0xfbbf24))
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
        Hsla::from(rgb(0x450a0a))
    } else {
        Hsla::from(rgb(0xfee2e2))
    }
}

#[must_use]
pub fn red_text(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0xfca5a5))
    } else {
        Hsla::from(rgb(0xb91c1c))
    }
}

#[must_use]
pub fn parse_hex_color(hex: &str) -> Hsla {
    let trimmed = hex.trim().trim_start_matches('#');
    if let Ok(val) = u32::from_str_radix(trimmed, 16) {
        Hsla::from(rgb(val))
    } else {
        indigo()
    }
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
