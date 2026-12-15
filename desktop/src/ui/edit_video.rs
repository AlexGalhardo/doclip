use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{format_bytes, format_duration};
use crate::ui::MemeVaultApp;
use crate::ui::common::labeled_field;
use crate::ui::preview::render_preview_panel;

pub struct EditVideoUiState {
    pub selected_asset_id: Option<i64>,
    pub local_file: Option<PathBuf>,
    pub local_duration: f64,
    pub local_width: u32,
    pub local_height: u32,
    pub start_input: Entity<InputState>,
    pub end_input: Entity<InputState>,
    pub enable_crop: bool,
    pub crop_x_input: Entity<InputState>,
    pub crop_y_input: Entity<InputState>,
    pub crop_w_input: Entity<InputState>,
    pub crop_h_input: Entity<InputState>,
    pub output_name_input: Entity<InputState>,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    pub busy: bool,
}

impl EditVideoUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let start_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("00:00");
            s.set_value("00:00", window, cx);
            s
        });
        let end_input = cx.new(|cx| InputState::new(window, cx).placeholder("Ex.: 00:30"));
        let crop_x_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("0");
            s.set_value("0", window, cx);
            s
        });
        let crop_y_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("0");
            s.set_value("0", window, cx);
            s
        });
        let crop_w_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("720");
            s.set_value("720", window, cx);
            s
        });
        let crop_h_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("1280");
            s.set_value("1280", window, cx);
            s
        });
        let output_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Nome do vídeo editado"));

        Self {
            selected_asset_id: None,
            local_file: None,
            local_duration: 0.0,
            local_width: 0,
            local_height: 0,
            start_input,
            end_input,
            enable_crop: false,
            crop_x_input,
            crop_y_input,
            crop_w_input,
            crop_h_input,
            output_name_input,
            target_vault_id: None,
            target_category_id: None,
            busy: false,
        }
    }
}

