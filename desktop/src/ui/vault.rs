use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{format_bytes, format_duration};
use crate::i18n::tr;
use crate::services::backend::reveal_in_explorer;
use crate::ui::DoClipApp;
use crate::ui::common::{accent_fg, indigo_soft};
use crate::ui::modals::ActiveModal;
use crate::ui::preview::render_preview_panel;

/// Active vertical dropdown menu on the Home (Vault) filter bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultDropdown {
    Folder,
    Category,
    Format,
}

pub struct VaultUiState {
    pub selected_vault_id: Option<i64>,
    pub selected_category_id: Option<i64>,
    pub format_filter: String,
    pub open_dropdown: Option<VaultDropdown>,
    pub search_input: Entity<InputState>,
    pub vault_name_input: Entity<InputState>,
    pub vault_desc_input: Entity<InputState>,
}

impl VaultUiState {
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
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

/// Home page — Option 3: Split Inspector (Linear/Finder layout):
/// - Top Command Filter Bar: asset-name-only Search + 3 Dropdowns (Folder, Category, Format)
/// - Left Pane: Compact Folder Tabs strip + inline folder actions + High-density scannable Asset Table
/// - Right Pane: Sticky YouTube-style Video/Audio Inspector + Inspector metadata & 2x2 action grid
/// - Delete buttons remain strictly hidden when `session_delete_enabled == false`.
pub fn render_vault_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let border_col = theme.border;
    let sec_bg = theme.secondary;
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
                let hay = format!("{} {}", a.title, a.file_name).to_lowercase();
                if !hay.contains(&query) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    let selected_vault = app
        .vault_ui
        .selected_vault_id
        .and_then(|vid| snap.vaults.iter().find(|v| v.id == vid))
        .cloned();

    let active_folder_label = selected_vault
        .as_ref()
        .map(|v| format!("Folder: {}", v.name))
        .unwrap_or_else(|| format!("Folder: {}", tr(lang, "vault.all_folders")));
    let active_cat_label = app
        .vault_ui
        .selected_category_id
        .and_then(|cid| snap.categories.iter().find(|c| c.id == cid))
        .map(|c| format!("Category: {}", c.name))
        .unwrap_or_else(|| format!("Category: {}", tr(lang, "vault.all_categories")));
    let active_fmt_label = match app.vault_ui.format_filter.as_str() {
        "mp4" => "Format: .mp4".to_string(),
        "mp3" => "Format: .mp3".to_string(),
        _ => format!("Format: {}", tr(lang, "vault.all_formats")),
    };
    let open_dd = app.vault_ui.open_dropdown;
    let active_asset = app.preview.asset.clone();
    let fg = theme.foreground;
    let active_row_bg = accent_fg(dark);
    let active_row_fg = if dark {
        gpui_kit::black()
    } else {
        gpui_kit::white()
    };
    let hover_row_bg = indigo_soft(dark);
    let view_for_folder = cx.entity();
    let view_for_cat = cx.entity();
    let view_for_fmt = cx.entity();

    let inv_bg = if dark {
        gpui_kit::white()
    } else {
        Hsla::from(rgb(0x1e293b))
    };
    let inv_fg = if dark {
        gpui_kit::black()
    } else {
        gpui_kit::white()
    };
    let inv_muted = if dark {
        Hsla::from(rgb(0x262626))
    } else {
        Hsla::from(rgb(0xe2e8f0))
    };

    let folder_all_active = app.vault_ui.selected_vault_id.is_none();
    let cat_all_active = app.vault_ui.selected_category_id.is_none();
    let fmt_all_active = app.vault_ui.format_filter == "all";
    let fmt_mp4_active = app.vault_ui.format_filter == "mp4";
    let fmt_mp3_active = app.vault_ui.format_filter == "mp3";

