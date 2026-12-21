use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{
    MAX_CATEGORIES, PLAYLIST_COVER_RECOMMENDATION, format_bytes, sanitize_category_name,
    sanitize_vault_folder_name, vault_depth, vault_folder_to_category_name,
};
use crate::i18n::tr;
use crate::store::VaultDeleteMode;
use crate::ui::DoClipApp;
use crate::ui::common::{
    indigo, labeled_field, parse_hex_color, red_danger, red_danger_hover, spotify_green,
};
use crate::ui::library::{clear_playlist_cover, pick_and_import_playlist_cover};

/// Active tab inside the Manage Playlists & Categories modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManageTab {
    Playlists,
    Categories,
}

/// Active modal dialog state for creation, editing/renaming, bulk moving, and deletion confirmation.
#[derive(Clone)]
pub enum ActiveModal {
    VaultForm {
        editing_vault_id: Option<i64>,
        parent_vault_id: Option<i64>,
    },
    CategoryForm,
    ManageLibrary {
        tab: ManageTab,
        selected_vault_id: Option<i64>,
        target_vault_id: Option<i64>,
        also_delete_disk: bool,
        selected_category_id: Option<i64>,
        target_category_id: Option<i64>,
    },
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
    pub manage_vault_name_input: Entity<InputState>,
    pub manage_vault_desc_input: Entity<InputState>,
    pub manage_category_name_input: Entity<InputState>,
}

impl ModalInputs {
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let asset_name_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("Unified asset name (4–128 chars)"));
        let category_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("E.G. MEMES 2026"));
        let manage_vault_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Playlist name (snake_case)"));
        let manage_vault_desc_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Optional playlist description"));
        let manage_category_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("UPPERCASE CATEGORY NAME"));
        Self {
            asset_name_input,
            category_name_input,
            manage_vault_name_input,
            manage_vault_desc_input,
            manage_category_name_input,
        }
    }
}

