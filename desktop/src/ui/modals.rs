//! The dialogs: new and edit playlist, new and edit category, rename a clip and the confirmations.

use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{
    MAX_CATEGORIES, sanitize_category_name, sanitize_vault_folder_name, validate_asset_name,
    vault_depth,
};
use crate::i18n::{Lang, tr};
use crate::store::VaultDeleteMode;
use crate::ui::DoClipApp;
use crate::ui::common::category_title;
use crate::ui::components::{ButtonKind, Look, Tone};
use crate::ui::library::{clear_playlist_cover, pick_and_import_playlist_cover};

/// The open dialog and what was chosen in it.
#[derive(Clone)]
pub enum ActiveModal {
    NewPlaylist {
        parent_vault_id: Option<i64>,
    },
    EditPlaylist {
        vault_id: i64,
        move_to: Option<i64>,
    },
    NewCategory,
    EditCategory {
        category_id: i64,
        move_to: Option<i64>,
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
        /// The playlist the clips go to first. `None` removes them with the playlist.
        move_to: Option<i64>,
        also_delete_disk: bool,
    },
    ConfirmDeleteCategory {
        category_id: i64,
        /// The category the clips go to. `None` leaves them without one.
        move_to: Option<i64>,
    },
}

pub struct ModalInputs {
    pub asset_name_input: Entity<InputState>,
    pub vault_name_input: Entity<InputState>,
    pub vault_desc_input: Entity<InputState>,
    pub category_name_input: Entity<InputState>,
}

impl ModalInputs {
    pub fn new(window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let mut with_placeholder =
            |hint: &'static str| cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        Self {
            asset_name_input: with_placeholder("Name"),
            vault_name_input: with_placeholder("Name"),
            vault_desc_input: with_placeholder("Description"),
            category_name_input: with_placeholder("Name"),
        }
    }
}

/// What a refused change means, in the language of the screen. Other errors are shown as they come.
fn local_error(lang: Lang, error: &str) -> String {
    let key = if error.contains("already exists") {
        "ui.dlg.exists"
    } else if error.contains("Close any") {
        "ui.dlg.file_in_use"
    } else {
        return error.to_string();
    };
    tr(lang, key).to_string()
}

