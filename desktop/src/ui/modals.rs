use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    MAX_CATEGORIES, sanitize_category_name, sanitize_vault_folder_name, vault_depth,
    vault_folder_to_category_name,
};
use crate::i18n::tr;
use crate::store::VaultDeleteMode;
use crate::ui::MemeVaultApp;
use crate::ui::common::{indigo, labeled_field, red_danger, red_danger_hover};

/// Active modal dialog state for creation, editing/renaming, and deletion confirmation.
#[derive(Clone)]
pub enum ActiveModal {
    VaultForm {
        editing_vault_id: Option<i64>,
        parent_vault_id: Option<i64>,
    },
    CategoryForm,
    AssetEdit {
        asset_id: i64,
        selected_category_id: Option<i64>,
        selected_vault_id: i64,
    },
    ConfirmDeleteAsset {
        asset_id: i64,
        title: String,
        file_name: String,
    },
    ConfirmDeleteVault {
        vault_id: i64,
        name: String,
        folder_path: String,
        also_delete_disk: bool,
    },
}

pub struct ModalInputs {
    pub asset_name_input: Entity<InputState>,
    pub category_name_input: Entity<InputState>,
}

impl ModalInputs {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let asset_name_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("Unified asset name (4–128 chars)"));
        let category_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("E.G. MEMES 2026"));
        Self {
            asset_name_input,
            category_name_input,
        }
    }
}

