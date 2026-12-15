use gpui_kit::component::{StyledExt as _, v_flex};
use gpui_kit::{Hsla, IntoElement, ParentElement as _, Styled, div, rgb};

use crate::domain::MediaPlatform;

/// All sidebar destinations (8 core MemeVault sections + Configurações).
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
    Configuracoes,
}

impl PageId {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vault => "Vault",
            Self::YouTube => "YouTube",
            Self::X => "X.com",
            Self::Reddit => "Reddit",
            Self::Instagram => "Instagram",
            Self::TikTok => "TikTok",
            Self::EditVideo => "Edit Video",
            Self::Split60 => "60 seconds",
            Self::Configuracoes => "Configurações",
        }
    }

    #[must_use]
    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Vault => {
                "Gerencie pastas do PC, espaço em disco, categorias e previews de vídeos"
            }
            Self::YouTube => "Baixe vídeos e YouTube Shorts em .mp4 ou .mp3 (máx. 10 min)",
            Self::X => "Baixe vídeos do X.com em .mp4 ou .mp3 (máx. 10 min)",
            Self::Reddit => "Baixe vídeos do Reddit em .mp4 ou .mp3 (máx. 10 min)",
            Self::Instagram => "Baixe Instagram Reels em .mp4 ou .mp3 (máx. 10 min)",
            Self::TikTok => "Baixe vídeos curtos do TikTok em .mp4 ou .mp3 (máx. 10 min)",
            Self::EditVideo => {
                "Corte tempo (início → fim) e dimensões (crop x, y, largura, altura)"
            }
            Self::Split60 => "Corte vídeos (> 1 min e <= 10 min) automaticamente em blocos de 60s",
            Self::Configuracoes => {
                "Proteção de exclusão, zoom da interface, tela cheia, pastas uploads/exports e ferramentas"
            }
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
            Self::Vault | Self::EditVideo | Self::Split60 | Self::Configuracoes => None,
        }
    }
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