impl DoClipApp {
    fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.active_modal = None;
        cx.notify();
    }

    /// Shows the result of a change made from a dialog; a change that worked closes it.
    fn finish_dialog(
        &mut self,
        result: Result<String, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(done) => {
                self.active_modal = None;
                self.reload_snapshot();
                self.toast_success(done, window, cx);
            }
            Err(err) => self.toast_error(local_error(self.lang, &err), window, cx),
        }
        cx.notify();
    }

    pub(crate) fn open_edit_category(
        &mut self,
        category_id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(category) = self
            .snapshot
            .categories
            .iter()
            .find(|c| c.id == category_id)
        else {
            return;
        };
        let name = category.name.clone();
        self.modal_inputs
            .category_name_input
            .update(cx, |s, cx| s.set_value(name, window, cx));
        self.active_modal = Some(ActiveModal::EditCategory {
            category_id,
            move_to: None,
        });
        cx.notify();
    }

    /// Asks what to do with the clips before deleting a playlist; keeping them is offered first.
    pub(crate) fn ask_to_delete_playlist(&mut self, vault_id: i64, cx: &mut Context<Self>) {
        let has_clips = self.snapshot.assets.iter().any(|a| a.vault_id == vault_id);
        let move_to = self
            .snapshot
            .vaults
            .iter()
            .find(|v| has_clips && v.id != vault_id)
            .map(|v| v.id);
        self.active_modal = Some(ActiveModal::ConfirmDeleteVault {
            vault_id,
            move_to,
            also_delete_disk: false,
        });
        cx.notify();
    }

    fn move_playlist_clips(
        &mut self,
        vault_id: i64,
        target: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.halt_session_if(|a| a.vault_id == vault_id, cx);
        let moved = self
            .backend
            .move_all_assets_between_vaults(vault_id, target)
            .map(|n| tr(self.lang, "ui.msg.moved").replace("{n}", &n.to_string()));
        self.finish_dialog(moved, window, cx);
    }

    fn save_playlist(&mut self, vault_id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.modal_inputs.vault_name_input.read(cx).value();
        let description = self.modal_inputs.vault_desc_input.read(cx).value();
        self.halt_session_if(|a| a.vault_id == vault_id, cx);
        let saved = self
            .backend
            .update_vault(vault_id, &name, None, &description)
            .map(|()| tr(self.lang, "ui.msg.playlist_saved").to_string());
        self.finish_dialog(saved, window, cx);
    }

    fn create_playlist(
        &mut self,
        parent: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self.modal_inputs.vault_name_input.read(cx).value();
        let description = self.modal_inputs.vault_desc_input.read(cx).value();
        let Ok(leaf) = sanitize_vault_folder_name(&name) else {
            self.toast_warning(tr(self.lang, "ui.dlg.name_needed"), window, cx);
            return;
        };
        let created = self
            .backend
            .create_vault_in_parent(&name, parent, &description)
            .map(|_| tr(self.lang, "ui.msg.playlist_created").replace("{name}", &leaf));
        if created.is_ok()
            && let Some(parent_id) = parent
        {
            self.library_ui.expanded_parents.insert(parent_id);
        }
        self.finish_dialog(created, window, cx);
    }

    fn create_new_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.modal_inputs.category_name_input.read(cx).value();
        if sanitize_category_name(&raw).is_err() {
            self.toast_warning(tr(self.lang, "ui.dlg.category_needed"), window, cx);
            return;
        }
        let created = self.backend.create_category(&raw).map(|category| {
            tr(self.lang, "ui.msg.category_created")
                .replace("{name}", &category_title(&category.name))
        });
        self.finish_dialog(created, window, cx);
    }

    fn save_category(&mut self, category_id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.modal_inputs.category_name_input.read(cx).value();
        if sanitize_category_name(&raw).is_err() {
            self.toast_warning(tr(self.lang, "ui.dlg.category_needed"), window, cx);
            return;
        }
        let saved = self
            .backend
            .update_category(category_id, &raw)
            .map(|category| {
                tr(self.lang, "ui.msg.category_saved")
                    .replace("{name}", &category_title(&category.name))
            });
        self.finish_dialog(saved, window, cx);
    }

    fn move_category_clips(
        &mut self,
        category_id: i64,
        target: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let moved = self
            .backend
            .move_all_assets_between_categories(category_id, Some(target))
            .map(|n| tr(self.lang, "ui.msg.moved").replace("{n}", &n.to_string()));
        self.finish_dialog(moved, window, cx);
    }

    fn save_clip(&mut self, asset_id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ActiveModal::AssetEdit {
            selected_category_id,
            selected_vault_id,
            ..
        }) = self.active_modal
        else {
            return;
        };
        let name = self.modal_inputs.asset_name_input.read(cx).value();
        if validate_asset_name(&name).is_err() {
            self.toast_warning(tr(self.lang, "ui.form.name_hint"), window, cx);
            return;
        }
        self.halt_session_if(|a| a.id == asset_id, cx);
        let saved = self
            .backend
            .edit_asset_full(
                asset_id,
                &name,
                Some(&name),
                selected_category_id,
                Some(selected_vault_id),
            )
            .map(|()| tr(self.lang, "ui.msg.clip_saved").to_string());
        self.finish_dialog(saved, window, cx);
    }

    fn delete_clip(&mut self, asset_id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.halt_session_if(|a| a.id == asset_id, cx);
        match self.backend.delete_asset(asset_id) {
            Ok(()) => {
                if self
                    .preview
                    .asset
                    .as_ref()
                    .is_some_and(|p| p.id == asset_id)
                {
                    self.preview.clear();
                }
                let done = tr(self.lang, "ui.msg.clip_deleted").to_string();
                self.finish_dialog(Ok(done), window, cx);
            }
            Err(err) => {
                self.active_modal = None;
                self.finish_dialog(Err(err), window, cx);
            }
        }
    }

    fn delete_playlist(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ActiveModal::ConfirmDeleteVault {
            vault_id,
            move_to,
            also_delete_disk,
        }) = self.active_modal
        else {
            return;
        };
        let mode = if also_delete_disk {
            VaultDeleteMode::AlsoRemoveDiskFiles
        } else {
            VaultDeleteMode::DatabaseOnly
        };
        self.halt_session_if(|a| a.vault_id == vault_id, cx);
        let deleted = match move_to {
            Some(target) => self
                .backend
                .delete_vault_with_transfer(vault_id, Some(target), mode)
                .map(|n| {
                    tr(self.lang, "ui.msg.playlist_moved_deleted").replace("{n}", &n.to_string())
                }),
            None => self
                .backend
                .delete_vault(vault_id, mode)
                .map(|()| tr(self.lang, "ui.msg.playlist_deleted").to_string()),
        };
        self.finish_dialog(deleted, window, cx);
    }

    fn delete_chosen_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ActiveModal::ConfirmDeleteCategory {
            category_id,
            move_to,
        }) = self.active_modal
        else {
            return;
        };
        let deleted =
            self.backend
                .delete_category(category_id, move_to)
                .map(|n| match move_to {
                    Some(_) => tr(self.lang, "ui.msg.category_moved_deleted")
                        .replace("{n}", &n.to_string()),
                    None => tr(self.lang, "ui.msg.category_deleted").to_string(),
                });
        self.finish_dialog(deleted, window, cx);
    }
}

