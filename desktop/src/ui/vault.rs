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
    pub open_dropdown: Option<&'static str>,
    pub search_input: Entity<InputState>,
    pub vault_name_input: Entity<InputState>,
    pub vault_desc_input: Entity<InputState>,
}

impl VaultUiState {
    pub fn new(window: &mut Window, cx: &mut Context<MemeVaultApp>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Search by asset name / description...")
        });
        let vault_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. gta6 or memes_whatsapp"));
        let vault_desc_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Short description"));

        Self {
            selected_vault_id: None,
            selected_category_id: None,
            format_filter: "all".into(),
            open_dropdown: None,
            search_input,
            vault_name_input,
            vault_desc_input,
        }
    }
}

/// Home page:
/// - Search & category filter bar right at the top (below the Home header row)
/// - 3 equal-width columns with uniform card styling:
///   1) Vault folders  |  2) Individual assets  |  3) Live playable preview
/// - Delete buttons are completely hidden when `session_delete_enabled == false`.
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
                // Task 7a: Main search filters strictly by asset description/name (title & file_name)
                let hay = format!("{} {}", a.title, a.file_name).to_lowercase();
                if !hay.contains(&query) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    let active_folder_label = app
        .vault_ui
        .selected_vault_id
        .and_then(|vid| snap.vaults.iter().find(|v| v.id == vid))
        .map(|v| format!("Folder: {} ▾", v.name))
        .unwrap_or_else(|| format!("Folder: {} ▾", tr(lang, "vault.all_folders")));
    let active_cat_label = app
        .vault_ui
        .selected_category_id
        .and_then(|cid| snap.categories.iter().find(|c| c.id == cid))
        .map(|c| format!("Category: {} ▾", c.name))
        .unwrap_or_else(|| format!("Category: {} ▾", tr(lang, "vault.all_categories")));
    let active_fmt_label = match app.vault_ui.format_filter.as_str() {
        "mp4" => "Format: .mp4 ▾".to_string(),
        "mp3" => "Format: .mp3 ▾".to_string(),
        _ => format!("Format: {} ▾", tr(lang, "vault.all_formats")),
    };
    let open_dd = app.vault_ui.open_dropdown;

    v_flex()
        .w_full()
        .gap_4()
        // Task 7: Clean Search (asset name only) + 3 Dropdown Selectors (Folder, Category, Format)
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
                        .flex_wrap()
                        .gap_2()
                        .items_center()
                        .child(Input::new(&app.vault_ui.search_input).flex_1())
                        .child(
                            Button::new("dd-folder")
                                .small()
                                .when(
                                    open_dd == Some("folder")
                                        || app.vault_ui.selected_vault_id.is_some(),
                                    ButtonVariants::primary,
                                )
                                .when(
                                    open_dd != Some("folder")
                                        && app.vault_ui.selected_vault_id.is_none(),
                                    |b| b.outline(),
                                )
                                .label(active_folder_label)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.open_dropdown =
                                        if this.vault_ui.open_dropdown == Some("folder") {
                                            None
                                        } else {
                                            Some("folder")
                                        };
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("dd-category")
                                .small()
                                .when(
                                    open_dd == Some("category")
                                        || app.vault_ui.selected_category_id.is_some(),
                                    ButtonVariants::primary,
                                )
                                .when(
                                    open_dd != Some("category")
                                        && app.vault_ui.selected_category_id.is_none(),
                                    |b| b.outline(),
                                )
                                .label(active_cat_label)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.open_dropdown =
                                        if this.vault_ui.open_dropdown == Some("category") {
                                            None
                                        } else {
                                            Some("category")
                                        };
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("dd-format")
                                .small()
                                .when(
                                    open_dd == Some("format")
                                        || app.vault_ui.format_filter != "all",
                                    ButtonVariants::primary,
                                )
                                .when(
                                    open_dd != Some("format")
                                        && app.vault_ui.format_filter == "all",
                                    |b| b.outline(),
                                )
                                .label(active_fmt_label)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.vault_ui.open_dropdown =
                                        if this.vault_ui.open_dropdown == Some("format") {
                                            None
                                        } else {
                                            Some("format")
                                        };
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(tr(lang, "vault.search_desc")),
                )
                .when(open_dd == Some("folder"), |bar| {
                    bar.child(
                        h_flex()
                            .flex_wrap()
                            .gap_1p5()
                            .p_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(indigo().opacity(0.45))
                            .bg(theme.background)
                            .child(
                                Button::new("dd-opt-folder-all")
                                    .small()
                                    .when(
                                        app.vault_ui.selected_vault_id.is_none(),
                                        ButtonVariants::primary,
                                    )
                                    .when(app.vault_ui.selected_vault_id.is_some(), |b| b.outline())
                                    .label(tr(lang, "vault.all_folders"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.vault_ui.selected_vault_id = None;
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    })),
                            )
                            .children(snap.vaults.iter().map(|v| {
                                let vid = v.id;
                                let active = app.vault_ui.selected_vault_id == Some(vid);
                                Button::new(format!("dd-opt-folder-{vid}"))
                                    .small()
                                    .when(active, ButtonVariants::primary)
                                    .when(!active, |b| b.outline())
                                    .label(v.name.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.vault_ui.selected_vault_id = Some(vid);
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    }))
                            })),
                    )
                })
                .when(open_dd == Some("category"), |bar| {
                    bar.child(
                        h_flex()
                            .flex_wrap()
                            .gap_1p5()
                            .p_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(indigo().opacity(0.45))
                            .bg(theme.background)
                            .child(
                                Button::new("dd-opt-cat-all")
                                    .small()
                                    .when(
                                        app.vault_ui.selected_category_id.is_none(),
                                        ButtonVariants::primary,
                                    )
                                    .when(
                                        app.vault_ui.selected_category_id.is_some(),
                                        |b| b.outline(),
                                    )
                                    .label(tr(lang, "vault.all_categories"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.vault_ui.selected_category_id = None;
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    })),
                            )
                            .children(snap.categories.iter().map(|cat| {
                                let cid = cat.id;
                                let active = app.vault_ui.selected_category_id == Some(cid);
                                Button::new(format!("dd-opt-cat-{cid}"))
                                    .small()
                                    .when(active, ButtonVariants::primary)
                                    .when(!active, |b| b.outline())
                                    .label(cat.name.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.vault_ui.selected_category_id = Some(cid);
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    }))
                            })),
                    )
                })
                .when(open_dd == Some("format"), |bar| {
                    bar.child(
                        h_flex()
                            .flex_wrap()
                            .gap_1p5()
                            .p_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(indigo().opacity(0.45))
                            .bg(theme.background)
                            .child(
                                Button::new("dd-opt-fmt-all")
                                    .small()
                                    .when(
                                        app.vault_ui.format_filter == "all",
                                        ButtonVariants::primary,
                                    )
                                    .when(app.vault_ui.format_filter != "all", |b| b.outline())
                                    .label(tr(lang, "vault.all_formats"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.vault_ui.format_filter = "all".into();
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("dd-opt-fmt-mp4")
                                    .small()
                                    .when(
                                        app.vault_ui.format_filter == "mp4",
                                        ButtonVariants::primary,
                                    )
                                    .when(app.vault_ui.format_filter != "mp4", |b| b.outline())
                                    .label(".mp4")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.vault_ui.format_filter = "mp4".into();
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("dd-opt-fmt-mp3")
                                    .small()
                                    .when(
                                        app.vault_ui.format_filter == "mp3",
                                        ButtonVariants::primary,
                                    )
                                    .when(app.vault_ui.format_filter != "mp3", |b| b.outline())
                                    .label(".mp3")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.vault_ui.format_filter = "mp3".into();
                                        this.vault_ui.open_dropdown = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                }),
        )
        // Task 4d: 3 EQUAL-WIDTH COLUMNS (Folders | Assets | Playable Preview)
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_4()
                // Column 1: Vault Folder Cards
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .px_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_bold()
                                        .text_color(muted)
                                        .child(format!(
                                            "{} ({})",
                                            tr(lang, "vault.col_folders"),
                                            snap.vaults.len()
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_semibold()
                                        .text_color(indigo())
                                        .child(format_bytes(snap.total_size_bytes)),
                                ),
                        )
                        .child(
                            v_flex()
                                .id("vault-card-all")
                                .w_full()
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
                                .child(
                                    div()
                                        .text_sm()
                                        .font_bold()
                                        .child(tr(lang, "vault.all_folders")),
                                )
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
                                .w_full()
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
                                        .gap_2()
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
                                        .child(format!(
                                            "{} items · {full_win_path}",
                                            vault.asset_count
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            Button::new(format!("copy-vault-{vid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::Copy)
                                                .label(tr(lang, "btn.copy_path"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                copy_path.clone(),
                                                            ),
                                                        );
                                                        this.toast_success(
                                                            format!("Path copied: {copy_path}"),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        )
                                        .child(
                                            Button::new(format!("scan-vault-{vid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::RefreshCw)
                                                .label(tr(lang, "btn.scan"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        let cat = this
                                                            .snapshot
                                                            .categories
                                                            .first()
                                                            .map(|c| c.id);
                                                        match this
                                                            .backend
                                                            .scan_vault_folder(vid, cat)
                                                        {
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
                                                            Err(err) => {
                                                                this.toast_error(err, window, cx);
                                                            }
                                                        }
                                                    },
                                                )),
                                        )
                                        .child(
                                            Button::new(format!("edit-vault-{vid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::Settings2)
                                                .label(tr(lang, "btn.edit"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.open_edit_vault_modal(
                                                            v_edit.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        )
                                        // Task 2: Hide Delete button completely when session_delete_enabled is false
                                        .when(can_delete, |row| {
                                            row.child(
                                                h_flex()
                                                    .id(format!("del-vault-{vid}"))
                                                    .items_center()
                                                    .gap_1()
                                                    .px_2p5()
                                                    .py_1()
                                                    .rounded_full()
                                                    .bg(red_danger())
                                                    .hover(|s| s.bg(red_danger_hover()))
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(gpui_kit::white())
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.active_modal = Some(
                                                                ActiveModal::ConfirmDeleteVault {
                                                                    vault_id: v_del.id,
                                                                    name: v_del.name.clone(),
                                                                    folder_path: v_del
                                                                        .folder_path
                                                                        .clone(),
                                                                    also_delete_disk: false,
                                                                },
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child(
                                                        Icon::new(IconName::Delete)
                                                            .small()
                                                            .text_color(gpui_kit::white()),
                                                    )
                                                    .child(tr(lang, "btn.delete")),
                                            )
                                        }),
                                )
                        })),
                )
                // Column 2: Individual Asset Cards
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        .child(
                            h_flex().justify_between().items_center().px_1().child(
                                div()
                                    .text_xs()
                                    .font_bold()
                                    .text_color(muted)
                                    .child(format!(
                                        "{} ({})",
                                        tr(lang, "vault.col_assets"),
                                        filtered_assets.len()
                                    )),
                            ),
                        )
                        .when(filtered_assets.is_empty(), |el| {
                            el.child(
                                div()
                                    .w_full()
                                    .p_4()
                                    .rounded_xl()
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.secondary)
                                    .text_xs()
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
                            let is_active = app.preview.asset.as_ref().is_some_and(|p| p.id == aid);

                            v_flex()
                                .id(format!("asset-card-{aid}"))
                                .w_full()
                                .p_3()
                                .gap_2()
                                .rounded_xl()
                                .border_1()
                                .border_color(if is_active { indigo() } else { theme.border })
                                .bg(if is_active {
                                    indigo_soft(dark)
                                } else {
                                    theme.secondary
                                })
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
                                                            "{} · {} · {} · {}",
                                                            asset.vault_name,
                                                            asset.file_name,
                                                            format_duration(asset.duration_secs),
                                                            format_bytes(asset.size_bytes),
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(muted)
                                                        .truncate()
                                                        .child(format!(
                                                            "{}: {}",
                                                            tr(lang, "vault.created_at"),
                                                            asset.created_at
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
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
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            Button::new(format!("play-asset-{aid}"))
                                                .primary()
                                                .small()
                                                .icon(IconName::Play)
                                                .label(tr(lang, "btn.watch"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.select_and_play_asset(
                                                            asset_for_preview.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        )
                                        .child(
                                            Button::new(format!("edit-asset-{aid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::Settings2)
                                                .label(tr(lang, "btn.rename_edit"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.open_edit_asset_modal(
                                                            asset_for_edit.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        )
                                        .child(
                                            Button::new(format!("copy-asset-path-{aid}"))
                                                .outline()
                                                .small()
                                                .icon(IconName::Copy)
                                                .label(tr(lang, "btn.copy_path"))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                copy_asset_path.clone(),
                                                            ),
                                                        );
                                                        this.toast_success(
                                                            "File path copied to clipboard.",
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        )
                                        // Task 2: Hide Delete button completely when session_delete_enabled is false
                                        .when(can_delete, |row| {
                                            row.child(
                                                h_flex()
                                                    .id(format!("del-asset-{aid}"))
                                                    .items_center()
                                                    .gap_1()
                                                    .px_2p5()
                                                    .py_1()
                                                    .rounded_full()
                                                    .bg(red_danger())
                                                    .hover(|s| s.bg(red_danger_hover()))
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(gpui_kit::white())
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.active_modal = Some(
                                                                ActiveModal::ConfirmDeleteAsset {
                                                                    asset_id: aid,
                                                                    title: asset_title.clone(),
                                                                    file_name: asset_file.clone(),
                                                                },
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child(
                                                        Icon::new(IconName::Delete)
                                                            .small()
                                                            .text_color(gpui_kit::white()),
                                                    )
                                                    .child(tr(lang, "btn.delete")),
                                            )
                                        }),
                                )
                        })),
                )
                // Column 3: Playable Preview Column (equal width!)
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        .child(
                            h_flex().justify_between().items_center().px_1().child(
                                div()
                                    .text_xs()
                                    .font_bold()
                                    .text_color(muted)
                                    .child(tr(lang, "vault.col_preview")),
                            ),
                        )
                        .child(render_preview_panel(app, cx)),
                ),
        )
}