pub fn render_edit_video_page(
    app: &MemeVaultApp,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let snap = &app.snapshot;
    let mp4_assets: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| a.format.eq_ignore_ascii_case("mp4"))
        .cloned()
        .collect();
    let selected_vault = app
        .edit_ui
        .target_vault_id
        .or_else(|| snap.vaults.first().map(|v| v.id));
    let selected_cat = app
        .edit_ui
        .target_category_id
        .or_else(|| snap.categories.first().map(|c| c.id));

    let source_label = if let Some(local) = &app.edit_ui.local_file {
        format!(
            "Arquivo local: {} ({}, {}×{})",
            local
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("video.mp4"),
            format_duration(app.edit_ui.local_duration),
            app.edit_ui.local_width,
            app.edit_ui.local_height
        )
    } else if let Some(aid) = app.edit_ui.selected_asset_id
        && let Some(a) = mp4_assets.iter().find(|x| x.id == aid)
    {
        format!(
            "Do Vault: {} ({}, {}×{}, {})",
            a.title,
            format_duration(a.duration_secs),
            a.width,
            a.height,
            format_bytes(a.size_bytes)
        )
    } else {
        "Nenhum vídeo selecionado ainda (escolha do Vault ou faça upload abaixo).".into()
    };

    h_flex()
        .w_full()
        .items_start()
        .gap_5()
        .child(
            v_flex().flex_1().min_w_0().gap_4().child(
                v_flex()
                    .p_5()
                    .gap_4()
                    .rounded_xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.secondary)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_base()
                                    .font_bold()
                                    .child("Origem do Vídeo (máx. 10 min)"),
                            )
                            .child(
                                Button::new("edit-pick-file")
                                    .outline()
                                    .icon(IconName::FolderOpen)
                                    .label("Upload / Escolher Arquivo")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_edit_local_video(window, cx);
                                    })),
                            ),
                    )
                    .child(div().text_xs().text_color(muted).child(source_label))
                    .when(!mp4_assets.is_empty(), |el| {
                        el.child(h_flex().flex_wrap().gap_1p5().children(
                            mp4_assets.iter().take(10).map(|asset| {
                                let aid = asset.id;
                                let active = app.edit_ui.local_file.is_none()
                                    && app.edit_ui.selected_asset_id == Some(aid);
                                let asset_clone = asset.clone();
                                Button::new(format!("edit-src-{aid}"))
                                    .small()
                                    .when(active, ButtonVariants::primary)
                                    .when(!active, |b| b.outline())
                                    .label(format!(
                                        "{} ({})",
                                        asset.title,
                                        format_duration(asset.duration_secs)
                                    ))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_edit_vault_asset(
                                            asset_clone.clone(),
                                            window,
                                            cx,
                                        );
                                    }))
                            }),
                        ))
                    })
                    // Trim inputs
                    .child(
                        h_flex()
                            .gap_3()
                            .child(
                                labeled_field(
                                    "Início do Corte (X — MM:SS ou seg)",
                                    Input::new(&app.edit_ui.start_input),
                                    muted,
                                )
                                .flex_1(),
                            )
                            .child(
                                labeled_field(
                                    "Fim do Corte (Y — MM:SS ou seg)",
                                    Input::new(&app.edit_ui.end_input),
                                    muted,
                                )
                                .flex_1(),
                            ),
                    )
                    // Crop toggle + presets + inputs
                    .child(
                        v_flex()
                            .gap_2()
                            .p_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        Button::new("edit-toggle-crop")
                                            .small()
                                            .when(app.edit_ui.enable_crop, ButtonVariants::primary)
                                            .when(!app.edit_ui.enable_crop, |b| b.outline())
                                            .label(if app.edit_ui.enable_crop {
                                                "Crop Ativado (X, Y, L, A)"
                                            } else {
                                                "Ativar Crop de Dimensões"
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.edit_ui.enable_crop =
                                                    !this.edit_ui.enable_crop;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(
                                                Button::new("crop-9-16")
                                                    .ghost()
                                                    .small()
                                                    .label("9:16 Reels")
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.apply_edit_crop_preset(
                                                                9, 16, window, cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new("crop-1-1")
                                                    .ghost()
                                                    .small()
                                                    .label("1:1")
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.apply_edit_crop_preset(
                                                                1, 1, window, cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new("crop-16-9")
                                                    .ghost()
                                                    .small()
                                                    .label("16:9")
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.apply_edit_crop_preset(
                                                                16, 9, window, cx,
                                                            );
                                                        },
                                                    )),
                                            ),
                                    ),
                            )
                            .when(app.edit_ui.enable_crop, |el| {
                                el.child(
                                    h_flex()
                                        .gap_2()
                                        .child(
                                            labeled_field(
                                                "X (px)",
                                                Input::new(&app.edit_ui.crop_x_input),
                                                muted,
                                            )
                                            .flex_1(),
                                        )
                                        .child(
                                            labeled_field(
                                                "Y (px)",
                                                Input::new(&app.edit_ui.crop_y_input),
                                                muted,
                                            )
                                            .flex_1(),
                                        )
                                        .child(
                                            labeled_field(
                                                "Largura",
                                                Input::new(&app.edit_ui.crop_w_input),
                                                muted,
                                            )
                                            .flex_1(),
                                        )
                                        .child(
                                            labeled_field(
                                                "Altura",
                                                Input::new(&app.edit_ui.crop_h_input),
                                                muted,
                                            )
                                            .flex_1(),
                                        ),
                                )
                            }),
                    )
                    // Destination
                    .child(labeled_field(
                        "Nome do vídeo editado",
                        Input::new(&app.edit_ui.output_name_input),
                        muted,
                    ))
                    .child(labeled_field(
                        "Salvar na Pasta (Vault)",
                        h_flex()
                            .flex_wrap()
                            .gap_1p5()
                            .children(snap.vaults.iter().map(|v| {
                                let vid = v.id;
                                let active = selected_vault == Some(vid);
                                Button::new(format!("edit-vault-{vid}"))
                                    .small()
                                    .when(active, ButtonVariants::primary)
                                    .when(!active, |b| b.outline())
                                    .label(v.name.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.edit_ui.target_vault_id = Some(vid);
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
                                Button::new(format!("edit-cat-{cid}"))
                                    .small()
                                    .when(active, ButtonVariants::primary)
                                    .when(!active, |b| b.outline())
                                    .label(c.name.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.edit_ui.target_category_id = Some(cid);
                                        cx.notify();
                                    }))
                            })),
                        muted,
                    ))
                    .child(
                        Button::new("btn-apply-edit")
                            .primary()
                            .w_full()
                            .icon(IconName::Settings2)
                            .label(if app.edit_ui.busy {
                                "Processando corte/crop com FFmpeg..."
                            } else {
                                "Aplicar Corte & Crop e Salvar no Vault"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.start_edit_video(cx);
                            })),
                    ),
            ),
        )
        .child(
            v_flex()
                .w(px(420.))
                .flex_shrink_0()
                .child(render_preview_panel(app, cx)),
        )
}