/// The frame of every dialog, with its close button.
fn framed(
    app: &DoClipApp,
    width: f32,
    title: impl Into<SharedString>,
    body: Div,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let close = look
        .icon_button("dialog-close", tr(app.lang, "btn.close"), LucideIcon::X)
        .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)));
    look.veil(look.dialog(width, title, close, body))
        .into_any_element()
}

fn footer(look: Look, lang: Lang, confirm: Button, cx: &mut Context<DoClipApp>) -> Div {
    h_flex()
        .w_full()
        .justify_end()
        .gap(look.px(10.0))
        .pt(look.px(8.0))
        .child(
            look.button(
                "dialog-cancel",
                ButtonKind::Quiet,
                None,
                tr(lang, "btn.cancel"),
            )
            .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
        )
        .child(confirm)
}

/// A part of a dialog, set apart by a line.
fn part(look: Look) -> Div {
    v_flex()
        .w_full()
        .pt(look.px(16.0))
        .gap(look.px(8.0))
        .border_t_1()
        .border_color(look.ui.line)
}

fn muted(look: Look, content: impl Into<SharedString>) -> Div {
    look.text(text::SUPPORT, look.ui.muted, content)
}

/// A select inside a dialog, choosing one of the playlists or categories.
#[allow(clippy::too_many_arguments)]
fn dialog_select(
    look: Look,
    id: &'static str,
    name: &'static str,
    empty: &'static str,
    options: Vec<(Option<i64>, SharedString)>,
    current: Option<i64>,
    pick: fn(&mut ActiveModal, Option<i64>),
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let view = cx.entity();
    let value = options
        .iter()
        .find(|(option, _)| *option == current)
        .map_or_else(|| SharedString::from(empty), |(_, label)| label.clone());
    look.select(id, name, value)
        .w_full()
        .dropdown_menu(move |menu, _, _| {
            options.iter().fold(
                menu.scrollable(true).max_h(look.px(320.0)),
                |menu, (option, label)| {
                    let option = *option;
                    menu.item(look.choice_item(
                        label.clone(),
                        option == current,
                        &view,
                        move |this: &mut DoClipApp, _, cx| {
                            if let Some(modal) = &mut this.active_modal {
                                pick(modal, option);
                                cx.notify();
                            }
                        },
                    ))
                },
            )
        })
        .into_any_element()
}

fn set_move_to(modal: &mut ActiveModal, target: Option<i64>) {
    match modal {
        ActiveModal::EditPlaylist { move_to, .. }
        | ActiveModal::EditCategory { move_to, .. }
        | ActiveModal::ConfirmDeleteVault { move_to, .. }
        | ActiveModal::ConfirmDeleteCategory { move_to, .. } => *move_to = target,
        _ => {}
    }
}

/// A radio-like line of a confirmation.
fn choice_row(look: Look, id: &'static str, label: &'static str, chosen: bool) -> Stateful<Div> {
    look.row(id, chosen)
        .gap(look.px(10.0))
        .px(look.px(14.0))
        .min_h(look.px(40.0))
        .child(
            gpui_kit::component::Icon::new(if chosen {
                LucideIcon::CircleDot
            } else {
                LucideIcon::Circle
            })
            .size(look.px(18.0))
            .text_color(if chosen {
                look.ui.accent
            } else {
                look.ui.muted
            }),
        )
        .child(look.text(text::SUPPORT, look.ui.text, label))
}

/// The line that says why deleting is not possible now.
fn locked_note(app: &DoClipApp) -> Option<Div> {
    (!app.session_delete_enabled).then(|| {
        app.look()
            .status_bar(Tone::Info, tr(app.lang, "ui.dlg.delete_locked"), None)
    })
}

/// "Delete playlist" or "Delete category" at the end of its edit dialog.
fn delete_part(app: &DoClipApp, title: &'static str, hint: &'static str, button: Button) -> Div {
    let look = app.look();
    part(look)
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .gap(look.px(16.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(look.text(text::BODY, look.ui.text, title).font_semibold())
                        .child(muted(look, hint)),
                )
                .child(button.disabled(!app.session_delete_enabled)),
        )
        .children(locked_note(app))
}

fn move_title(lang: Lang, count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        tr(lang, one).to_string()
    } else {
        tr(lang, many).replace("{n}", &count.to_string())
    }
}

