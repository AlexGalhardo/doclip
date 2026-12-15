use std::path::Path;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    DownloadFormat, MediaPlatform, format_bytes, format_duration, sanitize_filename,
    vault_media_subdir,
};
use crate::i18n::tr;
use crate::ui::MemeVaultApp;
use crate::ui::common::{emerald_text, indigo, labeled_field};
use crate::ui::preview::render_preview_panel;

/// Two-stage download loading indicator.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadStage {
    Idle,
    /// Stage 1: fetching video metadata & preview thumbnail from URL.
    FetchingPreview,
    /// Stage 2: downloading video with live 0..100% progress.
    Downloading {
        percent: f32,
    },
}

pub struct DownloadUiState {
    pub url_input: Entity<InputState>,
    pub name_input: Entity<InputState>,
    pub format: DownloadFormat,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    pub stage: DownloadStage,
}

impl DownloadUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let url_input = cx.new(|cx| InputState::new(window, cx).placeholder("https://..."));
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. funny_clip"));
        Self {
            url_input,
            name_input,
            format: DownloadFormat::Mp4,
            target_vault_id: None,
            target_category_id: None,
            stage: DownloadStage::Idle,
        }
    }

    #[must_use]
    pub fn is_busy(&self) -> bool {
        !matches!(self.stage, DownloadStage::Idle)
    }
}

