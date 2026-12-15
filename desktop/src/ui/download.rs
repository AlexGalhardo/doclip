use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{DownloadFormat, MediaPlatform, format_bytes, format_duration};
use crate::ui::MemeVaultApp;
use crate::ui::common::labeled_field;
use crate::ui::preview::render_preview_panel;

pub struct DownloadUiState {
    pub url_input: Entity<InputState>,
    pub name_input: Entity<InputState>,
    pub format: DownloadFormat,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    pub busy: bool,
}

impl DownloadUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let url_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Cole o link do vídeo..."));
        let name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Nome do arquivo (opcional)"));
        Self {
            url_input,
            name_input,
            format: DownloadFormat::Mp4,
            target_vault_id: None,
            target_category_id: None,
            busy: false,
        }
    }
}

pub fn render_download_page(
    app: &MemeVaultApp,
    platform: MediaPlatform,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let snap = &app.snapshot;
    let selected_vault = app
        .download_ui
        .target_vault_id
        .or_else(|| snap.vaults.first().map(|v| v.id));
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
                                .child(format!("Baixar vídeo do {}", platform.display_name())),
                        )
                        .child(labeled_field(
                            &format!("Link ({})", platform.url_placeholder()),
                            Input::new(&app.download_ui.url_input),
                            muted,
                        ))
                        .child(
                            h_flex()
                                .gap_3()
                                .child(
                                    labeled_field(
                                        "Nome do arquivo (sem extensão)",
                                        Input::new(&app.download_ui.name_input),
                                        muted,
                                    )
                                    .flex_1(),
                                )
                                .child(labeled_field(
                                    "Formato",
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
                                                .label(".mp4 (Vídeo)")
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
                                                .label(".mp3 (Áudio)")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.download_ui.format = DownloadFormat::Mp3;
                                                    cx.notify();
                                                })),
                                        ),
                                    muted,
                                )),
                        )
                        .child(labeled_field(
                            "Pasta de Destino (Vault)",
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
                                        .label(format!(
                                            "{} ({})",
                                            v.name,
                                            format_bytes(v.size_bytes)
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.download_ui.target_vault_id = Some(vid);
                                            cx.notify();
                                        }))
                                })),
                            muted,
                        ))
                        .child(labeled_field(
                            "Categoria",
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
                        .child(
                            Button::new("btn-start-download")
                                .primary()
                                .w_full()
                                .icon(IconName::ArrowDown)
                                .label(if app.download_ui.busy {
                                    "Baixando via yt-dlp / youtube-dl...".to_string()
                                } else {
                                    format!(
                                        "Baixar de {} (.{}) — máx. 10 min",
                                        platform.display_name(),
                                        app.download_ui.format.extension()
                                    )
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.start_platform_download(platform, window, cx);
                                })),
                        ),
                )
                // Recent downloads for this platform
                .child(
                    v_flex()
                        .p_4()
                        .gap_2()
                        .rounded_xl()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .child(div().text_sm().font_bold().child(format!(
                            "Últimos downloads · {} ({})",
                            platform.display_name(),
                            recent.len()
                        )))
                        .when(recent.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("Nenhum download realizado nesta plataforma ainda."),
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
                                            "{} · {} · {}",
                                            item.vault_name,
                                            format_duration(item.duration_secs),
                                            format_bytes(item.size_bytes)
                                        ))),
                                )
                                .child(
                                    Button::new(format!("dl-prev-{id}"))
                                        .outline()
                                        .small()
                                        .icon(IconName::Play)
                                        .label("Assistir")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.select_preview_asset(for_prev.clone(), cx);
                                        })),
                                )
                        })),
                ),
        )
        .child(
            v_flex()
                .w(px(420.))
                .flex_shrink_0()
                .child(render_preview_panel(app, cx)),
        )
}