fn new_playlist(app: &DoClipApp, parent: Option<i64>, cx: &mut Context<DoClipApp>) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let name = app.modal_inputs.vault_name_input.read(cx).value();
    let top_level: Vec<(Option<i64>, SharedString)> = app
        .snapshot
        .vaults
        .iter()
        .filter(|v| vault_depth(&v.name) == 1)
        .map(|v| (Some(v.id), v.name.clone().into()))
        .collect();
    let first_parent_id = top_level.first().and_then(|(id, _)| *id);
    let is_nested = parent.is_some();

    let mode_bar = h_flex()
        .w_full()
        .gap(look.px(8.0))
        .child(
            look.button(
                "new-vault-mode-artist",
                if is_nested {
                    ButtonKind::Secondary
                } else {
                    ButtonKind::Primary
                },
                None,
                tr(lang, "ui.dlg.kind_artist"),
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(ActiveModal::NewPlaylist { parent_vault_id }) = &mut this.active_modal {
                    *parent_vault_id = None;
                    cx.notify();
                }
            })),
        )
        .child(
            look.button(
                "new-vault-mode-playlist",
                if is_nested {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                },
                None,
                tr(lang, "ui.dlg.kind_playlist"),
            )
            .flex_1()
            .disabled(first_parent_id.is_none())
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(ActiveModal::NewPlaylist { parent_vault_id }) = &mut this.active_modal
                    && parent_vault_id.is_none()
                {
                    *parent_vault_id = first_parent_id;
                    cx.notify();
                }
            })),
        );

    let parents: Vec<(Option<i64>, SharedString)> =
        std::iter::once((None, tr(lang, "ui.dlg.top").into()))
            .chain(top_level)
            .collect();
    let select = dialog_select(
        look,
        "new-playlist-parent",
        tr(lang, "ui.dlg.parent"),
        "—",
        parents,
        parent,
        |modal, target| {
            if let ActiveModal::NewPlaylist { parent_vault_id } = modal {
                *parent_vault_id = target;
            }
        },
        cx,
    );
    let folder = sanitize_vault_folder_name(&name).ok().map(|leaf| {
        let mut path = app.backend.default_vault_root().to_path_buf();
        if let Some(parent) = parent.and_then(|id| app.snapshot.vaults.iter().find(|v| v.id == id))
        {
            path.extend(parent.name.split('/'));
        }
        path.push(leaf);
        tr(lang, "ui.dlg.folder_path").replace("{path}", &path.display().to_string())
    });
    let create = look
        .button(
            "dialog-confirm",
            ButtonKind::Primary,
            None,
            tr(
                lang,
                if is_nested {
                    "ui.dlg.create_playlist"
                } else {
                    "ui.dlg.create_artist"
                },
            ),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.create_playlist(parent, window, cx);
        }));

    let body = v_flex()
        .w_full()
        .gap(look.px(14.0))
        .child(mode_bar)
        .when(is_nested, |el| {
            el.child(look.field(tr(lang, "ui.dlg.parent"), select, None))
        })
        .child(look.field(
            tr(lang, "ui.form.name"),
            look.input(&app.modal_inputs.vault_name_input, None),
            Some(tr(lang, "ui.dlg.playlist_hint").into()),
        ))
        .children(folder.map(|folder| muted(look, folder)))
        .child(look.field(
            tr(lang, "ui.form.description"),
            look.input(&app.modal_inputs.vault_desc_input, None),
            None,
        ))
        .child(footer(look, lang, create, cx));
    framed(
        app,
        560.0,
        tr(
            lang,
            if is_nested {
                "ui.dlg.new_playlist"
            } else {
                "ui.dlg.new_artist"
            },
        ),
        body,
        cx,
    )
}

