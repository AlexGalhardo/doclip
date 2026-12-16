use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{StyledExt as _, v_flex};
use gpui_kit::{App, Hsla, IntoElement, ParentElement as _, Styled, Window, div, px, rgb};

use crate::domain::{MediaPlatform, normalize_zoom_pct};
use crate::i18n::{Lang, tr};

/// All sidebar destinations (8 core DoClip sections + Configurações in footer).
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

/// Applies pure monochrome Black & White theme (Dark = #000000 bg / #FFFFFF text; Light = #FFFFFF bg / #000000 text)
/// and sets UI zoom consistently across Desktop.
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
            let surface = Hsla::from(rgb(0xfafafa));
            let border = Hsla::from(rgb(0x262626));
            let muted = Hsla::from(rgb(0x171717));
            theme.background = pure_white;
            theme.secondary = surface;
            theme.sidebar = pure_white;
            theme.popover = pure_white;
            theme.border = border;
            theme.input = border;
            theme.foreground = pure_black;
            theme.muted_foreground = muted;
            theme.secondary_foreground = pure_black;
            theme.accent_foreground = pure_black;
            theme.popover_foreground = pure_black;
            theme.sidebar_foreground = pure_black;
            theme.info_foreground = pure_black;
            theme.primary = pure_black;
            theme.primary_hover = Hsla::from(rgb(0x1f1f1f));
            theme.primary_active = Hsla::from(rgb(0x333333));
            theme.primary_foreground = pure_white;
        }
    }
    window.set_rem_size(base_rem);
    window.refresh();
}

/// Primary foreground/accent color for Pure Black & White theme.
#[must_use]
pub fn accent_fg(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        gpui_kit::black()
    }
}

/// Monochrome high-contrast accent (white in dark mode / black in light mode).
#[must_use]
pub fn indigo() -> Hsla {
    Hsla::from(rgb(0x737373))
}

#[must_use]
pub fn indigo_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x1a1a1a))
    } else {
        Hsla::from(rgb(0xebebeb))
    }
}

#[must_use]
pub fn emerald_text(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        gpui_kit::black()
    }
}

#[must_use]
pub fn emerald_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x171717))
    } else {
        Hsla::from(rgb(0xededed))
    }
}

#[must_use]
pub fn amber_text(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        gpui_kit::black()
    }
}

#[must_use]
pub fn red_danger() -> Hsla {
    Hsla::from(rgb(0x111111))
}

#[must_use]
pub fn red_danger_hover() -> Hsla {
    Hsla::from(rgb(0x2b2b2b))
}

#[must_use]
pub fn red_soft(dark: bool) -> Hsla {
    if dark {
        Hsla::from(rgb(0x1c1c1c))
    } else {
        Hsla::from(rgb(0xe5e5e5))
    }
}

#[must_use]
pub fn red_text(dark: bool) -> Hsla {
    if dark {
        gpui_kit::white()
    } else {
        gpui_kit::black()
    }
}

#[must_use]
pub fn parse_hex_color(_hex: &str) -> Hsla {
    Hsla::from(rgb(0x171717))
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