pub fn render_active_modal(
    app: &MemeVaultApp,
    modal: &ActiveModal,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let snap = &app.snapshot;
    let lang = app.lang;

    div()
        .id("modal-overlay")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hsla(0.0, 0.0, 0.0, 0.68))
        .p_6()
        .child(match modal {
            ActiveModal::VaultForm {
                editing_vault_id,
                parent_vault_id,
            } => {
                let is_edit = editing_vault_id.is_some();
                let edit_id = *editing_vault_id;
                let selected_parent = *parent_vault_id;
                let parent_name_opt = selected_parent
                    .and_then(|pid| snap.vaults.iter().find(|v| v.id == pid))
                    .map(|v| v.name.clone());
                let raw_name = app.vault_ui.vault_name_input.read(cx).value().to_string();
                let preview_leaf = sanitize_vault_folder_name(&raw_name)
                    .unwrap_or_else(|_| "<snake_case_name>".into());
                let preview_rel = if let Some(ref parent_name) = parent_name_opt {
                    format!("{parent_name}/{preview_leaf}")
                } else {
                    preview_leaf.clone()
                };
                let mut preview_disk = app.backend.default_vault_root().to_path_buf();
                for seg in preview_rel.split('/') {
                    preview_disk = preview_disk.join(seg);
                }
                let preview_path = preview_disk.display().to_string();
                let linked_cat = vault_folder_to_category_name(&preview_rel);
                let level1_parents: Vec<_> = snap
                    .vaults
                    .iter()
                    .filter(|v| vault_depth(&v.name) == 1)
                    .cloned()
                    .collect();

                v_flex()
                    .w(px(580.))
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .shadow_lg()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(div().text_lg().font_bold().child(if is_edit {
                                tr(lang, "btn.edit")
                            } else {
                                tr(lang, "btn.create_folder")
                            }))
                            .child(
                                Button::new("modal-close-vault")
                                    .ghost()
                                    .small()
                                    .icon(IconName::Close)
                                    .label(tr(lang, "btn.close"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .when(!is_edit, |form| {
                        form.child(labeled_field(
                            tr(lang, "vault.parent_folder"),
                            h_flex()
                                .flex_wrap()
                                .gap_1p5()
                                .child(
                                    Button::new("modal-parent-root")
                                        .small()
                                        .when(selected_parent.is_none(), ButtonVariants::primary)
                                        .when(selected_parent.is_some(), |b| b.outline())
                                        .label(tr(lang, "vault.root_exports"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let Some(ActiveModal::VaultForm {
                                                parent_vault_id, ..
                                            }) = &mut this.active_modal
                                            {
                                                *parent_vault_id = None;
                                                cx.notify();
                                            }
                                        })),
                                )
                                .children(level1_parents.into_iter().map(|pv| {
                                    let pid = pv.id;
                                    let active = selected_parent == Some(pid);
                                    Button::new(format!("modal-parent-{pid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(format!("exports/{}/", pv.name))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let Some(ActiveModal::VaultForm {
                                                parent_vault_id, ..
                                            }) = &mut this.active_modal
                                            {
                                                *parent_vault_id = Some(pid);
                                                cx.notify();
                                            }
                                        }))
                                })),
                            muted,
                        ))
                    })
                    .child(labeled_field(
                        "Folder name * (snake_case lowercase — e.g. games or gta6 inside games)",
                        Input::new(&app.vault_ui.vault_name_input),
                        muted,
                    ))
                    .child(
                        v_flex()
                            .p_2p5()
                            .gap_0p5()
                            .rounded_lg()
                            .border_1()
                            .border_color(indigo().opacity(0.45))
                            .bg(theme.secondary)
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(indigo())
                                    .child(format!(
                                        "exports/{preview_rel} (video/ + audio/) · Category: {linked_cat}"
                                    )),
                            )
                            .child(div().text_xs().text_color(muted).child(preview_path)),
                    )
                    .child(labeled_field(
                        "Description (optional note about what memes belong in this folder)",
                        Input::new(&app.vault_ui.vault_desc_input),
                        muted,
                    ))
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                Button::new("modal-cancel-vault")
                                    .outline()
                                    .label(tr(lang, "btn.cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("modal-save-vault")
                                    .primary()
                                    .label(if is_edit {
                                        tr(lang, "btn.save")
                                    } else {
                                        tr(lang, "btn.create_folder")
                                    })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let name = this
                                            .vault_ui
                                            .vault_name_input
                                            .read(cx)
                                            .value()
                                            .to_string();
                                        let desc = this
                                            .vault_ui
                                            .vault_desc_input
                                            .read(cx)
                                            .value()
                                            .to_string();
                                        let cur_parent = match &this.active_modal {
                                            Some(ActiveModal::VaultForm {
                                                parent_vault_id, ..
                                            }) => *parent_vault_id,
                                            _ => selected_parent,
                                        };
                                        let res = if let Some(vid) = edit_id {
                                            this.backend.update_vault(vid, &name, None, &desc)
                                        } else {
                                            this.backend
                                                .create_vault_in_parent(&name, cur_parent, &desc)
                                                .map(|_| ())
                                        };
                                        match res {
                                            Ok(()) => {
                                                this.active_modal = None;
                                                this.reload_snapshot();
                                                this.toast_success(
                                                    "Vault saved inside exports/ (video/ + audio/).",
                                                    window,
                                                    cx,
                                                );
                                            }
                                            Err(err) => this.toast_error(err, window, cx),
                                        }
                                    })),
                            ),
                    )
                    .into_any_element()
            }
            ActiveModal::CategoryForm => {
                let raw = app
                    .modal_inputs
                    .category_name_input
                    .read(cx)
                    .value()
                    .to_string();
                let cat_count = snap.categories.len();
                let preview = match sanitize_category_name(&raw) {
                    Ok((upper, _)) => format!("Will save as: {upper}"),
                    Err(e) if !raw.trim().is_empty() => e,
                    Err(_) => tr(lang, "cat.hint").to_string(),
                };
                v_flex()
                    .w(px(500.))
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .shadow_lg()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(div().text_lg().font_bold().child(format!(
                                "{} ({cat_count}/{MAX_CATEGORIES})",
                                tr(lang, "cat.modal_title")
                            )))
                            .child(
                                Button::new("modal-close-cat")
                                    .ghost()
                                    .small()
                                    .icon(IconName::Close)
                                    .label(tr(lang, "btn.close"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(labeled_field(
                        "Category name * (UPPERCASE, letters & numbers only)",
                        Input::new(&app.modal_inputs.category_name_input),
                        muted,
                    ))
                    .child(div().text_xs().text_color(indigo()).child(preview))
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                Button::new("modal-cancel-cat")
                                    .outline()
                                    .label(tr(lang, "btn.cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("modal-save-cat")
                                    .primary()
                                    .disabled(cat_count >= MAX_CATEGORIES)
                                    .label(tr(lang, "btn.create_category"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let raw_val = this
                                            .modal_inputs
                                            .category_name_input
                                            .read(cx)
                                            .value()
                                            .to_string();
                                        match this.backend.create_category(&raw_val) {
                                            Ok(cat) => {
                                                this.active_modal = None;
                                                this.reload_snapshot();
                                                this.toast_success(
                                                    format!("Category '{}' created.", cat.name),
                                                    window,
                                                    cx,
                                                );
                                            }
                                            Err(err) => this.toast_error(err, window, cx),
                                        }
                                    })),
                            ),
                    )
                    .into_any_element()
            }
            ActiveModal::AssetEdit {
                asset_id,
                selected_category_id,
                selected_vault_id,
            } => {
                let aid = *asset_id;
                let cur_cat = *selected_category_id;
                let cur_vault = *selected_vault_id;
                v_flex()
                    .w(px(560.))
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .shadow_lg()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_lg()
                                    .font_bold()
                                    .child(tr(lang, "btn.rename_edit")),
                            )
                            .child(
                                Button::new("modal-close-asset")
                                    .ghost()
                                    .small()
                                    .icon(IconName::Close)
                                    .label(tr(lang, "btn.close"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(labeled_field(
                        "Asset Name * (4–128 chars — same title & file name on disk)",
                        Input::new(&app.modal_inputs.asset_name_input),
                        muted,
                    ))
                    .child(labeled_field(
                        tr(lang, "dl.vault_label"),
                        h_flex().flex_wrap().gap_1p5().children(snap.vaults.iter().map(|v| {
                            let vid = v.id;
                            let active = cur_vault == vid;
                            Button::new(format!("modal-asset-vault-{vid}"))
                                .small()
                                .when(active, ButtonVariants::primary)
                                .when(!active, |b| b.outline())
                                .label(v.name.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(ActiveModal::AssetEdit {
                                        selected_vault_id, ..
                                    }) = &mut this.active_modal
                                    {
                                        *selected_vault_id = vid;
                                        cx.notify();
                                    }
                                }))
                        })),
                        muted,
                    ))
                    .child(labeled_field(
                        tr(lang, "dl.category_label"),
                        h_flex().flex_wrap().gap_1p5().children(snap.categories.iter().map(|c| {
                            let cid = c.id;
                            let active = cur_cat == Some(cid);
                            Button::new(format!("modal-asset-cat-{cid}"))
                                .small()
                                .when(active, ButtonVariants::primary)
                                .when(!active, |b| b.outline())
                                .label(c.name.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(ActiveModal::AssetEdit {
                                        selected_category_id,
                                        ..
                                    }) = &mut this.active_modal
                                    {
                                        *selected_category_id = Some(cid);
                                        cx.notify();
                                    }
                                }))
                        })),
                        muted,
                    ))
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                Button::new("modal-cancel-asset")
                                    .outline()
                                    .label(tr(lang, "btn.cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("modal-save-asset")
                                    .primary()
                                    .label(tr(lang, "btn.save"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let unified_name = this
                                            .modal_inputs
                                            .asset_name_input
                                            .read(cx)
                                            .value()
                                            .to_string();
                                        let (cat_id, vault_id) = match &this.active_modal {
                                            Some(ActiveModal::AssetEdit {
                                                selected_category_id,
                                                selected_vault_id,
                                                ..
                                            }) => (*selected_category_id, Some(*selected_vault_id)),
                                            _ => (cur_cat, Some(cur_vault)),
                                        };
                                        match this.backend.edit_asset_full(
                                            aid,
                                            &unified_name,
                                            Some(unified_name.as_str()),
                                            cat_id,
                                            vault_id,
                                        ) {
                                            Ok(()) => {
                                                this.active_modal = None;
                                                this.reload_snapshot();
                                                if let Some(updated) = this
                                                    .snapshot
                                                    .assets
                                                    .iter()
                                                    .find(|a| a.id == aid)
                                                    .cloned()
                                                    && this
                                                        .preview
                                                        .asset
                                                        .as_ref()
                                                        .is_some_and(|p| p.id == aid)
                                                {
                                                    this.preview.asset = Some(updated);
                                                }
                                                this.toast_success(
                                                    "Asset updated and moved cleanly.",
                                                    window,
                                                    cx,
                                                );
                                            }
                                            Err(err) => this.toast_error(err, window, cx),
                                        }
                                    })),
                            ),
                    )
                    .into_any_element()
            }
            ActiveModal::ConfirmDeleteAsset {
                asset_id,
                title,
                file_name,
            } => {
                let aid = *asset_id;
                v_flex()
                    .w(px(460.))
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(red_danger())
                    .bg(theme.background)
                    .shadow_lg()
                    .child(
                        div()
                            .text_lg()
                            .font_bold()
                            .text_color(red_danger())
                            .child(tr(lang, "btn.confirm_delete")),
                    )
                    .child(div().text_sm().child(format!(
                        "\"{title}\" ({file_name})"
                    )))
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                Button::new("modal-cancel-del-asset")
                                    .outline()
                                    .label(tr(lang, "btn.cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("modal-confirm-del-asset")
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(red_danger())
                                    .hover(|s| s.bg(red_danger_hover()))
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(gpui_kit::white())
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.stop_video_player(window, cx);
                                        match this.backend.delete_asset(aid) {
                                            Ok(()) => {
                                                this.active_modal = None;
                                                if this
                                                    .preview
                                                    .asset
                                                    .as_ref()
                                                    .is_some_and(|p| p.id == aid)
                                                {
                                                    this.preview.clear();
                                                }
                                                this.reload_snapshot();
                                                this.toast_success("Asset deleted.", window, cx);
                                            }
                                            Err(err) => {
                                                this.active_modal = None;
                                                this.toast_error(err, window, cx);
                                            }
                                        }
                                    }))
                                    .child(tr(lang, "btn.confirm_delete")),
                            ),
                    )
                    .into_any_element()
            }
            ActiveModal::ConfirmDeleteVault {
                vault_id,
                name,
                folder_path,
                also_delete_disk,
            } => {
                let vid = *vault_id;
                let del_disk = *also_delete_disk;
                v_flex()
                    .w(px(500.))
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(red_danger())
                    .bg(theme.background)
                    .shadow_lg()
                    .child(
                        div()
                            .text_lg()
                            .font_bold()
                            .text_color(red_danger())
                            .child(tr(lang, "btn.confirm_delete")),
                    )
                    .child(div().text_sm().child(format!("Vault: \"{name}\"")))
                    .child(div().text_xs().text_color(muted).child(folder_path.clone()))
                    .child(
                        Button::new("modal-toggle-disk-del")
                            .small()
                            .when(del_disk, ButtonVariants::primary)
                            .when(!del_disk, |b| b.outline())
                            .label(if del_disk {
                                "☑ Also delete files from disk"
                            } else {
                                "☐ Keep files on disk (remove from database only)"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(ActiveModal::ConfirmDeleteVault {
                                    also_delete_disk,
                                    ..
                                }) = &mut this.active_modal
                                {
                                    *also_delete_disk = !*also_delete_disk;
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                Button::new("modal-cancel-del-vault")
                                    .outline()
                                    .label(tr(lang, "btn.cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_modal = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("modal-confirm-del-vault")
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(red_danger())
                                    .hover(|s| s.bg(red_danger_hover()))
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(gpui_kit::white())
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let mode = if del_disk {
                                            VaultDeleteMode::AlsoRemoveDiskFiles
                                        } else {
                                            VaultDeleteMode::DatabaseOnly
                                        };
                                        this.stop_video_player(window, cx);
                                        match this.backend.delete_vault(vid, mode) {
                                            Ok(()) => {
                                                this.active_modal = None;
                                                if this.vault_ui.selected_vault_id == Some(vid) {
                                                    this.vault_ui.selected_vault_id = None;
                                                }
                                                this.reload_snapshot();
                                                this.toast_success("Vault deleted.", window, cx);
                                            }
                                            Err(err) => {
                                                this.active_modal = None;
                                                this.toast_error(err, window, cx);
                                            }
                                        }
                                    }))
                                    .child(tr(lang, "btn.confirm_delete")),
                            ),
                    )
                    .into_any_element()
            }
        })
}