fn edit_playlist(
    app: &DoClipApp,
    vault_id: i64,
    move_to: Option<i64>,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let Some(vault) = app.snapshot.vaults.iter().find(|v| v.id == vault_id) else {
        return div().into_any_element();
    };
    let cover = Some(PathBuf::from(&vault.cover_image_path))
        .filter(|p| !vault.cover_image_path.is_empty() && Path::new(p).is_file());
    let has_cover = cover.is_some();

    let cover_column = v_flex()
        .flex_shrink_0()
        .items_center()
        .gap(look.px(8.0))
        .child(
            div()
                .size(look.px(148.0))
                .rounded(look.px(8.0))
                .overflow_hidden()
                .bg(look.ui.raised)
                .flex()
                .items_center()
                .justify_center()
                .map(|tile| match cover {
                    Some(path) => tile.child(img(path).size_full().object_fit(ObjectFit::Cover)),
                    None => tile.child(
                        gpui_kit::component::Icon::new(LucideIcon::Image)
                            .size(look.px(36.0))
                            .text_color(look.ui.muted),
                    ),
                }),
        )
        .child(
            look.button(
                "playlist-cover",
                ButtonKind::Secondary,
                Some(LucideIcon::Upload),
                tr(lang, "ui.dlg.change_cover"),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                pick_and_import_playlist_cover(this, vault_id, window, cx);
            })),
        )
        .when(has_cover, |column| {
            column.child(
                look.button(
                    "playlist-cover-remove",
                    ButtonKind::Quiet,
                    None,
                    tr(lang, "ui.dlg.cover_remove"),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    clear_playlist_cover(this, vault_id, window, cx);
                })),
            )
        });

    let fields = v_flex()
        .flex_1()
        .min_w_0()
        .gap(look.px(14.0))
        .child(look.field(
            tr(lang, "ui.form.name"),
            look.input(&app.modal_inputs.vault_name_input, None),
            Some(tr(lang, "ui.dlg.name_hint").into()),
        ))
        .child(look.field(
            tr(lang, "ui.form.description"),
            look.input(&app.modal_inputs.vault_desc_input, None),
            None,
        ));

    let count = app
        .snapshot
        .assets
        .iter()
        .filter(|a| a.vault_id == vault_id)
        .count();
    let others: Vec<(Option<i64>, SharedString)> = app
        .snapshot
        .vaults
        .iter()
        .filter(|v| v.id != vault_id)
        .map(|v| (Some(v.id), v.name.clone().into()))
        .collect();
    let moving = (count > 0 && !others.is_empty()).then(|| {
        let select = dialog_select(
            look,
            "playlist-move-to",
            tr(lang, "ui.dlg.target"),
            tr(lang, "ui.dlg.target"),
            others,
            move_to,
            set_move_to,
            cx,
        );
        let button = look
            .button(
                "playlist-move",
                ButtonKind::Secondary,
                Some(LucideIcon::ArrowRight),
                tr(lang, "ui.dlg.move"),
            )
            .disabled(move_to.is_none())
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(target) = move_to {
                    this.move_playlist_clips(vault_id, target, window, cx);
                }
            }));
        part(look)
            .child(
                look.text(
                    text::BODY,
                    look.ui.text,
                    move_title(lang, count, "ui.dlg.move_one", "ui.dlg.move_many"),
                )
                .font_semibold(),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(look.px(10.0))
                    .child(div().flex_1().min_w_0().child(select))
                    .child(button),
            )
    });

    let delete = look
        .button(
            "playlist-delete",
            ButtonKind::Danger,
            Some(LucideIcon::Trash),
            tr(lang, "ui.clip.delete_short"),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.ask_to_delete_playlist(vault_id, cx);
        }));
    let save = look
        .button(
            "dialog-confirm",
            ButtonKind::Primary,
            None,
            tr(lang, "ui.dlg.save"),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.save_playlist(vault_id, window, cx);
        }));

    let body = v_flex()
        .w_full()
        .gap(look.px(16.0))
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap(look.px(20.0))
                .child(cover_column)
                .child(fields),
        )
        .child(look.text(text::LABEL, look.ui.dim, tr(lang, "ui.dlg.cover_hint")))
        .children(moving)
        .child(delete_part(
            app,
            tr(lang, "ui.dlg.delete_playlist"),
            tr(lang, "ui.dlg.delete_hint"),
            delete,
        ))
        .child(footer(look, lang, save, cx));
    framed(app, 680.0, tr(lang, "ui.dlg.edit_playlist"), body, cx)
}

fn new_category(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let count = app.snapshot.categories.len();
    let title = tr(lang, "ui.dlg.new_category")
        .replace("{n}", &count.to_string())
        .replace("{max}", &MAX_CATEGORIES.to_string());
    let create = look
        .button(
            "dialog-confirm",
            ButtonKind::Primary,
            None,
            tr(lang, "ui.dlg.create_category"),
        )
        .disabled(count >= MAX_CATEGORIES)
        .on_click(cx.listener(|this, _, window, cx| this.create_new_category(window, cx)));
    let body = v_flex()
        .w_full()
        .gap(look.px(14.0))
        .child(look.field(
            tr(lang, "ui.form.name"),
            look.input(&app.modal_inputs.category_name_input, None),
            None,
        ))
        .child(footer(look, lang, create, cx));
    framed(app, 520.0, title, body, cx)
}