    v_flex()
        .w_full()
        .gap_4()
        // 1. Top Filter Command Bar (Search by asset name + 3 Web-Style Vertical Popover Dropdowns)
        .child(
            h_flex()
                .flex_wrap()
                .gap_2()
                .p_3()
                .items_center()
                .rounded_xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.secondary)
                .child(Input::new(&app.vault_ui.search_input).flex_1())
                // Vertical Folder Dropdown
                .child(
                    Popover::new("vault-dd-folder-popover")
                        .anchor(Anchor::TopLeft)
                        .open(open_dd == Some(VaultDropdown::Folder))
                        .on_open_change(move |open, _, cx| {
                            let next = (*open).then_some(VaultDropdown::Folder);
                            view_for_folder.update(cx, |this, cx| {
                                this.vault_ui.open_dropdown = next;
                                cx.notify();
                            });
                        })
                        .trigger(
                            Button::new("dd-folder")
                                .small()
                                .dropdown_caret(true)
                                .icon(IconName::FolderOpen)
                                .when(
                                    open_dd == Some(VaultDropdown::Folder)
                                        || app.vault_ui.selected_vault_id.is_some(),
                                    ButtonVariants::primary,
                                )
                                .when(
                                    open_dd != Some(VaultDropdown::Folder)
                                        && app.vault_ui.selected_vault_id.is_none(),
                                    |b| b.outline(),
                                )
                                .label(active_folder_label),
                        )
                        .p_1p5()
                        .w(px(280.))
                        .child(
                            v_flex()
                                .w_full()
                                .max_h(px(280.))
                                .overflow_y_scrollbar()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .id("dd-opt-folder-all")
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .bg(if folder_all_active {
                                            active_row_bg
                                        } else {
                                            gpui_kit::transparent_black()
                                        })
                                        .text_color(if folder_all_active {
                                            active_row_fg
                                        } else {
                                            fg
                                        })
                                        .hover(move |s| {
                                            s.bg(if folder_all_active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.vault_ui.selected_vault_id = None;
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .truncate()
                                                .child(format!(
                                                    "{} ({})",
                                                    tr(lang, "vault.all_folders"),
                                                    snap.assets.len()
                                                )),
                                        )
                                        .when(folder_all_active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        }),
                                )
                                .children(snap.vaults.iter().map(|v| {
                                    let vid = v.id;
                                    let active = app.vault_ui.selected_vault_id == Some(vid);
                                    h_flex()
                                        .id(format!("dd-opt-folder-{vid}"))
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
                                        .text_color(if active { active_row_fg } else { fg })
                                        .hover(move |s| {
                                            s.bg(if active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.vault_ui.selected_vault_id = Some(vid);
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_medium()
                                                .truncate()
                                                .child(format!(
                                                    "exports/{}/ ({})",
                                                    v.name, v.asset_count
                                                )),
                                        )
                                        .when(active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        })
                                })),
                        ),
                )
                // Vertical Category Dropdown
                .child(
                    Popover::new("vault-dd-category-popover")
                        .anchor(Anchor::TopLeft)
                        .open(open_dd == Some(VaultDropdown::Category))
                        .on_open_change(move |open, _, cx| {
                            let next = (*open).then_some(VaultDropdown::Category);
                            view_for_cat.update(cx, |this, cx| {
                                this.vault_ui.open_dropdown = next;
                                cx.notify();
                            });
                        })
                        .trigger(
                            Button::new("dd-category")
                                .small()
                                .dropdown_caret(true)
                                .when(
                                    open_dd == Some(VaultDropdown::Category)
                                        || app.vault_ui.selected_category_id.is_some(),
                                    ButtonVariants::primary,
                                )
                                .when(
                                    open_dd != Some(VaultDropdown::Category)
                                        && app.vault_ui.selected_category_id.is_none(),
                                    |b| b.outline(),
                                )
                                .label(active_cat_label),
                        )
                        .p_1p5()
                        .w(px(240.))
                        .child(
                            v_flex()
                                .w_full()
                                .max_h(px(280.))
                                .overflow_y_scrollbar()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .id("dd-opt-cat-all")
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .bg(if cat_all_active {
                                            active_row_bg
                                        } else {
                                            gpui_kit::transparent_black()
                                        })
                                        .text_color(if cat_all_active {
                                            active_row_fg
                                        } else {
                                            fg
                                        })
                                        .hover(move |s| {
                                            s.bg(if cat_all_active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.vault_ui.selected_category_id = None;
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .truncate()
                                                .child(tr(lang, "vault.all_categories")),
                                        )
                                        .when(cat_all_active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        }),
                                )
                                .children(snap.categories.iter().map(|cat| {
                                    let cid = cat.id;
                                    let active = app.vault_ui.selected_category_id == Some(cid);
                                    h_flex()
                                        .id(format!("dd-opt-cat-{cid}"))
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
                                        .text_color(if active { active_row_fg } else { fg })
                                        .hover(move |s| {
                                            s.bg(if active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.vault_ui.selected_category_id = Some(cid);
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .truncate()
                                                .child(cat.name.clone()),
                                        )
                                        .when(active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        })
                                })),
                        ),
                )
                // Vertical Format Dropdown
                .child(
                    Popover::new("vault-dd-format-popover")
                        .anchor(Anchor::TopLeft)
                        .open(open_dd == Some(VaultDropdown::Format))
                        .on_open_change(move |open, _, cx| {
                            let next = (*open).then_some(VaultDropdown::Format);
                            view_for_fmt.update(cx, |this, cx| {
                                this.vault_ui.open_dropdown = next;
                                cx.notify();
                            });
                        })
                        .trigger(
                            Button::new("dd-format")
                                .small()
                                .dropdown_caret(true)
                                .when(
                                    open_dd == Some(VaultDropdown::Format)
                                        || app.vault_ui.format_filter != "all",
                                    ButtonVariants::primary,
                                )
                                .when(
                                    open_dd != Some(VaultDropdown::Format)
                                        && app.vault_ui.format_filter == "all",
                                    |b| b.outline(),
                                )
                                .label(active_fmt_label),
                        )
                        .p_1p5()
                        .w(px(160.))
                        .child(
                            v_flex()
                                .w_full()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .id("dd-opt-fmt-all")
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .bg(if fmt_all_active {
                                            active_row_bg
                                        } else {
                                            gpui_kit::transparent_black()
                                        })
                                        .text_color(if fmt_all_active {
                                            active_row_fg
                                        } else {
                                            fg
                                        })
                                        .hover(move |s| {
                                            s.bg(if fmt_all_active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.vault_ui.format_filter = "all".into();
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .child(tr(lang, "vault.all_formats")),
                                        )
                                        .when(fmt_all_active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .id("dd-opt-fmt-mp4")
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .bg(if fmt_mp4_active {
                                            active_row_bg
                                        } else {
                                            gpui_kit::transparent_black()
                                        })
                                        .text_color(if fmt_mp4_active {
                                            active_row_fg
                                        } else {
                                            fg
                                        })
                                        .hover(move |s| {
                                            s.bg(if fmt_mp4_active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.vault_ui.format_filter = "mp4".into();
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(div().text_xs().font_semibold().child(".mp4"))
                                        .when(fmt_mp4_active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .id("dd-opt-fmt-mp3")
                                        .w_full()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .bg(if fmt_mp3_active {
                                            active_row_bg
                                        } else {
                                            gpui_kit::transparent_black()
                                        })
                                        .text_color(if fmt_mp3_active {
                                            active_row_fg
                                        } else {
                                            fg
                                        })
                                        .hover(move |s| {
                                            s.bg(if fmt_mp3_active {
                                                active_row_bg
                                            } else {
                                                hover_row_bg
                                            })
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.vault_ui.format_filter = "mp3".into();
                                            this.vault_ui.open_dropdown = None;
                                            cx.notify();
                                        }))
                                        .child(div().text_xs().font_semibold().child(".mp3"))
                                        .when(fmt_mp3_active, |row| {
                                            row.child(Icon::new(IconName::Check).xsmall())
                                        }),
                                ),
                        ),
                ),
        )
        // 2. Split Inspector Main Area (Left: Folder Tabs + Dense Table | Right: Sticky Inspector)
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_4()
                // LEFT PANE: Folder Tabs + Optional Selected Folder Action Strip + Dense Asset Table
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        // Compact Folder Tabs Strip
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    Button::new("tab-vault-all")
                                        .small()
                                        .when(
                                            app.vault_ui.selected_vault_id.is_none(),
                                            ButtonVariants::primary,
                                        )
                                        .when(app.vault_ui.selected_vault_id.is_some(), |b| {
                                            b.outline()
                                        })
                                        .label(format!(
                                            "{} ({}) · {}",
                                            tr(lang, "vault.all_folders"),
                                            snap.assets.len(),
                                            format_bytes(snap.total_size_bytes)
                                        ))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.vault_ui.selected_vault_id = None;
                                            cx.notify();
                                        })),
                                )
                                .children(snap.vaults.iter().map(|v| {
                                    let vid = v.id;
                                    let active = app.vault_ui.selected_vault_id == Some(vid);
                                    Button::new(format!("tab-vault-{vid}"))
                                        .small()
                                        .when(active, ButtonVariants::primary)
                                        .when(!active, |b| b.outline())
                                        .label(format!("{} ({})", v.name, v.asset_count))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.vault_ui.selected_vault_id = Some(vid);
                                            cx.notify();
                                        }))
                                })),
                        )
                        // Active Folder Inline Context Bar (Copy Path, Scan, Edit, Delete)
                        .when_some(selected_vault, |col, vault| {
                            let vid = vault.id;
                            let v_edit = vault.clone();
                            let v_del = vault.clone();
                            let full_win_path = std::path::absolute(Path::new(&vault.folder_path))
                                .unwrap_or_else(|_| Path::new(&vault.folder_path).to_path_buf())
                                .display()
                                .to_string();
                            let copy_path = full_win_path.clone();
                            col.child(
                                h_flex()
                                    .flex_wrap()
                                    .justify_between()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_2()
                                    .rounded_xl()
                                    .border_1()
                                    .border_color(border_col)
                                    .bg(sec_bg)
                                    .child(
                                        v_flex()
                                            .min_w_0()
                                            .flex_1()
                                            .child(div().text_xs().font_bold().child(format!(
                                                "{} · {} items · {}",
                                                vault.name,
                                                vault.asset_count,
                                                format_bytes(vault.size_bytes)
                                            )))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .truncate()
                                                    .child(full_win_path),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                Button::new("sel-vault-copy")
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
                                                Button::new("sel-vault-scan")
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
                                                                    this.toast_error(
                                                                        err, window, cx,
                                                                    );
                                                                }
                                                            }
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new("sel-vault-edit")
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
                                            .when(can_delete, |row| {
                                                row.child(
                                                    Button::new("sel-vault-del")
                                                        .outline()
                                                        .small()
                                                        .icon(IconName::Delete)
                                                        .label(tr(lang, "btn.delete"))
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
                                                        )),
                                                )
                                            }),
                                    ),
                            )
                        })
                        // Dense Asset List Table (Linear/Finder style)
                        .child(
                            v_flex()
                                .w_full()
                                .rounded_xl()
                                .border_1()
                                .border_color(theme.border)
                                .bg(theme.secondary)
                                .overflow_hidden()
                                // Table Header
                                .child(
                                    h_flex()
                                        .w_full()
                                        .px_3()
                                        .py_2()
                                        .gap_3()
                                        .border_b_1()
                                        .border_color(theme.border)
                                        .bg(theme.background)
                                        .text_xs()
                                        .font_bold()
                                        .text_color(muted)
                                        .child(div().flex_1().min_w_0().child(format!(
                                            "ASSET NAME ({})",
                                            filtered_assets.len()
                                        )))
                                        .child(div().w(px(110.)).child("FOLDER"))
                                        .child(div().w(px(110.)).child("CATEGORY"))
                                        .child(div().w(px(56.)).child("TIME"))
                                        .child(div().w(px(74.)).child("SIZE")),
                                )
                                .when(filtered_assets.is_empty(), |tbl| {
                                    tbl.child(
                                        div()
                                            .p_6()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(tr(lang, "vault.empty")),
                                    )
                                })
                                .children(filtered_assets.into_iter().map(|asset| {
                                    let aid = asset.id;
                                    let is_active =
                                        app.preview.asset.as_ref().is_some_and(|p| p.id == aid);
                                    let icon_glyph = if asset.format.eq_ignore_ascii_case("mp3") {
                                        "♪"
                                    } else {
                                        "▶"
                                    };
                                    let asset_for_play = asset.clone();

                                    h_flex()
                                        .id(format!("asset-row-{aid}"))
                                        .w_full()
                                        .px_3()
                                        .py_2p5()
                                        .gap_3()
                                        .items_center()
                                        .border_b_1()
                                        .border_color(theme.border)
                                        .cursor_pointer()
                                        .bg(if is_active { inv_bg } else { theme.secondary })
                                        .text_color(if is_active {
                                            inv_fg
                                        } else {
                                            theme.foreground
                                        })
                                        .hover(|s| {
                                            s.bg(if is_active { inv_bg } else { indigo_soft(dark) })
                                        })
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.select_and_play_asset(
                                                asset_for_play.clone(),
                                                window,
                                                cx,
                                            );
                                        }))
                                        .child(
                                            h_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_bold()
                                                        .child(icon_glyph),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .when(is_active, |d| d.font_bold())
                                                        .truncate()
                                                        .child(asset.file_name.clone()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .w(px(110.))
                                                .text_xs()
                                                .text_color(if is_active { inv_muted } else { muted })
                                                .truncate()
                                                .child(asset.vault_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .w(px(110.))
                                                .text_xs()
                                                .font_bold()
                                                .truncate()
                                                .child(asset.category_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .w(px(56.))
                                                .text_xs()
                                                .text_color(if is_active { inv_muted } else { muted })
                                                .child(format_duration(asset.duration_secs)),
                                        )
                                        .child(
                                            div()
                                                .w(px(74.))
                                                .text_xs()
                                                .font_semibold()
                                                .child(format_bytes(asset.size_bytes)),
                                        )
                                })),
                        ),
                )
                // RIGHT PANE: Sticky YouTube-style Inspector + Metadata & 2x2 Action Grid
                .child(
                    v_flex()
                        .w(px(460.))
                        .flex_shrink_0()
                        .gap_3()
                        .child(render_preview_panel(app, cx))
                        .when_some(active_asset, |insp, asset| {
                            let aid = asset.id;
                            let is_mp4 = !asset.format.eq_ignore_ascii_case("mp3");
                            let asset_edit = asset.clone();
                            let copy_path = asset.file_path.clone();
                            let reveal_path = PathBuf::from(&asset.file_path);
                            let del_title = asset.title.clone();
                            let del_file = asset.file_name.clone();
                            let extracting = app.preview.extracting_mp3;

                            insp.child(
                                v_flex()
                                    .p_4()
                                    .gap_3()
                                    .rounded_xl()
                                    .border_1()
                                    .border_color(border_col)
                                    .bg(sec_bg)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_bold()
                                            .text_color(muted)
                                            .child("INSPECTOR & ACTIONS"),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .text_xs()
                                            .child(div().truncate().child(format!(
                                                "Folder: exports/{}/{}",
                                                asset.vault_name,
                                                if is_mp4 { "video/" } else { "audio/" }
                                            )))
                                            .child(div().text_color(muted).child(format!(
                                                "Category: {} · {}: {}",
                                                asset.category_name,
                                                tr(lang, "vault.created_at"),
                                                asset.created_at
                                            )))
                                            .child(div().text_color(muted).child(format!(
                                                "Format: .{} · {} · {}{}",
                                                asset.format.to_uppercase(),
                                                format_duration(asset.duration_secs),
                                                format_bytes(asset.size_bytes),
                                                if asset.width > 0 && asset.height > 0 {
                                                    format!(" · {}×{}", asset.width, asset.height)
                                                } else {
                                                    String::new()
                                                }
                                            ))),
                                    )
                                    // Row 1 of 2x2 actions
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Button::new("insp-rename-move")
                                                    .primary()
                                                    .small()
                                                    .flex_1()
                                                    .icon(IconName::Settings2)
                                                    .label(tr(lang, "btn.rename_edit"))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.open_edit_asset_modal(
                                                                asset_edit.clone(),
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                            .when(is_mp4, |row| {
                                                row.child(
                                                    Button::new("insp-extract-mp3")
                                                        .outline()
                                                        .small()
                                                        .flex_1()
                                                        .icon(IconName::ArrowDown)
                                                        .label(if extracting {
                                                            "Extracting..."
                                                        } else {
                                                            tr(lang, "btn.extract_mp3")
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.extract_preview_audio_mp3(
                                                                    aid, window, cx,
                                                                );
                                                            },
                                                        )),
                                                )
                                            }),
                                    )
                                    // Row 2 of 2x2 actions
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Button::new("insp-copy-path")
                                                    .outline()
                                                    .small()
                                                    .flex_1()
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
                                                                "File path copied to clipboard.",
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new("insp-open-explorer")
                                                    .outline()
                                                    .small()
                                                    .flex_1()
                                                    .icon(IconName::FolderOpen)
                                                    .label(tr(lang, "btn.open_folder"))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            if let Err(err) =
                                                                reveal_in_explorer(&reveal_path)
                                                            {
                                                                this.toast_error(err, window, cx);
                                                            }
                                                        },
                                                    )),
                                            ),
                                    )
                                    .when(can_delete, |card| {
                                        card.child(
                                            Button::new("insp-delete-asset")
                                                .outline()
                                                .small()
                                                .w_full()
                                                .icon(IconName::Delete)
                                                .label(tr(lang, "btn.delete"))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.active_modal = Some(
                                                        ActiveModal::ConfirmDeleteAsset {
                                                            asset_id: aid,
                                                            title: del_title.clone(),
                                                            file_name: del_file.clone(),
                                                        },
                                                    );
                                                    cx.notify();
                                                })),
                                        )
                                    }),
                            )
                        }),
                ),
        )
}
