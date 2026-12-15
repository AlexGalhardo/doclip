use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{format_bytes, format_duration};
use crate::store::VaultDeleteMode;
use crate::ui::MemeVaultApp;
use crate::ui::common::{indigo, indigo_soft, labeled_field, parse_hex_color};
use crate::ui::preview::render_preview_panel;

pub struct VaultUiState {
    pub selected_vault_id: Option<i64>,
    pub selected_category_id: Option<i64>,
    pub format_filter: String,
    pub search_input: Entity<InputState>,
    pub vault_form_open: bool,
    pub editing_vault_id: Option<i64>,
    pub vault_name_input: Entity<InputState>,
    pub vault_path_input: Entity<InputState>,
    pub vault_desc_input: Entity<InputState>,
}

impl VaultUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Buscar vídeo, arquivo ou plataforma...")
        });
        let vault_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ex.: Memes WhatsApp"));
        let vault_path_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("Opcional: caminho da pasta no PC"));
        let vault_desc_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Descrição curta da pasta"));

        Self {
            selected_vault_id: None,
            selected_category_id: None,
            format_filter: "all".into(),
            search_input,
            vault_form_open: false,
            editing_vault_id: None,
            vault_name_input,
            vault_path_input,
            vault_desc_input,
        }
    }
}

pub fn render_vault_page(app: &MemeVaultApp, cx: &mut Context<MemeVaultApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let dark = app.dark;
    let snap = &app.snapshot;
    let query = app.vault_ui.search_input.read(cx).value().to_lowercase();

    let filtered_assets: Vec<_> = snap
        .assets
        .iter()
        .filter(|a| {
            if let Some(vid) = app.vault_ui.selected_vault_id
                && a.vault_id != vid
            {
                return false;
            }
            if let Some(cid) = app.vault_ui.selected_category_id
                && a.category_id != Some(cid)
            {
                return false;
            }
            if app.vault_ui.format_filter != "all"
                && !a.format.eq_ignore_ascii_case(&app.vault_ui.format_filter)
            {
                return false;
            }
            if !query.is_empty() {
                let hay = format!(
                    "{} {} {} {} {}",
                    a.title, a.file_name, a.vault_name, a.category_name, a.platform
                )
                .to_lowercase();
                if !hay.contains(&query) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    v_flex()
        .w_full()
        .gap_5()
        // Vault folders header + create button
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    v_flex()
                        .child(
                            div()
                                .text_base()
                                .font_bold()
                                .child(format!(
                                    "Pastas do PC ({}) · Total: {}",
                                    snap.vaults.len(),
                                    format_bytes(snap.total_size_bytes)
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Crie, edite, exclua ou escaneie pastas locais e veja o espaço ocupado por cada vault."),
                        ),
                )
                .child(
                    Button::new("btn-new-vault")
                        .primary()
                        .icon(IconName::Plus)
                        .label("Nova Pasta (Vault)")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.vault_ui.editing_vault_id = None;
                            this.vault_ui.vault_form_open = true;
                            this.vault_ui.vault_name_input.update(cx, |s, cx| s.set_value("", window, cx));
                            this.vault_ui.vault_path_input.update(cx, |s, cx| s.set_value("", window, cx));
                            this.vault_ui.vault_desc_input.update(cx, |s, cx| s.set_value("", window, cx));
                            cx.notify();
                        })),
                ),
        )
        // Inline create/edit vault form
        .when(app.vault_ui.vault_form_open, |el| {
            let is_edit = app.vault_ui.editing_vault_id.is_some();
            el.child(
                v_flex()
                    .p_4()
                    .gap_3()
                    .rounded_xl()
                    .border_1()
                    .border_color(indigo())
                    .bg(theme.secondary)
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .child(if is_edit { "Editar Pasta (Vault)" } else { "Criar Nova Pasta (Vault)" }),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .child(labeled_field("Nome da Pasta *", Input::new(&app.vault_ui.vault_name_input), muted).flex_1())
                            .child(
                                labeled_field(
                                    "Caminho no PC (vazio cria automaticamente)",
                                    h_flex()
                                        .gap_1()
                                        .child(Input::new(&app.vault_ui.vault_path_input).flex_1())
                                        .child(
                                            Button::new("pick-vault-folder")
                                                .outline()
                                                .icon(IconName::FolderOpen)
                                                .label("Escolher")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                                        let path_str = dir.to_string_lossy().to_string();
                                                        this.vault_ui.vault_path_input.update(cx, |s, cx| {
                                                            s.set_value(path_str, window, cx);
                                                        });
                                                    }
                                                })),
                                        ),
                                    muted,
                                )
                                .flex_1(),
                            ),
                    )
                    .child(labeled_field("Descrição", Input::new(&app.vault_ui.vault_desc_input), muted))
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                Button::new("cancel-vault-form")
                                    .outline()
                                    .label("Cancelar")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.vault_ui.vault_form_open = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("save-vault-form")
                                    .primary()
                                    .label("Salvar Pasta")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let name = this.vault_ui.vault_name_input.read(cx).value().to_string();
                                        let path = this.vault_ui.vault_path_input.read(cx).value().to_string();
                                        let desc = this.vault_ui.vault_desc_input.read(cx).value().to_string();
                                        let res = if let Some(vid) = this.vault_ui.editing_vault_id {
                                            this.backend.update_vault(vid, &name, Some(&path), &desc)
                                        } else {
                                            this.backend.create_vault(&name, Some(&path), &desc).map(|_| ())
                                        };
                                        match res {
                                            Ok(()) => {
                                                this.vault_ui.vault_form_open = false;
                                                this.reload_snapshot();
                                                this.set_status("Pasta salva com sucesso!", cx);
                                            }
                                            Err(err) => this.set_error(err, cx),
                                        }
                                    })),
                            ),
                    ),
            )
        })
        // Vault folder cards
        .child(
            h_flex()
                .flex_wrap()
                .gap_3()
                .child(
                    v_flex()
                        .id("vault-card-all")
                        .w(px(210.))
                        .p_3()
                        .gap_1()
                        .rounded_xl()
                        .border_1()
                        .border_color(if app.vault_ui.selected_vault_id.is_none() {
                            indigo()
                        } else {
                            theme.border
                        })
                        .bg(if app.vault_ui.selected_vault_id.is_none() {
                            indigo_soft(dark)
                        } else {
                            theme.secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.vault_ui.selected_vault_id = None;
                            cx.notify();
                        }))
                        .child(div().text_sm().font_bold().child("Todas as Pastas"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!(
                                    "{} vídeos · {}",
                                    snap.assets.len(),
                                    format_bytes(snap.total_size_bytes)
                                )),
                        ),
                )
                .children(snap.vaults.iter().map(|vault| {
                    let vid = vault.id;
                    let is_selected = app.vault_ui.selected_vault_id == Some(vid);
                    let v_clone = vault.clone();
                    v_flex()
                        .id(format!("vault-card-{vid}"))
                        .w(px(250.))
                        .p_3()
                        .gap_1p5()
                        .rounded_xl()
                        .border_1()
                        .border_color(if is_selected { indigo() } else { theme.border })
                        .bg(if is_selected {
                            indigo_soft(dark)
                        } else {
                            theme.secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.vault_ui.selected_vault_id = Some(vid);
                            cx.notify();
                        }))
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .gap_1()
                                .child(div().text_sm().font_bold().truncate().child(vault.name.clone()))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_semibold()
                                        .text_color(indigo())
                                        .child(format_bytes(vault.size_bytes)),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .truncate()
                                .child(vault.folder_path.clone()),
                        )
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .pt_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!("{} itens", vault.asset_count)),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(
                                            Button::new(format!("scan-vault-{vid}"))
                                                .ghost()
                                                .small()
                                                .icon(IconName::RefreshCw)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let cat = this.snapshot.categories.first().map(|c| c.id);
                                                    match this.backend.scan_vault_folder(vid, cat) {
                                                        Ok(count) => {
                                                            this.reload_snapshot();
                                                            this.set_status(
                                                                format!("Pasta escaneada: {count} novo(s) arquivo(s) importado(s)."),
                                                                cx,
                                                            );
                                                        }
                                                        Err(err) => this.set_error(err, cx),
                                                    }
                                                })),
                                        )
                                        .child(
                                            Button::new(format!("edit-vault-{vid}"))
                                                .ghost()
                                                .small()
                                                .icon(IconName::Settings2)
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.vault_ui.editing_vault_id = Some(vid);
                                                    this.vault_ui.vault_form_open = true;
                                                    this.vault_ui.vault_name_input.update(cx, |s, cx| {
                                                        s.set_value(v_clone.name.clone(), window, cx);
                                                    });
                                                    this.vault_ui.vault_path_input.update(cx, |s, cx| {
                                                        s.set_value(v_clone.folder_path.clone(), window, cx);
                                                    });
                                                    this.vault_ui.vault_desc_input.update(cx, |s, cx| {
                                                        s.set_value(v_clone.description.clone(), window, cx);
                                                    });
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new(format!("del-vault-{vid}"))
                                                .ghost()
                                                .small()
                                                .icon(IconName::Delete)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    match this.backend.delete_vault(vid, VaultDeleteMode::DatabaseOnly) {
                                                        Ok(()) => {
                                                            if this.vault_ui.selected_vault_id == Some(vid) {
                                                                this.vault_ui.selected_vault_id = None;
                                                            }
                                                            this.reload_snapshot();
                                                            this.set_status("Pasta removida do MemeVault (arquivos no disco preservados).", cx);
                                                        }
                                                        Err(err) => this.set_error(err, cx),
                                                    }
                                                })),
                                        ),
                                ),
                        )
                })),
        )
        // Filters bar: Search + Categories + Format
        .child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded_xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.secondary)
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(Input::new(&app.vault_ui.search_input).flex_1())
                        .child(
                            Button::new("fmt-all")
                                .small()
                                .when(app.vault_ui.format_filter == "all", ButtonVariants::primary)
                                .when(app.vault_ui.format_filter != "all", |b| b.outline())
                                .label("Todos")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.format_filter = "all".into();
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("fmt-mp4")
                                .small()
                                .when(app.vault_ui.format_filter == "mp4", ButtonVariants::primary)
                                .when(app.vault_ui.format_filter != "mp4", |b| b.outline())
                                .label(".mp4")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.format_filter = "mp4".into();
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("fmt-mp3")
                                .small()
                                .when(app.vault_ui.format_filter == "mp3", ButtonVariants::primary)
                                .when(app.vault_ui.format_filter != "mp3", |b| b.outline())
                                .label(".mp3")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.format_filter = "mp3".into();
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap_1p5()
                        .child(
                            Button::new("cat-filter-all")
                                .small()
                                .when(app.vault_ui.selected_category_id.is_none(), ButtonVariants::primary)
                                .when(app.vault_ui.selected_category_id.is_some(), ButtonVariants::ghost)
                                .label("Todas Categorias")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.selected_category_id = None;
                                    cx.notify();
                                })),
                        )
                        .children(snap.categories.iter().map(|cat| {
                            let cid = cat.id;
                            let active = app.vault_ui.selected_category_id == Some(cid);
                            Button::new(format!("cat-filter-{cid}"))
                                .small()
                                .when(active, ButtonVariants::primary)
                                .when(!active, |b| b.outline())
                                .label(cat.name.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.vault_ui.selected_category_id = Some(cid);
                                    cx.notify();
                                }))
                        })),
                ),
        )
        // Main split: Assets list + Full Video Preview
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_5()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        .when(filtered_assets.is_empty(), |el| {
                            el.child(
                                div()
                                    .p_6()
                                    .rounded_xl()
                                    .border_1()
                                    .border_color(theme.border)
                                    .text_sm()
                                    .text_color(muted)
                                    .child("Nenhum asset nesta visualização. Baixe vídeos pelas abas YouTube, X.com, Reddit, Instagram, TikTok ou escaneie uma pasta local."),
                            )
                        })
                        .children(filtered_assets.into_iter().map(|asset| {
                            let aid = asset.id;
                            let asset_for_preview = asset.clone();
                            let vaults_list = snap.vaults.clone();
                            let cats_list = snap.categories.clone();
                            let current_vid = asset.vault_id;
                            let current_cid = asset.category_id;
                            let title_clone = asset.title.clone();

                            // Next vault cycle button & next category cycle button for instant 1-click move/classify
                            let next_vault = vaults_list
                                .iter()
                                .position(|v| v.id == current_vid)
                                .and_then(|pos| vaults_list.get((pos + 1) % vaults_list.len().max(1)))
                                .cloned();
                            let next_cat = if cats_list.is_empty() {
                                None
                            } else {
                                let idx = current_cid
                                    .and_then(|cid| cats_list.iter().position(|c| c.id == cid))
                                    .map_or(0, |p| (p + 1) % cats_list.len());
                                cats_list.get(idx).cloned()
                            };

                            v_flex()
                                .p_3()
                                .gap_2()
                                .rounded_xl()
                                .border_1()
                                .border_color(
                                    if app.preview.asset.as_ref().is_some_and(|p| p.id == aid) {
                                        indigo()
                                    } else {
                                        theme.border
                                    },
                                )
                                .bg(theme.secondary)
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_start()
                                        .gap_2()
                                        .child(
                                            v_flex()
                                                .min_w_0()
                                                .flex_1()
                                                .gap_0p5()
                                                .child(div().text_sm().font_bold().truncate().child(asset.title.clone()))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(muted)
                                                        .truncate()
                                                        .child(format!(
                                                            "{} · {} · {} · {}",
                                                            asset.vault_name,
                                                            asset.file_name,
                                                            format_duration(asset.duration_secs),
                                                            format_bytes(asset.size_bytes)
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(parse_hex_color(&asset.category_color))
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(gpui_kit::white())
                                                .child(asset.category_name.clone()),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .gap_1p5()
                                        .child(
                                            Button::new(format!("play-asset-{aid}"))
                                                .primary()
                                                .small()
                                                .icon(IconName::Play)
                                                .label("Preview")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.select_preview_asset(asset_for_preview.clone(), cx);
                                                })),
                                        )
                                        .when_some(next_vault.filter(|nv| nv.id != current_vid), |el, nv| {
                                            let nv_id = nv.id;
                                            let nv_name = nv.name.clone();
                                            el.child(
                                                Button::new(format!("move-asset-{aid}"))
                                                    .outline()
                                                    .small()
                                                    .icon(IconName::Replace)
                                                    .label(format!("Mover → {nv_name}"))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        match this.backend.move_asset(aid, nv_id) {
                                                            Ok(()) => {
                                                                this.reload_snapshot();
                                                                this.set_status(
                                                                    format!("Asset movido para '{nv_name}'."),
                                                                    cx,
                                                                );
                                                            }
                                                            Err(err) => this.set_error(err, cx),
                                                        }
                                                    })),
                                            )
                                        })
                                        .when_some(next_cat, |el, nc| {
                                            let nc_id = nc.id;
                                            let nc_name = nc.name.clone();
                                            let t = title_clone.clone();
                                            el.child(
                                                Button::new(format!("cat-asset-{aid}"))
                                                    .outline()
                                                    .small()
                                                    .label(format!("Categoria → {nc_name}"))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        match this.backend.update_asset(aid, &t, Some(nc_id)) {
                                                            Ok(()) => {
                                                                this.reload_snapshot();
                                                                this.set_status(
                                                                    format!("Categoria atualizada para '{nc_name}'."),
                                                                    cx,
                                                                );
                                                            }
                                                            Err(err) => this.set_error(err, cx),
                                                        }
                                                    })),
                                            )
                                        })
                                        .child(
                                            Button::new(format!("del-asset-{aid}"))
                                                .ghost()
                                                .small()
                                                .icon(IconName::Delete)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    match this.backend.delete_asset(aid) {
                                                        Ok(()) => {
                                                            if this.preview.asset.as_ref().is_some_and(|p| p.id == aid) {
                                                                this.preview.asset = None;
                                                                this.preview.frame_image = None;
                                                            }
                                                            this.reload_snapshot();
                                                            this.set_status("Asset excluído.", cx);
                                                        }
                                                        Err(err) => this.set_error(err, cx),
                                                    }
                                                })),
                                        ),
                                )
                        })),
                )
                .child(v_flex().w(px(420.)).flex_shrink_0().child(render_preview_panel(app, cx))),
        )
}