fn edit_category(
    app: &DoClipApp,
    category_id: i64,
    move_to: Option<i64>,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let count = app
        .snapshot
        .assets
        .iter()
        .filter(|a| a.category_id == Some(category_id))
        .count();
    let others: Vec<(Option<i64>, SharedString)> = app
        .snapshot
        .categories
        .iter()
        .filter(|c| c.id != category_id)
        .map(|c| (Some(c.id), category_title(&c.name).into()))
        .collect();
    let first_other = others.first().and_then(|(id, _)| *id);
    let moving = (count > 0 && !others.is_empty()).then(|| {
        let select = dialog_select(
            look,
            "category-move-to",
            tr(lang, "ui.dlg.cat_target"),
            tr(lang, "ui.dlg.cat_target"),
            others,
            move_to,
            set_move_to,
            cx,
        );
        let button = look
            .button(
                "category-move",
                ButtonKind::Secondary,
                Some(LucideIcon::ArrowRight),
                tr(lang, "ui.dlg.move"),
            )
            .disabled(move_to.is_none())
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(target) = move_to {
                    this.move_category_clips(category_id, target, window, cx);
                }
            }));
        part(look)
            .child(
                look.text(
                    text::BODY,
                    look.ui.text,
                    move_title(lang, count, "ui.dlg.cat_move_one", "ui.dlg.cat_move_many"),
                )
                .font_semibold(),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(look.px(10.0))
                    .child(div().flex_1().min_w_0().child(select))
                    .child(button),
            )
    });
    let delete = look
        .button(
            "category-delete",
            ButtonKind::Danger,
            Some(LucideIcon::Trash),
            tr(lang, "ui.clip.delete_short"),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.active_modal = Some(ActiveModal::ConfirmDeleteCategory {
                category_id,
                move_to: first_other,
            });
            cx.notify();
        }));
    let save = look
        .button(
            "dialog-confirm",
            ButtonKind::Primary,
            None,
            tr(lang, "ui.dlg.save"),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.save_category(category_id, window, cx);
        }));
    let body = v_flex()
        .w_full()
        .gap(look.px(16.0))
        .child(look.field(
            tr(lang, "ui.form.name"),
            look.input(&app.modal_inputs.category_name_input, None),
            None,
        ))
        .children(moving)
        .child(delete_part(
            app,
            tr(lang, "ui.dlg.delete_category"),
            tr(lang, "ui.dlg.cat_delete_hint"),
            delete,
        ))
        .child(footer(look, lang, save, cx));
    framed(app, 600.0, tr(lang, "ui.dlg.edit_category"), body, cx)
}

fn edit_clip(
    app: &DoClipApp,
    asset_id: i64,
    category_id: Option<i64>,
    vault_id: i64,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let playlists = app
        .snapshot
        .vaults
        .iter()
        .map(|v| (Some(v.id), v.name.clone().into()))
        .collect();
    let categories = app
        .snapshot
        .categories
        .iter()
        .map(|c| (Some(c.id), category_title(&c.name).into()))
        .collect();
    let playlist = dialog_select(
        look,
        "clip-playlist",
        tr(lang, "ui.form.playlist"),
        "—",
        playlists,
        Some(vault_id),
        |modal, target| {
            if let (
                ActiveModal::AssetEdit {
                    selected_vault_id, ..
                },
                Some(target),
            ) = (modal, target)
            {
                *selected_vault_id = target;
            }
        },
        cx,
    );
    let category = dialog_select(
        look,
        "clip-category",
        tr(lang, "ui.form.category"),
        tr(lang, "ui.form.no_category"),
        categories,
        category_id,
        |modal, target| {
            if let ActiveModal::AssetEdit {
                selected_category_id,
                ..
            } = modal
            {
                *selected_category_id = target;
            }
        },
        cx,
    );
    let save = look
        .button(
            "dialog-confirm",
            ButtonKind::Primary,
            None,
            tr(lang, "ui.dlg.save"),
        )
        .on_click(cx.listener(move |this, _, window, cx| this.save_clip(asset_id, window, cx)));
    let body = v_flex()
        .w_full()
        .gap(look.px(14.0))
        .child(look.field(
            tr(lang, "ui.form.name"),
            look.input(&app.modal_inputs.asset_name_input, None),
            Some(tr(lang, "ui.form.name_hint").into()),
        ))
        .child(look.field(tr(lang, "ui.form.playlist"), playlist, None))
        .child(look.field(tr(lang, "ui.form.category"), category, None))
        .child(footer(look, lang, save, cx));
    framed(app, 560.0, tr(lang, "ui.dlg.edit_clip"), body, cx)
}

fn confirm_delete_clip(
    app: &DoClipApp,
    asset_id: i64,
    title: &str,
    file_name: &str,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let delete = look
        .button(
            "dialog-confirm",
            ButtonKind::Danger,
            Some(LucideIcon::Trash),
            tr(lang, "ui.clip.delete"),
        )
        .on_click(cx.listener(move |this, _, window, cx| this.delete_clip(asset_id, window, cx)));
    let body = v_flex()
        .w_full()
        .gap(look.px(10.0))
        .child(look.text(
            text::BODY,
            look.ui.text,
            tr(lang, "ui.dlg.delete_clip_summary"),
        ))
        .child(muted(look, file_name.to_string()))
        .child(footer(look, lang, delete, cx));
    let heading = tr(lang, "ui.dlg.delete_clip_title").replace("{name}", title);
    framed(app, 520.0, heading, body, cx)
}

