//! Texts of the v2 screens in the chosen language.

use crate::UiText;
use crate::i18n::{Lang, tr};

macro_rules! ui_texts {
    ($($field:ident: $key:literal,)*) => {
        /// Every translation key a field of `UiText` is filled from.
        pub const UI_TEXT_KEYS: &[&str] = &[$($key),*];

        /// Fills the texts shown by the screens.
        #[must_use]
        pub(super) fn ui_text(lang: Lang) -> UiText {
            UiText {
                $($field: tr(lang, $key).into(),)*
            }
        }
    };
}

ui_texts! {
    back: "mobile.back",
    tab_download: "mobile.tab_download",
    tab_edit: "mobile.tab_edit",
    tab_split: "mobile.tab_split",
    download_sources: "mobile.download_sources",
    cancel: "btn.cancel",
    close: "btn.close",
    create: "mobile.create",
    save: "mobile.save",
    delete: "mobile.delete",
    name: "mobile.name",
    new_playlist: "mobile.new_playlist",
    new_category: "mobile.new_category",
    inside_selected: "mobile.inside_selected",
    playlist_hint: "mobile.playlist_hint",
    category_hint: "mobile.category_hint",
    name_hint: "mobile.name_hint",
    rename_move: "mobile.rename_move",
    playlist: "mobile.playlist",
    category: "mobile.category",
    delete_clip_title: "mobile.delete_clip_title",
    delete_clip_body: "mobile.delete_clip_body",
    delete_playlist_title: "mobile.delete_playlist_title",
    delete_playlist_body: "mobile.delete_playlist_body",
    manage_title: "mobile.manage_title",
    playlists: "mobile.playlists",
    categories: "mobile.categories",
    next_playlist: "mobile.next_playlist",
    next_category: "mobile.next_category",
    destination: "mobile.destination",
    move_all: "mobile.move_all",
    move_delete: "mobile.move_delete",
    cover_change: "mobile.cover_change",
    cover_remove: "mobile.cover_remove",
    cover_hint: "mobile.cover_hint",
}
