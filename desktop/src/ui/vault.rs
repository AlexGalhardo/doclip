use std::path::Path;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{format_bytes, format_duration};
use crate::i18n::tr;
use crate::ui::MemeVaultApp;
use crate::ui::common::{indigo, indigo_soft, parse_hex_color, red_danger, red_danger_hover};
use crate::ui::modals::ActiveModal;
use crate::ui::preview::render_preview_panel;

pub struct VaultUiState {
    pub selected_vault_id: Option<i64>,
    pub selected_category_id: Option<i64>,
    pub format_filter: String,
    pub search_input: Entity<InputState>,
    pub vault_name_input: Entity<InputState>,
    pub vault_desc_input: Entity<InputState>,
}

impl VaultUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search videos, files, vaults..."));
        let vault_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. memes_whatsapp"));
        let vault_desc_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Short description"));

        Self {
            selected_vault_id: None,
            selected_category_id: None,
            format_filter: "all".into(),
            search_input,
            vault_name_input,
            vault_desc_input,
        }
    }
}

pub fn render_vault_page(app: &MemeVaultApp, cx: &mut Context<MemeVaultApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let dark = app.dark;
    let lang = app.lang;
    let snap = &app.snapshot;
    let can_delete = app.session_delete_enabled;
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
                    "{} {} {} {} {} {}",
                    a.title, a.file_name, a.vault_name, a.category_name, a.platform, a.created_at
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
        // Vault folders header + Create Folder
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    v_flex()
                        .child(div().text_base().font_bold().child(format!(
                            "{} ({}) · {}",
                            tr(lang, "vault.folders_title"),
                            snap.vaults.len(),
                            format_bytes(snap.total_size_bytes)
                        )))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("exports/<snake_case>/{video, audio}"),
                        ),
                )
                .child(
                    Button::new("btn-new-vault")
                        .primary()
                        .icon(IconName::Plus)
                        .label(tr(lang, "btn.create_folder"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_create_vault_modal(window, cx);
                        })),
                ),
        )
        // Vault folder cards (with Copy Path, Scan, Edit, and Red Round Delete!)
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
                        .child(div().text_sm().font_bold().child(tr(lang, "vault.all_folders")))
                        .child(div().text_xs().text_color(muted).child(format!(
                            "{} items · {}",
                            snap.assets.len(),
                            format_bytes(snap.total_size_bytes)
                        ))),
                )
                .children(snap.vaults.iter().map(|vault| {
                    let vid = vault.id;
                    let is_selected = app.vault_ui.selected_vault_id == Some(vid);
                    let v_edit = vault.clone();
                    let v_del = vault.clone();
                    let full_win_path = std::path::absolute(Path::new(&vault.folder_path))
                        .unwrap_or_else(|_| Path::new(&vault.folder_path).to_path_buf())
                        .display()
                        .to_string();
                    let copy_path = full_win_path.clone();

                    v_flex()
                        .id(format!("vault-card-{vid}"))
                        .w(px(330.))
                        .p_3()
                        .gap_2()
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
                                .child(
                                    div()
                                        .text_sm()
                                        .font_bold()
                                        .truncate()
                                        .child(vault.name.clone()),
                                )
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
                                .child(full_win_path),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!("{} items", vault.asset_count)),
                                )
                                .child(
                                    Button::new(format!("copy-vault-{vid}"))
                                        .outline()
                                        .small()
                                        .icon(IconName::Copy)
                                        .label(tr(lang, "btn.copy_path"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                copy_path.clone(),
                                            ));
                                            this.toast_success(
                                                format!("Path copied: {copy_path}"),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    Button::new(format!("scan-vault-{vid}"))
                                        .outline()
                                        .small()
                                        .icon(IconName::RefreshCw)
                                        .label(tr(lang, "btn.scan"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            let cat =
                                                this.snapshot.categories.first().map(|c| c.id);
                                            match this.backend.scan_vault_folder(vid, cat) {
                                                Ok(count) => {
                                                    this.reload_snapshot();
                                                    this.toast_success(
                                                        format!(
                                                            "Scanned folder: {count} new file(s) imported."
                                                        ),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                                Err(err) => this.toast_error(err, window, cx),
                                            }
                                        })),
                                )
                                .child(
                                    Button::new(format!("edit-vault-{vid}"))
                                        .outline()
                                        .small()
                                        .icon(IconName::Settings2)
                                        .label(tr(lang, "btn.edit"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_edit_vault_modal(
                                                v_edit.clone(),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    h_flex()
                                        .id(format!("del-vault-{vid}"))
                                        .items_center()
                                        .gap_1()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_full()
                                        .bg(if can_delete {
                                            red_danger()
                                        } else {
                                            red_danger().opacity(0.35)
                                        })
                                        .hover(|s| {
                                            s.bg(if can_delete {
                                                red_danger_hover()
                                            } else {
                                                red_danger().opacity(0.45)
                                            })
                                        })
                                        .text_xs()
                                        .font_semibold()
                                        .text_color(gpui_kit::white())
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if !this.session_delete_enabled {
                                                this.toast_warning(
                                                    "Deletion is disabled in this session. Enable it in Settings.",
                                                    window,
                                                    cx,
                                                );
                                                return;
                                            }
                                            this.active_modal =
                                                Some(ActiveModal::ConfirmDeleteVault {
                                                    vault_id: v_del.id,
                                                    name: v_del.name.clone(),
                                                    folder_path: v_del.folder_path.clone(),
                                                    also_delete_disk: false,
                                                });
                                            cx.notify();
                                        }))
                                        .child(
                                            Icon::new(IconName::Delete)
                                                .small()
                                                .text_color(gpui_kit::white()),
                                        )
                                        .child(tr(lang, "btn.delete")),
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
                                .label(tr(lang, "vault.all_formats"))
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
                                .when(
                                    app.vault_ui.selected_category_id.is_none(),
                                    ButtonVariants::primary,
                                )
                                .when(
                                    app.vault_ui.selected_category_id.is_some(),
                                    ButtonVariants::ghost,
                                )
                                .label(tr(lang, "vault.all_categories"))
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
        // Main split: Assets list (with creation date!) + Full Live Video Player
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
                                    .child(tr(lang, "vault.empty")),
                            )
                        })
                        .children(filtered_assets.into_iter().map(|asset| {
                            let aid = asset.id;
                            let asset_for_preview = asset.clone();
                            let asset_for_edit = asset.clone();
                            let asset_title = asset.title.clone();
                            let asset_file = asset.file_name.clone();
                            let copy_asset_path = asset.file_path.clone();

                            v_flex()
                                .p_3()
                                .gap_2p5()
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
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_bold()
                                                        .truncate()
                                                        .child(asset.title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(muted)
                                                        .truncate()
                                                        .child(format!(
                                                            "{} · {} · {} · {} · {}: {}",
                                                            asset.vault_name,
                                                            asset.file_name,
                                                            format_duration(asset.duration_secs),
                                                            format_bytes(asset.size_bytes),
                                                            tr(lang, "vault.created_at"),
                                                            asset.created_at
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
                                // Explicit labeled buttons + Copy Path + Red Round Delete
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Button::new(format!("play-asset-{aid}"))
                                                .primary()
                                                .small()
                                                .icon(IconName::Play)
                                                .label(tr(lang, "btn.watch"))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.select_and_play_asset(
                                                        asset_for_preview.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                })),
                                        )
                                        .child(
                                            Button::new(format!("edit-asset-{aid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::Settings2)
                                                .label(tr(lang, "btn.rename_edit"))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.open_edit_asset_modal(
                                                        asset_for_edit.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                })),
                                        )
                                        .child(
                                            Button::new(format!("copy-asset-path-{aid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::Copy)
                                                .label(tr(lang, "btn.copy_path"))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                                        copy_asset_path.clone(),
                                                    ));
                                                    this.toast_success(
                                                        "File path copied to clipboard.",
                                                        window,
                                                        cx,
                                                    );
                                                })),
                                        )
                                        .child(
                                            h_flex()
                                                .id(format!("del-asset-{aid}"))
                                                .items_center()
                                                .gap_1()
                                                .px_3()
                                                .py_1()
                                                .rounded_full()
                                                .bg(if can_delete {
                                                    red_danger()
                                                } else {
                                                    red_danger().opacity(0.35)
                                                })
                                                .hover(|s| {
                                                    s.bg(if can_delete {
                                                        red_danger_hover()
                                                    } else {
                                                        red_danger().opacity(0.45)
                                                    })
                                                })
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(gpui_kit::white())
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    if !this.session_delete_enabled {
                                                        this.toast_warning(
                                                            "Deletion is disabled in this session. Enable it in Settings.",
                                                            window,
                                                            cx,
                                                        );
                                                        return;
                                                    }
                                                    this.active_modal =
                                                        Some(ActiveModal::ConfirmDeleteAsset {
                                                            asset_id: aid,
                                                            title: asset_title.clone(),
                                                            file_name: asset_file.clone(),
                                                        });
                                                    cx.notify();
                                                }))
                                                .child(
                                                    Icon::new(IconName::Delete)
                                                        .small()
                                                        .text_color(gpui_kit::white()),
                                                )
                                                .child(tr(lang, "btn.delete")),
                                        ),
                                )
                        })),
                )
                .child(
                    v_flex()
                        .w(px(450.))
                        .flex_shrink_0()
                        .child(render_preview_panel(app, cx)),
                ),
        )
}