pub fn render_download_page(
    app: &MemeVaultApp,
    platform: MediaPlatform,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let dark = app.dark;
    let lang = app.lang;
    let snap = &app.snapshot;
    let selected_vault = app
        .download_ui
        .target_vault_id
        .or_else(|| snap.vaults.first().map(|v| v.id));
    let selected_vault_obj =
        selected_vault.and_then(|vid| snap.vaults.iter().find(|v| v.id == vid));
    let selected_cat = app
        .download_ui
        .target_category_id
        .or_else(|| snap.categories.first().map(|c| c.id));
    let recent: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| a.platform.eq_ignore_ascii_case(platform.as_str()))
        .take(15)
        .cloned()
        .collect();

    let raw_name = app.download_ui.name_input.read(cx).value().to_string();
    let preview_stem = if raw_name.trim().is_empty() {
        "<file_name>".to_string()
    } else {
        sanitize_filename(&raw_name, "meme")
    };
    let ext = app.download_ui.format.extension();
    let full_dest_path = if let Some(v) = selected_vault_obj {
        let sub_dir = vault_media_subdir(Path::new(&v.folder_path), ext);
        let abs_dir = std::path::absolute(&sub_dir).unwrap_or(sub_dir);
        abs_dir
            .join(format!("{preview_stem}.{ext}"))
            .display()
            .to_string()
    } else {
        "Create a Vault folder first.".into()
    };
    let copy_dest = full_dest_path.clone();

    let stage = app.download_ui.stage.clone();
    let busy = app.download_ui.is_busy();

    h_flex()
        .w_full()
        .items_start()
        .gap_5()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_4()
                .child(
                    v_flex()
                        .p_5()
                        .gap_4()
                        .rounded_xl()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .child(
                            div()
                                .text_base()
                                .font_bold()
                                .child(format!("Download · {}", platform.display_name())),
                        )
                        .child(labeled_field(
                            &format!(
                                "{} ({}) — paste full URL, max 10 min",
                                tr(lang, "dl.link_label"),
                                platform.url_placeholder()
                            ),
                            Input::new(&app.download_ui.url_input),
                            muted,
                        ))
                        .child(
                            h_flex()
                                .gap_3()
                                .child(
                                    labeled_field(
                                        &format!(
                                            "{} — unique title & filename on disk",
                                            tr(lang, "dl.name_label")
                                        ),
                                        Input::new(&app.download_ui.name_input),
                                        muted,
                                    )
                                    .flex_1(),
                                )
                                .child(labeled_field(
                                    tr(lang, "dl.format_label"),
                                    h_flex()
                                        .gap_2()
                                        .child(
                                            Button::new("dl-fmt-mp4")
                                                .when(
                                                    app.download_ui.format == DownloadFormat::Mp4,
                                                    ButtonVariants::primary,
                                                )
                                                .when(
                                                    app.download_ui.format != DownloadFormat::Mp4,
                                                    |b| b.outline(),
                                                )
                                                .label(".mp4")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.download_ui.format = DownloadFormat::Mp4;
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new("dl-fmt-mp3")
                                                .when(
                                                    app.download_ui.format == DownloadFormat::Mp3,
                                                    ButtonVariants::primary,
                                                )
                                                .when(
                                                    app.download_ui.format != DownloadFormat::Mp3,
                                                    |b| b.outline(),
                                                )
                                                .label(".mp3")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.download_ui.format = DownloadFormat::Mp3;
                                                    cx.notify();
                                                })),
                                        ),
                                    muted,
                                )),
                        )
                        .child(labeled_field(
                            tr(lang, "dl.vault_label"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .children(snap.vaults.iter().map(|v| {
                                    let vid = v.id;
                                    let active = selected_vault == Some(vid);
                                    Button::new(format!("dl-vault-{vid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(v.name.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.download_ui.target_vault_id = Some(vid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        // Explicit full destination path box + Copy Path button
                        .child(
                            v_flex()
                                .p_3()
                                .gap_1()
                                .rounded_lg()
                                .border_1()
                                .border_color(indigo().opacity(0.5))
                                .bg(theme.background)
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_bold()
                                                .text_color(indigo())
                                                .child(tr(lang, "dl.dest_label")),
                                        )
                                        .child(
                                            Button::new("dl-copy-dest")
                                                .outline()
                                                .small()
                                                .icon(IconName::Copy)
                                                .label(tr(lang, "btn.copy_path"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                copy_dest.clone(),
                                                            ),
                                                        );
                                                        this.toast_success(
                                                            "Destination path copied.",
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.foreground)
                                        .child(full_dest_path),
                                ),
                        )
                        .child(labeled_field(
                            tr(lang, "dl.category_label"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .children(snap.categories.iter().map(|c| {
                                    let cid = c.id;
                                    let active = selected_cat == Some(cid);
                                    Button::new(format!("dl-cat-{cid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(c.name.clone())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.download_ui.target_category_id = Some(cid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        .when(platform == MediaPlatform::Reddit, |card| {
                            let active_file = app
                                .tools
                                .cookies_file
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_default();
                            let active_browser =
                                app.tools.cookies_browser.clone().unwrap_or_default();
                            card.child(
                                v_flex()
                                    .p_3()
                                    .gap_2()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.background)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .child(tr(lang, "reddit.auth_title")),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("1. Open reddit.com in Brave, Chrome, Edge, or Firefox and sign in to your account.")
                                            .child("2. Install the free browser extension 'Get cookies.txt LOCALLY' and export your reddit.com cookies as cookies.txt.")
                                            .child("3. Click 'Select cookies.txt' below and choose the exported file (recommended on Windows — Brave/Chrome/Edge lock their live DB via DPAPI).")
                                            .child("4. Paste the Reddit post link above and click Download! (YouTube, X.com, Instagram, and TikTok never use Reddit browser cookies by default.)"),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                Button::new("reddit-pick-cookies")
                                                    .outline()
                                                    .small()
                                                    .icon(IconName::FolderOpen)
                                                    .label(tr(lang, "reddit.pick_cookies"))
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.pick_cookies_file(window, cx);
                                                        },
                                                    )),
                                            )
                                            .children(
                                                ["firefox", "chrome", "edge", "brave"]
                                                    .into_iter()
                                                    .map(|b| {
                                                        let active = active_browser == b;
                                                        Button::new(format!("reddit-browser-{b}"))
                                                            .small()
                                                            .when(active, ButtonVariants::primary)
                                                            .when(!active, |btn| btn.outline())
                                                            .label(b)
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.set_cookies_browser(
                                                                        b, window, cx,
                                                                    );
                                                                },
                                                            ))
                                                    }),
                                            )
                                            .when(
                                                !active_file.is_empty()
                                                    || !active_browser.is_empty(),
                                                |row| {
                                                    row.child(
                                                        Button::new("reddit-clear-cookies")
                                                            .ghost()
                                                            .small()
                                                            .label(tr(lang, "reddit.clear_cookies"))
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.clear_cookies(window, cx);
                                                                },
                                                            )),
                                                    )
                                                },
                                            ),
                                    )
                                    .when(!active_file.is_empty(), |box_el| {
                                        box_el.child(
                                            div()
                                                .text_xs()
                                                .text_color(emerald_text(dark))
                                                .truncate()
                                                .child(format!("cookies.txt: {active_file}")),
                                        )
                                    }),
                            )
                        })
                        // 2-Stage Loading Bar
                        .when(busy, |el| {
                            let (step1_done, pct, label_text) = match &stage {
                                DownloadStage::FetchingPreview => (
                                    false,
                                    18.0_f32,
                                    "Stage 1/2: Fetching URL metadata & preview...".to_string(),
                                ),
                                DownloadStage::Downloading { percent } => (
                                    true,
                                    *percent,
                                    format!("Stage 2/2: Downloading... {:.0}%", percent),
                                ),
                                DownloadStage::Idle => (false, 0.0, String::new()),
                            };
                            el.child(
                                v_flex()
                                    .p_3()
                                    .gap_2()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(indigo())
                                    .bg(theme.background)
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .text_xs()
                                            .child(
                                                div()
                                                    .font_semibold()
                                                    .text_color(if step1_done {
                                                        emerald_text(dark)
                                                    } else {
                                                        indigo()
                                                    })
                                                    .child(if step1_done {
                                                        "✓ Stage 1: Preview ready"
                                                    } else {
                                                        "⏳ Stage 1: Reading URL..."
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .font_semibold()
                                                    .text_color(if step1_done {
                                                        indigo()
                                                    } else {
                                                        muted
                                                    })
                                                    .child(if step1_done {
                                                        format!("⏳ Stage 2: {:.0}%", pct)
                                                    } else {
                                                        "Stage 2: Waiting...".to_string()
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(10.))
                                            .rounded_full()
                                            .bg(theme.secondary)
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(relative((pct / 100.0).clamp(0.04, 1.0)))
                                                    .bg(indigo()),
                                            ),
                                    )
                                    .child(div().text_xs().text_color(muted).child(label_text)),
                            )
                        })
                        .child(
                            Button::new("btn-start-download")
                                .primary()
                                .w_full()
                                .icon(IconName::ArrowDown)
                                .label(match &stage {
                                    DownloadStage::Idle => format!(
                                        "Download {} (.{}) — max 10 min",
                                        platform.display_name(),
                                        app.download_ui.format.extension()
                                    ),
                                    DownloadStage::FetchingPreview => {
                                        "Stage 1/2: Fetching preview...".to_string()
                                    }
                                    DownloadStage::Downloading { percent } => {
                                        format!("Stage 2/2: Downloading... {:.0}%", percent)
                                    }
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.start_platform_download(platform, window, cx);
                                })),
                        ),
                )
                // Recent downloads for this platform (showing creation date!)
                .child(
                    v_flex()
                        .p_4()
                        .gap_2()
                        .rounded_xl()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .child(div().text_sm().font_bold().child(format!(
                            "{} · {} ({})",
                            tr(lang, "dl.recent"),
                            platform.display_name(),
                            recent.len()
                        )))
                        .when(recent.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("No downloads from this platform yet."),
                            )
                        })
                        .children(recent.into_iter().map(|item| {
                            let id = item.id;
                            let for_prev = item.clone();
                            h_flex()
                                .justify_between()
                                .items_center()
                                .p_2()
                                .rounded_lg()
                                .border_1()
                                .border_color(theme.border)
                                .child(
                                    v_flex()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .truncate()
                                                .child(item.title.clone()),
                                        )
                                        .child(div().text_xs().text_color(muted).child(format!(
                                            "{} · {} · {} · {}",
                                            item.vault_name,
                                            format_duration(item.duration_secs),
                                            format_bytes(item.size_bytes),
                                            item.created_at
                                        ))),
                                )
                                .child(
                                    Button::new(format!("dl-prev-{id}"))
                                        .outline()
                                        .small()
                                        .icon(IconName::Play)
                                        .label(tr(lang, "btn.watch"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.select_and_play_asset(
                                                for_prev.clone(),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                        })),
                ),
        )
        .child(
            v_flex()
                .w(px(450.))
                .flex_shrink_0()
                .child(render_preview_panel(app, cx)),
        )
}