fn confirm_delete_playlist(
    app: &DoClipApp,
    vault_id: i64,
    move_to: Option<i64>,
    also_delete_disk: bool,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let Some(vault) = app.snapshot.vaults.iter().find(|v| v.id == vault_id) else {
        return div().into_any_element();
    };
    let title = tr(lang, "ui.dlg.playlist_title").replace("{name}", &vault.name);
    let prefix = format!("{}/", vault.name);
    let inside: Vec<&str> = app
        .snapshot
        .vaults
        .iter()
        .filter(|v| v.name.starts_with(&prefix))
        .map(|v| v.name.as_str())
        .collect();
    if !inside.is_empty() {
        let body = v_flex().w_full().gap(look.px(12.0)).child(look.status_bar(
            Tone::Warning,
            tr(lang, "ui.dlg.del_has_subfolders").replace("{names}", &inside.join(", ")),
            None,
        ));
        return framed(app, 560.0, title, body, cx);
    }

    let count = app
        .snapshot
        .assets
        .iter()
        .filter(|a| a.vault_id == vault_id)
        .count();
    let others: Vec<(Option<i64>, SharedString)> = app
        .snapshot
        .vaults
        .iter()
        .filter(|v| v.id != vault_id)
        .map(|v| (Some(v.id), v.name.clone().into()))
        .collect();
    let first_other = others.first().and_then(|(id, _)| *id);
    let target = move_to
        .and_then(|id| app.snapshot.vaults.iter().find(|v| v.id == id))
        .map(|v| v.name.clone());

    let clips = (count > 0).then(|| {
        let n = count.to_string();
        let summary = target.as_ref().map_or_else(
            || tr(lang, "ui.dlg.del_playlist_clips").replace("{n}", &n),
            |target| {
                tr(lang, "ui.dlg.del_playlist_move")
                    .replace("{n}", &n)
                    .replace("{target}", target)
            },
        );
        v_flex()
            .w_full()
            .gap(look.px(6.0))
            .child(
                look.text(text::BODY, look.ui.text, tr(lang, "ui.dlg.clips_legend"))
                    .font_semibold(),
            )
            .when_some(first_other, |choices, first| {
                choices
                    .child(
                        choice_row(
                            look,
                            "delete-move",
                            tr(lang, "ui.dlg.move_first"),
                            move_to.is_some(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(modal) = &mut this.active_modal {
                                set_move_to(modal, move_to.or(Some(first)));
                                cx.notify();
                            }
                        })),
                    )
                    .children(move_to.map(|_| {
                        dialog_select(
                            look,
                            "delete-move-to",
                            tr(lang, "ui.dlg.target"),
                            tr(lang, "ui.dlg.target"),
                            others,
                            move_to,
                            set_move_to,
                            cx,
                        )
                    }))
            })
            .child(
                choice_row(
                    look,
                    "delete-with",
                    tr(lang, "ui.dlg.with_playlist"),
                    move_to.is_none(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(modal) = &mut this.active_modal {
                        set_move_to(modal, None);
                        cx.notify();
                    }
                })),
            )
            .child(muted(look, summary))
    });

    let folder = look
        .checkbox("delete-folder", tr(lang, "ui.dlg.folder"), also_delete_disk)
        .on_click(cx.listener(|this, checked: &bool, _, cx| {
            if let Some(ActiveModal::ConfirmDeleteVault {
                also_delete_disk, ..
            }) = &mut this.active_modal
            {
                *also_delete_disk = *checked;
                cx.notify();
            }
        }));
    let disk = tr(
        lang,
        if also_delete_disk {
            "ui.dlg.del_disk_yes"
        } else {
            "ui.dlg.del_disk_no"
        },
    );
    let delete = look
        .button(
            "dialog-confirm",
            ButtonKind::Danger,
            Some(LucideIcon::Trash),
            tr(lang, "ui.dlg.delete_playlist"),
        )
        .disabled(!app.session_delete_enabled)
        .on_click(cx.listener(|this, _, window, cx| this.delete_playlist(window, cx)));

    let body = v_flex()
        .w_full()
        .gap(look.px(14.0))
        .children(clips)
        .child(part(look).child(folder).child(muted(look, disk)))
        .children(locked_note(app))
        .child(footer(look, lang, delete, cx));
    framed(app, 560.0, title, body, cx)
}

