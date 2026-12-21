use std::path::Path;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    DownloadFormat, MediaPlatform, format_bytes, format_duration, sanitize_filename,
    vault_media_subdir,
};
use crate::i18n::tr;
use crate::ui::DoClipApp;
use crate::ui::common::{accent_fg, indigo_soft, labeled_field};
use crate::ui::preview::render_preview_panel;

/// Active vertical dropdown menu on the Download page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadDropdown {
    Folder,
    Category,
}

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
    pub open_dropdown: Option<DownloadDropdown>,
    pub stage: DownloadStage,
}

impl DownloadUiState {
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let url_input = cx.new(|cx| InputState::new(window, cx).placeholder("https://..."));
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. gta6_clip"));
        Self {
            url_input,
            name_input,
            format: DownloadFormat::Mp4,
            target_vault_id: None,
            target_category_id: None,
            open_dropdown: None,
            stage: DownloadStage::Idle,
        }
    }

    #[must_use]
    pub fn is_busy(&self) -> bool {
        !matches!(self.stage, DownloadStage::Idle)
    }
}

fn full_width_trigger_style() -> StyleRefinement {
    let mut style = StyleRefinement::default();
    style.size.width = Some(relative(1.0).into());
    style
}

pub fn render_download_page(
    app: &DoClipApp,
    platform: MediaPlatform,
    cx: &mut Context<DoClipApp>,
) -> impl IntoElement {
    let border = cx.theme().border;
    let bg_secondary = cx.theme().secondary;
    let bg_primary = cx.theme().background;
    let fg = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;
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
    let selected_cat_obj =
        selected_cat.and_then(|cid| snap.categories.iter().find(|c| c.id == cid));
    let recent: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| a.platform.eq_ignore_ascii_case(platform.as_str()))
        .take(12)
        .cloned()
        .collect();

    let raw_name = app.download_ui.name_input.read(cx).value().to_string();
    let preview_stem = if raw_name.trim().is_empty() {
        "<clip_name>".to_string()
    } else {
        sanitize_filename(&raw_name, "clip")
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
    let open_dd = app.download_ui.open_dropdown;

    let vault_trigger_label = selected_vault_obj
        .map(|v| format!("exports/{}/", v.name))
        .unwrap_or_else(|| tr(lang, "dl.select_folder").to_string());
    let category_trigger_label = selected_cat_obj
        .map(|c| c.name.clone())
        .unwrap_or_else(|| tr(lang, "dl.select_category").to_string());

    let view_for_folder = cx.entity();
    let view_for_cat = cx.entity();
    let active_row_bg = accent_fg(dark);
    let active_row_fg = if dark {
        gpui_kit::black()
    } else {
        gpui_kit::white()
    };
    let hover_row_bg = indigo_soft(dark);

    v_flex()
        .w_full()
        .gap_4()
        // Top Header Bar
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xl()
                                .font_bold()
                                .child(format!("{} Downloader", platform.display_name())),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Paste a URL, pick destination folder and format (.mp4 or .mp3), and save locally under 10 minutes."),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .when(platform == MediaPlatform::Reddit, |row| {
                            let has_cookies = app.tools.cookies_file.is_some()
                                || app.tools.cookies_browser.is_some();
                            row.child(
                                Button::new("dl-header-cookies")
                                    .outline()
                                    .icon(IconName::FolderOpen)
                                    .label(if has_cookies {
                                        "Cookies: Active"
                                    } else {
                                        "Cookies: Auto"
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_cookies_file(window, cx);
                                    })),
                            )
                        })
                        .child(
                            Button::new("btn-header-download")
                                .primary()
                                .disabled(busy)
                                .loading(busy)
                                .icon(IconName::ArrowDown)
                                .label(match &stage {
                                    DownloadStage::Idle => "Save to Vault".to_string(),
                                    DownloadStage::FetchingPreview => "Inspecting...".to_string(),
                                    DownloadStage::Downloading { percent } => {
                                        format!("Saving {percent:.0}%")
                                    }
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.start_platform_download(platform, window, cx);
                                })),
                        ),
                ),
        )
        // Full-Width URL Command Bar
        .child(
            h_flex()
                .w_full()
                .p_3()
                .gap_3()
                .items_center()
                .rounded_md()
                .border_1()
                .border_color(border)
                .bg(bg_secondary)
                .child(div().flex_1().min_w_0().child(Input::new(&app.download_ui.url_input)))
                .child(
                    Button::new("btn-start-download")
                        .primary()
                        .disabled(busy)
                        .loading(busy)
                        .icon(IconName::ArrowDown)
                        .label(match &stage {
                            DownloadStage::Idle => format!(
                                "Download (.{})",
                                app.download_ui.format.extension()
                            ),
                            DownloadStage::FetchingPreview => "Reading URL...".to_string(),
                            DownloadStage::Downloading { percent } => {
                                format!("{percent:.0}%")
                            }
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.start_platform_download(platform, window, cx);
                        })),
                ),
        )
        // Main 2-Column Split Workbench
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_5()
                // Left Column: Save Form (Name, Format, Vertical Dropdowns, Path) FIRST -> Video Preview LAST
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .p_5()
                        .gap_4()
                        .rounded_md()
                        .border_1()
                        .border_color(border)
                        .bg(bg_secondary)
                        // Row 1: File Name + Output Format
                        .child(
                            h_flex()
                                .w_full()
                                .gap_3()
                                .items_end()
                                .child({
                                    let name_tip = tr(lang, "dl.name_tooltip");
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_1()
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap_1p5()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(muted)
                                                        .child(tr(lang, "dl.name_label")),
                                                )
                                                .child(
                                                    div()
                                                        .id("dl-name-rules-tip")
                                                        .px_1p5()
                                                        .rounded_full()
                                                        .border_1()
                                                        .border_color(border)
                                                        .bg(bg_primary)
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(muted)
                                                        .cursor_pointer()
                                                        .child("?")
                                                        .tooltip(move |window, cx| {
                                                            Tooltip::new(name_tip)
                                                                .build(window, cx)
                                                        }),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id("dl-name-input-wrap")
                                                .w_full()
                                                .tooltip(move |window, cx| {
                                                    Tooltip::new(name_tip).build(window, cx)
                                                })
                                                .child(Input::new(&app.download_ui.name_input)),
                                        )
                                })
                                .child(labeled_field(
                                    tr(lang, "dl.format_label"),
                                    h_flex()
                                        .gap_1p5()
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
                                                .label("MP4 Video")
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
                                                .label("MP3 Audio")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.download_ui.format = DownloadFormat::Mp3;
                                                    cx.notify();
                                                })),
                                        ),
                                    muted,
                                )),
                        )
                        // Row 2: Clean Web-Style Vertical Dropdowns for Folder & Category
                        .child(
                            h_flex()
                                .w_full()
                                .gap_3()
                                .items_start()
                                .child(
                                    labeled_field(
                                        tr(lang, "dl.vault_label"),
                                        Popover::new("dl-vault-popover")
                                            .anchor(Anchor::TopLeft)
                                            .trigger_style(full_width_trigger_style())
                                            .open(open_dd == Some(DownloadDropdown::Folder))
                                            .on_open_change(move |open, _, cx| {
                                                let next = (*open)
                                                    .then_some(DownloadDropdown::Folder);
                                                view_for_folder.update(cx, |this, cx| {
                                                    this.download_ui.open_dropdown = next;
                                                    cx.notify();
                                                });
                                            })
                                            .trigger(
                                                Button::new("dl-vault-trigger")
                                                    .outline()
                                                    .w_full()
                                                    .dropdown_caret(true)
                                                    .icon(IconName::FolderOpen)
                                                    .label(vault_trigger_label),
                                            )
                                            .p_1p5()
                                            .w(px(300.))
                                            .child(
                                                v_flex()
                                                    .w_full()
                                                    .max_h(px(260.))
                                                    .overflow_y_scrollbar()
                                                    .gap_0p5()
                                                    .children(snap.vaults.iter().map(|v| {
                                                        let vid = v.id;
                                                        let active = selected_vault == Some(vid);
                                                        h_flex()
                                                            .id(format!("dl-vault-opt-{vid}"))
                                                            .w_full()
                                                            .justify_between()
                                                            .items_center()
                                                            .gap_2()
                                                            .px_2p5()
                                                            .py_1p5()
                                                            .rounded_md()
                                                            .cursor_pointer()
                                                            .bg(if active {
                                                                active_row_bg
                                                            } else {
                                                                gpui_kit::transparent_black()
                                                            })
                                                            .text_color(if active {
                                                                active_row_fg
                                                            } else {
                                                                fg
                                                            })
                                                            .hover(move |s| {
                                                                s.bg(if active {
                                                                    active_row_bg
                                                                } else {
                                                                    hover_row_bg
                                                                })
                                                            })
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    this.download_ui
                                                                        .target_vault_id =
                                                                        Some(vid);
                                                                    this.download_ui
                                                                        .open_dropdown = None;
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_medium()
                                                                    .truncate()
                                                                    .child(format!(
                                                                        "exports/{}/",
                                                                        v.name
                                                                    )),
                                                            )
                                                            .when(active, |row| {
                                                                row.child(
                                                                    Icon::new(IconName::Check)
                                                                        .xsmall(),
                                                                )
                                                            })
                                                    })),
                                            ),
                                        muted,
                                    )
                                    .flex_1(),
                                )
                                .child(
                                    labeled_field(
                                        tr(lang, "dl.category_label"),
                                        Popover::new("dl-category-popover")
                                            .anchor(Anchor::TopLeft)
                                            .trigger_style(full_width_trigger_style())
                                            .open(open_dd == Some(DownloadDropdown::Category))
                                            .on_open_change(move |open, _, cx| {
                                                let next = (*open)
                                                    .then_some(DownloadDropdown::Category);
                                                view_for_cat.update(cx, |this, cx| {
                                                    this.download_ui.open_dropdown = next;
                                                    cx.notify();
                                                });
                                            })
                                            .trigger(
                                                Button::new("dl-category-trigger")
                                                    .outline()
                                                    .w_full()
                                                    .dropdown_caret(true)
                                                    .label(category_trigger_label),
                                            )
                                            .p_1p5()
                                            .w(px(260.))
                                            .child(
                                                v_flex()
                                                    .w_full()
                                                    .max_h(px(260.))
                                                    .overflow_y_scrollbar()
                                                    .gap_0p5()
                                                    .children(snap.categories.iter().map(|c| {
                                                        let cid = c.id;
                                                        let active = selected_cat == Some(cid);
                                                        h_flex()
                                                            .id(format!("dl-cat-opt-{cid}"))
                                                            .w_full()
                                                            .justify_between()
                                                            .items_center()
                                                            .gap_2()
                                                            .px_2p5()
                                                            .py_1p5()
                                                            .rounded_md()
                                                            .cursor_pointer()
                                                            .bg(if active {
                                                                active_row_bg
                                                            } else {
                                                                gpui_kit::transparent_black()
                                                            })
                                                            .text_color(if active {
                                                                active_row_fg
                                                            } else {
                                                                fg
                                                            })
                                                            .hover(move |s| {
                                                                s.bg(if active {
                                                                    active_row_bg
                                                                } else {
                                                                    hover_row_bg
                                                                })
                                                            })
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    this.download_ui
                                                                        .target_category_id =
                                                                        Some(cid);
                                                                    this.download_ui
                                                                        .open_dropdown = None;
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_semibold()
                                                                    .truncate()
                                                                    .child(c.name.clone()),
                                                            )
                                                            .when(active, |row| {
                                                                row.child(
                                                                    Icon::new(IconName::Check)
                                                                        .xsmall(),
                                                                )
                                                            })
                                                    })),
                                            ),
                                        muted,
                                    )
                                    .flex_1(),
                                ),
                        )
                        // Row 3: Compact Resolved Destination Path Strip
                        .child(
                            h_flex()
                                .w_full()
                                .p_3()
                                .gap_3()
                                .justify_between()
                                .items_center()
                                .rounded_sm()
                                .border_1()
                                .border_color(border)
                                .bg(bg_primary)
                                .child(
                                    v_flex()
                                        .min_w_0()
                                        .flex_1()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(muted)
                                                .child(tr(lang, "dl.dest_label")),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(fg)
                                                .truncate()
                                                .child(full_dest_path),
                                        ),
                                )
                                .child(
                                    Button::new("dl-copy-dest")
                                        .outline()
                                        .small()
                                        .icon(IconName::Copy)
                                        .label(tr(lang, "btn.copy_path"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                copy_dest.clone(),
                                            ));
                                            this.toast_success(
                                                "Destination path copied.",
                                                window,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                        // Reddit Cookies Panel (monochrome clean)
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
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(border)
                                    .bg(bg_primary)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .child(tr(lang, "reddit.auth_title")),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Export reddit.com cookies via 'Get cookies.txt LOCALLY' or select a browser profile (only applied to Reddit URLs)."),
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
                                                .text_color(fg)
                                                .truncate()
                                                .child(format!("Active cookies.txt: {active_file}")),
                                        )
                                    }),
                            )
                        })
                        // Sleek Monochrome Live Progress Bar
                        .when(busy, |el| {
                            let (step1_done, pct, label_text) = match &stage {
                                DownloadStage::FetchingPreview => (
                                    false,
                                    20.0_f32,
                                    "Stage 1/2: Inspecting URL metadata & duration ceiling..."
                                        .to_string(),
                                ),
                                DownloadStage::Downloading { percent } => (
                                    true,
                                    *percent,
                                    format!(
                                        "Stage 2/2: Downloading via yt-dlp + FFmpeg mux ({percent:.0}%)"
                                    ),
                                ),
                                DownloadStage::Idle => (false, 0.0, String::new()),
                            };
                            el.child(
                                v_flex()
                                    .pt_3()
                                    .gap_2()
                                    .border_t_1()
                                    .border_color(border)
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .text_xs()
                                            .child(
                                                div().font_semibold().child(if step1_done {
                                                    "Downloading via yt-dlp + FFmpeg mux"
                                                } else {
                                                    "Inspecting source metadata..."
                                                }),
                                            )
                                            .child(
                                                div()
                                                    .font_bold()
                                                    .child(format!("{pct:.0}%")),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(7.))
                                            .rounded_full()
                                            .bg(bg_primary)
                                            .border_1()
                                            .border_color(border)
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(relative((pct / 100.0).clamp(0.05, 1.0)))
                                                    .bg(fg),
                                            ),
                                    )
                                    .child(div().text_xs().text_color(muted).child(label_text)),
                            )
                        })
                        // Video Preview LAST (below save settings and destination path)
                        .child(render_preview_panel(app, cx)),
                )
                // Right Column: Recent Multi-Platform Saves Feed
                .child(
                    v_flex()
                        .w(px(app.display_profile.side_panel_w))
                        .flex_shrink_0()
                        .p_5()
                        .gap_3()
                        .rounded_md()
                        .border_1()
                        .border_color(border)
                        .bg(bg_secondary)
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_bold()
                                        .child(format!(
                                            "{} · {}",
                                            tr(lang, "dl.recent"),
                                            platform.display_name()
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!("{} saved", recent.len())),
                                ),
                        )
                        .when(recent.is_empty(), |el| {
                            el.child(
                                div()
                                    .p_4()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(border)
                                    .bg(bg_primary)
                                    .text_xs()
                                    .text_color(muted)
                                    .child("No downloads from this platform yet. Paste a link above to save your first clip."),
                            )
                        })
                        .children(recent.into_iter().map(|item| {
                            let id = item.id;
                            let is_selected =
                                app.preview.asset.as_ref().map(|a| a.id) == Some(id);
                            let for_prev = item.clone();
                            h_flex()
                                .justify_between()
                                .items_center()
                                .gap_2()
                                .p_3()
                                .rounded_sm()
                                .border_1()
                                .border_color(if is_selected { fg } else { border })
                                .bg(bg_primary)
                                .child(
                                    v_flex()
                                        .min_w_0()
                                        .flex_1()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .truncate()
                                                .child(item.file_name.clone()),
                                        )
                                        .child(div().text_xs().text_color(muted).truncate().child(
                                            format!(
                                                "{} · {} · {}",
                                                item.vault_name,
                                                format_duration(item.duration_secs),
                                                format_bytes(item.size_bytes),
                                            ),
                                        )),
                                )
                                .child(
                                    Button::new(format!("dl-prev-{id}"))
                                        .when(is_selected, ButtonVariants::primary)
                                        .when(!is_selected, |b| b.outline())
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
}