pub fn render_active_modal(
    app: &DoClipApp,
    modal: &ActiveModal,
    cx: &mut Context<DoClipApp>,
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
                    .rounded_md()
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
                            .rounded_sm()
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
                    .rounded_md()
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
            ActiveModal::ManageLibrary {
                tab,
                selected_vault_id,
                target_vault_id,
                also_delete_disk,
                selected_category_id,
                target_category_id,
            } => {
                let active_tab = *tab;
                let cur_vid = *selected_vault_id;
                let dst_vid = *target_vault_id;
                let del_disk = *also_delete_disk;
                let cur_cid = *selected_category_id;
                let dst_cid = *target_category_id;
                let can_delete = app.session_delete_enabled;
                let accent = spotify_green(app.dark);
                let accent_fg = if app.dark {
                    gpui_kit::black()
                } else {
                    gpui_kit::white()
                };

                let sel_vault = cur_vid.and_then(|id| snap.vaults.iter().find(|v| v.id == id));
                let sel_vault_count = sel_vault.map_or(0, |v| v.asset_count);
                let sel_cat = cur_cid.and_then(|id| snap.categories.iter().find(|c| c.id == id));
                let sel_cat_count = cur_cid.map_or(0, |cid| {
                    snap.assets
                        .iter()
                        .filter(|a| a.category_id == Some(cid))
                        .count()
                });

                let modal_w = (app.display_profile.width as f32 - 80.0).clamp(580.0, 740.0);
                let modal_max_h = (app.display_profile.height as f32 - 80.0).clamp(520.0, 760.0);

                v_flex()
                    .w(px(modal_w))
                    .max_h(px(modal_max_h))
                    .overflow_y_scrollbar()
                    .p_6()
                    .gap_4()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .shadow_lg()
                    // Modal Header
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_bold()
                                            .child(tr(lang, "lib.manage_title")),
                                    )
                                    .child(div().text_xs().text_color(muted).child(
                                        "Rename playlists/categories, bulk-move items, or transfer items before deleting.",
                                    )),
                            )
                            .child(
                                Button::new("modal-close-manage")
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
                    // Tab Switcher: Playlists (Folders) | Categories
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("manage-tab-playlists")
                                    .flex_1()
                                    .when(active_tab == ManageTab::Playlists, ButtonVariants::primary)
                                    .when(active_tab != ManageTab::Playlists, |b| b.outline())
                                    .label(format!(
                                        "{} / Folders ({})",
                                        tr(lang, "lib.playlists"),
                                        snap.vaults.len()
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let vid = match &this.active_modal {
                                            Some(ActiveModal::ManageLibrary {
                                                selected_vault_id,
                                                ..
                                            }) => *selected_vault_id,
                                            _ => None,
                                        }
                                        .or_else(|| this.snapshot.vaults.first().map(|v| v.id));
                                        this.open_manage_library_modal(
                                            ManageTab::Playlists,
                                            vid,
                                            None,
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                Button::new("manage-tab-categories")
                                    .flex_1()
                                    .when(
                                        active_tab == ManageTab::Categories,
                                        ButtonVariants::primary,
                                    )
                                    .when(active_tab != ManageTab::Categories, |b| b.outline())
                                    .label(format!(
                                        "Categories ({}/{MAX_CATEGORIES})",
                                        snap.categories.len()
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let cid = match &this.active_modal {
                                            Some(ActiveModal::ManageLibrary {
                                                selected_category_id,
                                                ..
                                            }) => *selected_category_id,
                                            _ => None,
                                        }
                                        .or_else(|| this.snapshot.categories.first().map(|c| c.id));
                                        this.open_manage_library_modal(
                                            ManageTab::Categories,
                                            None,
                                            cid,
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    )
                    // TAB 1: PLAYLISTS (FOLDERS)
                    .when(active_tab == ManageTab::Playlists, |modal| {
                        let other_vaults: Vec<_> = snap
                            .vaults
                            .iter()
                            .filter(|v| Some(v.id) != cur_vid)
                            .cloned()
                            .collect();
                        let src_name = sel_vault
                            .map(|v| v.name.clone())
                            .unwrap_or_else(|| "-".into());
                        let src_cover_path = sel_vault
                            .filter(|v| !v.cover_image_path.is_empty())
                            .map(|v| PathBuf::from(&v.cover_image_path))
                            .filter(|p| p.is_file());
                        let src_has_cover = src_cover_path.is_some();

                        modal
                            // 1. Source Playlist Selector
                            .child(labeled_field(
                                "1. Select Playlist (exports/ folder)",
                                h_flex().flex_wrap().gap_1p5().children(snap.vaults.iter().map(
                                    |v| {
                                        let vid = v.id;
                                        let vname = v.name.clone();
                                        let vdesc = v.description.clone();
                                        let active = cur_vid == Some(vid);
                                        Button::new(format!("manage-src-vault-{vid}"))
                                            .small()
                                            .when(active, ButtonVariants::primary)
                                            .when(!active, |b| b.outline())
                                            .label(format!(
                                                "{} ({}) · {}",
                                                v.name,
                                                v.asset_count,
                                                format_bytes(v.size_bytes)
                                            ))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                let leaf = vname
                                                    .rsplit('/')
                                                    .next()
                                                    .unwrap_or(&vname)
                                                    .to_string();
                                                this.modal_inputs
                                                    .manage_vault_name_input
                                                    .update(cx, |s, cx| {
                                                        s.set_value(leaf, window, cx)
                                                    });
                                                this.modal_inputs
                                                    .manage_vault_desc_input
                                                    .update(cx, |s, cx| {
                                                        s.set_value(vdesc.clone(), window, cx)
                                                    });
                                                let next_dst = this
                                                    .snapshot
                                                    .vaults
                                                    .iter()
                                                    .find(|o| o.id != vid)
                                                    .map(|o| o.id);
                                                if let Some(ActiveModal::ManageLibrary {
                                                    selected_vault_id,
                                                    target_vault_id,
                                                    ..
                                                }) = &mut this.active_modal
                                                {
                                                    *selected_vault_id = Some(vid);
                                                    *target_vault_id = next_dst;
                                                }
                                                cx.notify();
                                            }))
                                    },
                                )),
                                muted,
                            ))
                            // 2. Rename Playlist
                            .child(
                                v_flex()
                                    .p_3p5()
                                    .gap_2p5()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.secondary)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .text_color(muted)
                                            .child(format!(
                                                "2. RENAME PLAYLIST 'exports/{src_name}/' (snake_case)"
                                            )),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Input::new(
                                                    &app.modal_inputs.manage_vault_name_input,
                                                )
                                                .flex_1(),
                                            )
                                            .child(
                                                Input::new(
                                                    &app.modal_inputs.manage_vault_desc_input,
                                                )
                                                .flex_1(),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(div().text_xs().text_color(muted).child(
                                                "Renames folder on disk under exports/ and updates all SQLite asset paths.",
                                            ))
                                            .child(
                                                Button::new("manage-save-vault-name")
                                                    .primary()
                                                    .small()
                                                    .disabled(cur_vid.is_none())
                                                    .label(tr(lang, "btn.save"))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            let Some(vid) = cur_vid else { return };
                                                            let name = this
                                                                .modal_inputs
                                                                .manage_vault_name_input
                                                                .read(cx)
                                                                .value()
                                                                .to_string();
                                                            let desc = this
                                                                .modal_inputs
                                                                .manage_vault_desc_input
                                                                .read(cx)
                                                                .value()
                                                                .to_string();
                                                            match this.backend.update_vault(
                                                                vid, &name, None, &desc,
                                                            ) {
                                                                Ok(()) => {
                                                                    this.reload_snapshot();
                                                                    this.toast_success(
                                                                        "Playlist renamed and disk paths synced.",
                                                                        window,
                                                                        cx,
                                                                    );
                                                                }
                                                                Err(err) => this
                                                                    .toast_error(err, window, cx),
                                                            }
                                                        },
                                                    )),
                                            ),
                                    ),
                            )
                            // 2b. Playlist Cover / Logo Artwork
                            .child(
                                h_flex()
                                    .p_3p5()
                                    .gap_3p5()
                                    .items_center()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.secondary)
                                    .child(
                                        div()
                                            .w(px(64.))
                                            .h(px(64.))
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_md()
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(theme.border)
                                            .bg(accent)
                                            .text_sm()
                                            .font_bold()
                                            .text_color(accent_fg)
                                            .child(if let Some(cp) = src_cover_path {
                                                img(cp)
                                                    .w_full()
                                                    .h_full()
                                                    .object_fit(ObjectFit::Cover)
                                                    .into_any_element()
                                            } else {
                                                src_name
                                                    .chars()
                                                    .filter(|c| c.is_ascii_alphanumeric())
                                                    .take(2)
                                                    .collect::<String>()
                                                    .to_ascii_uppercase()
                                                    .into_any_element()
                                            }),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1p5()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_bold()
                                                    .text_color(muted)
                                                    .child("PLAYLIST COVER / LOGO ARTWORK"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(PLAYLIST_COVER_RECOMMENDATION),
                                            )
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .pt_0p5()
                                                    .child(
                                                        Button::new("manage-import-cover")
                                                            .primary()
                                                            .small()
                                                            .disabled(cur_vid.is_none())
                                                            .icon(IconName::FolderOpen)
                                                            .label(tr(lang, "lib.cover_import"))
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    if let Some(vid) = cur_vid {
                                                                        pick_and_import_playlist_cover(
                                                                            this, vid, window, cx,
                                                                        );
                                                                    }
                                                                },
                                                            )),
                                                    )
                                                    .when(src_has_cover, |row| {
                                                        row.child(
                                                            Button::new("manage-clear-cover")
                                                                .outline()
                                                                .small()
                                                                .label(tr(
                                                                    lang,
                                                                    "lib.cover_remove",
                                                                ))
                                                                .on_click(cx.listener(
                                                                    move |this, _, window, cx| {
                                                                        if let Some(vid) = cur_vid {
                                                                            clear_playlist_cover(
                                                                                this, vid, window,
                                                                                cx,
                                                                            );
                                                                        }
                                                                    },
                                                                )),
                                                        )
                                                    }),
                                            ),
                                    ),
                            )
                            // 3. Move All Items to Another Playlist
                            .child(
                                v_flex()
                                    .p_3p5()
                                    .gap_2p5()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.secondary)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .text_color(muted)
                                            .child(format!(
                                                "3. MOVE ALL ITEMS ({sel_vault_count}) TO ANOTHER PLAYLIST"
                                            )),
                                    )
                                    .child(
                                        h_flex().flex_wrap().gap_1p5().children(
                                            other_vaults.into_iter().map(|ov| {
                                                let oid = ov.id;
                                                let active = dst_vid == Some(oid);
                                                Button::new(format!("manage-dst-vault-{oid}"))
                                                    .small()
                                                    .when(active, ButtonVariants::primary)
                                                    .when(!active, |b| b.outline())
                                                    .label(format!(
                                                        "exports/{}/ ({})",
                                                        ov.name, ov.asset_count
                                                    ))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if let Some(ActiveModal::ManageLibrary {
                                                            target_vault_id,
                                                            ..
                                                        }) = &mut this.active_modal
                                                        {
                                                            *target_vault_id = Some(oid);
                                                            cx.notify();
                                                        }
                                                    }))
                                            }),
                                        ),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(div().text_xs().text_color(muted).child(
                                                "Moves .mp4 and .mp3 files into the destination folder's video/ and audio/ dirs.",
                                            ))
                                            .child(
                                                h_flex()
                                                    .id("manage-move-vault-items")
                                                    .px_3p5()
                                                    .py_1p5()
                                                    .rounded_full()
                                                    .bg(accent)
                                                    .text_color(accent_fg)
                                                    .text_xs()
                                                    .font_bold()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            let (Some(src), Some(dst)) =
                                                                (cur_vid, dst_vid)
                                                            else {
                                                                this.toast_warning(
                                                                    "Select both source and destination playlists.",
                                                                    window,
                                                                    cx,
                                                                );
                                                                return;
                                                            };
                                                            match this
                                                                .backend
                                                                .move_all_assets_between_vaults(
                                                                    src, dst,
                                                                ) {
                                                                Ok(n) => {
                                                                    this.reload_snapshot();
                                                                    this.toast_success(
                                                                        format!(
                                                                            "Moved {n} item(s) to destination playlist."
                                                                        ),
                                                                        window,
                                                                        cx,
                                                                    );
                                                                }
                                                                Err(err) => this
                                                                    .toast_error(err, window, cx),
                                                            }
                                                        },
                                                    ))
                                                    .child(format!(
                                                        "{} ({sel_vault_count})",
                                                        tr(lang, "lib.move_items_btn")
                                                    )),
                                            ),
                                    ),
                            )
                            // 4. Delete Playlist (Session Delete Guard Strictly Respected)
                            .when(!can_delete, |col| {
                                col.child(
                                    div()
                                        .p_3()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(theme.border)
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "lib.delete_locked_hint")),
                                )
                            })
                            .when(can_delete && cur_vid.is_some(), |col| {
                                let vid = cur_vid.unwrap_or(0);
                                col.child(
                                    v_flex()
                                        .p_3p5()
                                        .gap_2p5()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(red_danger())
                                        .bg(theme.secondary)
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_bold()
                                                .text_color(red_danger())
                                                .child(format!(
                                                    "4. TRANSFER & DELETE PLAYLIST '{src_name}'"
                                                )),
                                        )
                                        .child(
                                            Button::new("manage-toggle-disk-del")
                                                .small()
                                                .when(del_disk, ButtonVariants::primary)
                                                .when(!del_disk, |b| b.outline())
                                                .label(if del_disk {
                                                    "☑ Also delete folder from disk"
                                                } else {
                                                    "☐ Keep folder on disk (remove from database only)"
                                                })
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    if let Some(ActiveModal::ManageLibrary {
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
                                                .when_some(dst_vid, |row, target| {
                                                    row.child(
                                                        div()
                                                            .id("manage-move-and-del-vault")
                                                            .px_4()
                                                            .py_2()
                                                            .rounded_full()
                                                            .bg(red_danger())
                                                            .hover(|s| s.bg(red_danger_hover()))
                                                            .text_xs()
                                                            .font_bold()
                                                            .text_color(gpui_kit::white())
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    let mode = if del_disk {
                                                                        VaultDeleteMode::AlsoRemoveDiskFiles
                                                                    } else {
                                                                        VaultDeleteMode::DatabaseOnly
                                                                    };
                                                                    this.stop_video_player(
                                                                        window, cx,
                                                                    );
                                                                    match this
                                                                        .backend
                                                                        .delete_vault_with_transfer(
                                                                            vid,
                                                                            Some(target),
                                                                            mode,
                                                                        ) {
                                                                        Ok(moved) => {
                                                                            this.active_modal =
                                                                                None;
                                                                            if this
                                                                                .vault_ui
                                                                                .selected_vault_id
                                                                                == Some(vid)
                                                                            {
                                                                                this.vault_ui
                                                                                    .selected_vault_id =
                                                                                    None;
                                                                            }
                                                                            if this
                                                                                .library_ui
                                                                                .selected_vault_id
                                                                                == Some(vid)
                                                                            {
                                                                                this.library_ui
                                                                                    .selected_vault_id =
                                                                                    Some(target);
                                                                            }
                                                                            this.reload_snapshot();
                                                                            this.toast_success(
                                                                                format!(
                                                                                    "Moved {moved} item(s) and deleted playlist."
                                                                                ),
                                                                                window,
                                                                                cx,
                                                                            );
                                                                        }
                                                                        Err(err) => this
                                                                            .toast_error(
                                                                                err, window, cx,
                                                                            ),
                                                                    }
                                                                },
                                                            ))
                                                            .child(format!(
                                                                "{} ({sel_vault_count})",
                                                                tr(lang, "lib.move_and_delete")
                                                            )),
                                                    )
                                                })
                                                .child(
                                                    Button::new("manage-del-vault-direct")
                                                        .outline()
                                                        .small()
                                                        .icon(IconName::Delete)
                                                        .label(tr(lang, "btn.delete"))
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                let mode = if del_disk {
                                                                    VaultDeleteMode::AlsoRemoveDiskFiles
                                                                } else {
                                                                    VaultDeleteMode::DatabaseOnly
                                                                };
                                                                this.stop_video_player(window, cx);
                                                                match this
                                                                    .backend
                                                                    .delete_vault_with_transfer(
                                                                        vid, None, mode,
                                                                    ) {
                                                                    Ok(_) => {
                                                                        this.active_modal = None;
                                                                        if this
                                                                            .vault_ui
                                                                            .selected_vault_id
                                                                            == Some(vid)
                                                                        {
                                                                            this.vault_ui
                                                                                .selected_vault_id =
                                                                                None;
                                                                        }
                                                                        if this
                                                                            .library_ui
                                                                            .selected_vault_id
                                                                            == Some(vid)
                                                                        {
                                                                            this.library_ui
                                                                                .selected_vault_id =
                                                                                None;
                                                                        }
                                                                        this.reload_snapshot();
                                                                        this.toast_success(
                                                                            "Playlist deleted.",
                                                                            window,
                                                                            cx,
                                                                        );
                                                                    }
                                                                    Err(err) => this.toast_error(
                                                                        err, window, cx,
                                                                    ),
                                                                }
                                                            },
                                                        )),
                                                ),
                                        ),
                                )
                            })
                    })
                    // TAB 2: CATEGORIES
                    .when(active_tab == ManageTab::Categories, |modal| {
                        let other_cats: Vec<_> = snap
                            .categories
                            .iter()
                            .filter(|c| Some(c.id) != cur_cid)
                            .cloned()
                            .collect();
                        let src_cat_name = sel_cat
                            .map(|c| c.name.clone())
                            .unwrap_or_else(|| "-".into());

                        modal
                            // 1. Source Category Selector
                            .child(labeled_field(
                                "1. Select Category (UPPERCASE)",
                                h_flex().flex_wrap().gap_1p5().children(
                                    snap.categories.iter().map(|c| {
                                        let cid = c.id;
                                        let cname = c.name.clone();
                                        let active = cur_cid == Some(cid);
                                        let cnt = snap
                                            .assets
                                            .iter()
                                            .filter(|a| a.category_id == Some(cid))
                                            .count();
                                        let dot = parse_hex_color(&c.color);
                                        h_flex()
                                            .id(format!("manage-src-cat-{cid}"))
                                            .px_2p5()
                                            .py_1()
                                            .gap_1p5()
                                            .items_center()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(if active {
                                                accent
                                            } else {
                                                theme.border
                                            })
                                            .bg(if active {
                                                theme.primary
                                            } else {
                                                theme.secondary
                                            })
                                            .text_color(if active {
                                                theme.primary_foreground
                                            } else {
                                                theme.foreground
                                            })
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.modal_inputs
                                                    .manage_category_name_input
                                                    .update(cx, |s, cx| {
                                                        s.set_value(cname.clone(), window, cx)
                                                    });
                                                let next_dst = this
                                                    .snapshot
                                                    .categories
                                                    .iter()
                                                    .find(|o| o.id != cid)
                                                    .map(|o| o.id);
                                                if let Some(ActiveModal::ManageLibrary {
                                                    selected_category_id,
                                                    target_category_id,
                                                    ..
                                                }) = &mut this.active_modal
                                                {
                                                    *selected_category_id = Some(cid);
                                                    *target_category_id = next_dst;
                                                }
                                                cx.notify();
                                            }))
                                            .child(
                                                div()
                                                    .w(px(8.))
                                                    .h(px(8.))
                                                    .rounded_full()
                                                    .bg(dot),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_bold()
                                                    .child(format!("{} ({cnt})", c.name)),
                                            )
                                    }),
                                ),
                                muted,
                            ))
                            // 2. Rename Category
                            .child(
                                v_flex()
                                    .p_3p5()
                                    .gap_2p5()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.secondary)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .text_color(muted)
                                            .child(format!(
                                                "2. RENAME CATEGORY '{src_cat_name}' (UPPERCASE alphanumeric only)"
                                            )),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Input::new(
                                                    &app.modal_inputs.manage_category_name_input,
                                                )
                                                .flex_1(),
                                            )
                                            .child(
                                                Button::new("manage-save-cat-name")
                                                    .primary()
                                                    .small()
                                                    .disabled(cur_cid.is_none())
                                                    .label(tr(lang, "btn.save"))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            let Some(cid) = cur_cid else { return };
                                                            let raw = this
                                                                .modal_inputs
                                                                .manage_category_name_input
                                                                .read(cx)
                                                                .value()
                                                                .to_string();
                                                            match this
                                                                .backend
                                                                .update_category(cid, &raw)
                                                            {
                                                                Ok(cat) => {
                                                                    this.reload_snapshot();
                                                                    this.toast_success(
                                                                        format!(
                                                                            "Category renamed to '{}'.",
                                                                            cat.name
                                                                        ),
                                                                        window,
                                                                        cx,
                                                                    );
                                                                }
                                                                Err(err) => this
                                                                    .toast_error(err, window, cx),
                                                            }
                                                        },
                                                    )),
                                            ),
                                    ),
                            )
                            // 3. Move All Items to Another Category
                            .child(
                                v_flex()
                                    .p_3p5()
                                    .gap_2p5()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.secondary)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .text_color(muted)
                                            .child(format!(
                                                "3. MOVE ALL ITEMS ({sel_cat_count}) TO ANOTHER CATEGORY"
                                            )),
                                    )
                                    .child(
                                        h_flex().flex_wrap().gap_1p5().children(
                                            other_cats.into_iter().map(|oc| {
                                                let oid = oc.id;
                                                let active = dst_cid == Some(oid);
                                                Button::new(format!("manage-dst-cat-{oid}"))
                                                    .small()
                                                    .when(active, ButtonVariants::primary)
                                                    .when(!active, |b| b.outline())
                                                    .label(oc.name.clone())
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if let Some(ActiveModal::ManageLibrary {
                                                            target_category_id,
                                                            ..
                                                        }) = &mut this.active_modal
                                                        {
                                                            *target_category_id = Some(oid);
                                                            cx.notify();
                                                        }
                                                    }))
                                            }),
                                        ),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_end()
                                            .child(
                                                h_flex()
                                                    .id("manage-move-cat-items")
                                                    .px_3p5()
                                                    .py_1p5()
                                                    .rounded_full()
                                                    .bg(accent)
                                                    .text_color(accent_fg)
                                                    .text_xs()
                                                    .font_bold()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            let (Some(src), Some(dst)) =
                                                                (cur_cid, dst_cid)
                                                            else {
                                                                this.toast_warning(
                                                                    "Select both source and destination categories.",
                                                                    window,
                                                                    cx,
                                                                );
                                                                return;
                                                            };
                                                            match this
                                                                .backend
                                                                .move_all_assets_between_categories(
                                                                    src,
                                                                    Some(dst),
                                                                ) {
                                                                Ok(n) => {
                                                                    this.reload_snapshot();
                                                                    this.toast_success(
                                                                        format!(
                                                                            "Moved {n} item(s) to destination category."
                                                                        ),
                                                                        window,
                                                                        cx,
                                                                    );
                                                                }
                                                                Err(err) => this
                                                                    .toast_error(err, window, cx),
                                                            }
                                                        },
                                                    ))
                                                    .child(format!(
                                                        "{} ({sel_cat_count})",
                                                        tr(lang, "lib.move_items_btn")
                                                    )),
                                            ),
                                    ),
                            )
                            // 4. Delete Category (Session Delete Guard Strictly Respected)
                            .when(!can_delete, |col| {
                                col.child(
                                    div()
                                        .p_3()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(theme.border)
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "lib.delete_locked_hint")),
                                )
                            })
                            .when(can_delete && cur_cid.is_some(), |col| {
                                let cid = cur_cid.unwrap_or(0);
                                col.child(
                                    v_flex()
                                        .p_3p5()
                                        .gap_2p5()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(red_danger())
                                        .bg(theme.secondary)
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_bold()
                                                .text_color(red_danger())
                                                .child(format!(
                                                    "4. TRANSFER & DELETE CATEGORY '{src_cat_name}'"
                                                )),
                                        )
                                        .child(
                                            h_flex()
                                                .justify_end()
                                                .gap_2()
                                                .when_some(dst_cid, |row, target| {
                                                    row.child(
                                                        div()
                                                            .id("manage-move-and-del-cat")
                                                            .px_4()
                                                            .py_2()
                                                            .rounded_full()
                                                            .bg(red_danger())
                                                            .hover(|s| s.bg(red_danger_hover()))
                                                            .text_xs()
                                                            .font_bold()
                                                            .text_color(gpui_kit::white())
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    match this
                                                                        .backend
                                                                        .delete_category(
                                                                            cid,
                                                                            Some(target),
                                                                        ) {
                                                                        Ok(moved) => {
                                                                            this.active_modal =
                                                                                None;
                                                                            if this
                                                                                .vault_ui
                                                                                .selected_category_id
                                                                                == Some(cid)
                                                                            {
                                                                                this.vault_ui
                                                                                    .selected_category_id =
                                                                                    None;
                                                                            }
                                                                            if this
                                                                                .library_ui
                                                                                .selected_category_id
                                                                                == Some(cid)
                                                                            {
                                                                                this.library_ui
                                                                                    .selected_category_id =
                                                                                    Some(target);
                                                                            }
                                                                            this.reload_snapshot();
                                                                            this.toast_success(
                                                                                format!(
                                                                                    "Moved {moved} item(s) and deleted category."
                                                                                ),
                                                                                window,
                                                                                cx,
                                                                            );
                                                                        }
                                                                        Err(err) => this
                                                                            .toast_error(
                                                                                err, window, cx,
                                                                            ),
                                                                    }
                                                                },
                                                            ))
                                                            .child(format!(
                                                                "{} ({sel_cat_count})",
                                                                tr(lang, "lib.move_and_delete")
                                                            )),
                                                    )
                                                })
                                                .child(
                                                    Button::new("manage-del-cat-direct")
                                                        .outline()
                                                        .small()
                                                        .icon(IconName::Delete)
                                                        .label(tr(lang, "btn.delete"))
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                match this
                                                                    .backend
                                                                    .delete_category(cid, None)
                                                                {
                                                                    Ok(_) => {
                                                                        this.active_modal = None;
                                                                        if this
                                                                            .vault_ui
                                                                            .selected_category_id
                                                                            == Some(cid)
                                                                        {
                                                                            this.vault_ui
                                                                                .selected_category_id =
                                                                                None;
                                                                        }
                                                                        if this
                                                                            .library_ui
                                                                            .selected_category_id
                                                                            == Some(cid)
                                                                        {
                                                                            this.library_ui
                                                                                .selected_category_id =
                                                                                None;
                                                                        }
                                                                        this.reload_snapshot();
                                                                        this.toast_success(
                                                                            "Category deleted.",
                                                                            window,
                                                                            cx,
                                                                        );
                                                                    }
                                                                    Err(err) => this.toast_error(
                                                                        err, window, cx,
                                                                    ),
                                                                }
                                                            },
                                                        )),
                                                ),
                                        ),
                                )
                            })
                    })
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
                    .rounded_md()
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
                    .rounded_md()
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
                    .rounded_md()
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