fn confirm_delete_category(
    app: &DoClipApp,
    category_id: i64,
    move_to: Option<i64>,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let Some(category) = app.snapshot.categories.iter().find(|c| c.id == category_id) else {
        return div().into_any_element();
    };
    let title =
        tr(lang, "ui.dlg.delete_category_title").replace("{name}", &category_title(&category.name));
    let count = app
        .snapshot
        .assets
        .iter()
        .filter(|a| a.category_id == Some(category_id))
        .count();
    let others: Vec<(Option<i64>, SharedString)> = app
        .snapshot
        .categories
        .iter()
        .filter(|c| c.id != category_id)
        .map(|c| (Some(c.id), category_title(&c.name).into()))
        .collect();
    let first_other = others.first().and_then(|(id, _)| *id);
    let target = move_to
        .and_then(|id| app.snapshot.categories.iter().find(|c| c.id == id))
        .map(|c| category_title(&c.name));

    let clips = (count > 0).then(|| {
        let n = count.to_string();
        let summary = target.as_ref().map_or_else(
            || tr(lang, "ui.dlg.del_category_uncategorize").replace("{n}", &n),
            |target| {
                tr(lang, "ui.dlg.del_category_move")
                    .replace("{n}", &n)
                    .replace("{target}", target)
            },
        );
        v_flex()
            .w_full()
            .gap(look.px(6.0))
            .when_some(first_other, |choices, first| {
                choices
                    .child(
                        choice_row(
                            look,
                            "delete-category-move",
                            tr(lang, "ui.dlg.move_category"),
                            move_to.is_some(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(modal) = &mut this.active_modal {
                                set_move_to(modal, move_to.or(Some(first)));
                                cx.notify();
                            }
                        })),
                    )
                    .children(move_to.map(|_| {
                        dialog_select(
                            look,
                            "delete-category-to",
                            tr(lang, "ui.dlg.cat_target"),
                            tr(lang, "ui.dlg.cat_target"),
                            others,
                            move_to,
                            set_move_to,
                            cx,
                        )
                    }))
            })
            .child(
                choice_row(
                    look,
                    "delete-category-none",
                    tr(lang, "ui.dlg.uncategorized"),
                    move_to.is_none(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(modal) = &mut this.active_modal {
                        set_move_to(modal, None);
                        cx.notify();
                    }
                })),
            )
            .child(muted(look, summary))
    });
    let delete = look
        .button(
            "dialog-confirm",
            ButtonKind::Danger,
            Some(LucideIcon::Trash),
            tr(lang, "ui.dlg.delete_category"),
        )
        .disabled(!app.session_delete_enabled)
        .on_click(cx.listener(|this, _, window, cx| this.delete_chosen_category(window, cx)));
    let body = v_flex()
        .w_full()
        .gap(look.px(14.0))
        .children(clips)
        .child(muted(look, tr(lang, "ui.dlg.del_no_files")))
        .children(locked_note(app))
        .child(footer(look, lang, delete, cx));
    framed(app, 560.0, title, body, cx)
}

pub fn render_active_modal(
    app: &DoClipApp,
    modal: &ActiveModal,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    match modal {
        ActiveModal::NewPlaylist { parent_vault_id } => new_playlist(app, *parent_vault_id, cx),
        ActiveModal::EditPlaylist { vault_id, move_to } => {
            edit_playlist(app, *vault_id, *move_to, cx)
        }
        ActiveModal::NewCategory => new_category(app, cx),
        ActiveModal::EditCategory {
            category_id,
            move_to,
        } => edit_category(app, *category_id, *move_to, cx),
        ActiveModal::AssetEdit {
            asset_id,
            selected_category_id,
            selected_vault_id,
        } => edit_clip(
            app,
            *asset_id,
            *selected_category_id,
            *selected_vault_id,
            cx,
        ),
        ActiveModal::ConfirmDeleteAsset {
            asset_id,
            title,
            file_name,
        } => confirm_delete_clip(app, *asset_id, title, file_name, cx),
        ActiveModal::ConfirmDeleteVault {
            vault_id,
            move_to,
            also_delete_disk,
        } => confirm_delete_playlist(app, *vault_id, *move_to, *also_delete_disk, cx),
        ActiveModal::ConfirmDeleteCategory {
            category_id,
            move_to,
        } => confirm_delete_category(app, *category_id, *move_to, cx),
    }
}

#[cfg(test)]
mod tests {
    use super::{local_error, move_title};
    use crate::i18n::Lang;

    #[test]
    fn a_refused_change_is_told_in_the_language_of_the_screen() {
        let exists = local_error(Lang::Pt, "Folder 'games' already exists.");
        assert!(
            !exists.is_empty() && !exists.contains("already"),
            "{exists}"
        );
        assert_eq!(local_error(Lang::Pt, "disk full"), "disk full");
    }

    #[test]
    fn one_clip_and_many_clips_are_worded_apart() {
        let one = move_title(Lang::En, 1, "ui.dlg.move_one", "ui.dlg.move_many");
        let many = move_title(Lang::En, 3, "ui.dlg.move_one", "ui.dlg.move_many");

        assert!(!one.contains("{n}") && many.contains('3'), "{one} / {many}");
    }
}
