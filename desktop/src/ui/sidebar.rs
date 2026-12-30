//! The sidebar: the pages, the theme and the user. It never scrolls.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::i18n::tr;
use crate::licenses::ECOSYSTEM_LINKS;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::PageId;
use crate::ui::components::Look;
use crate::ui::update::render_update_control;
use crate::ui::{DoClipApp, LogoutRequested};

const MAIN_ITEMS: [(PageId, LucideIcon); 6] = [
    (PageId::Library, LucideIcon::Library),
    (PageId::Download, LucideIcon::Download),
    (PageId::EditVideo, LucideIcon::Scissors),
    (PageId::Split60, LucideIcon::Timer),
    (PageId::Convert, LucideIcon::Repeat),
    (PageId::Transcribe, LucideIcon::Captions),
];
const FOOT_ITEMS: [(PageId, LucideIcon); 7] = [
    (PageId::History, LucideIcon::RotateCcwClock),
    (PageId::Learn, LucideIcon::GraduationCap),
    (PageId::Mcp, LucideIcon::Bot),
    (PageId::Changelog, LucideIcon::Info),
    (PageId::Licenses, LucideIcon::Scale),
    (PageId::ReportBug, LucideIcon::Bug),
    (PageId::Configuracoes, LucideIcon::Settings),
];

/// Heights in design units.
const HEADER_H: f32 = 56.0;
const ROW_H: f32 = 38.0;
/// The shortest row, in a window too short for all of them at `ROW_H`.
const MIN_ROW_H: f32 = 22.0;
const ROW_GAP: f32 = 2.0;
const DIVIDER_H: f32 = 6.0;
const UPDATE_H: f32 = 34.0;
const USER_H: f32 = 52.0;
/// Space between the blocks and under the last one.
const BLOCK_GAP: f32 = 6.0;

/// The pages, ecosystem links and the theme switch.
const ROWS: usize = MAIN_ITEMS.len() + ECOSYSTEM_LINKS.len() + FOOT_ITEMS.len() + 1;

/// Height of everything in the column but its rows.
const fn fixed_height(with_update: bool) -> f32 {
    // Header, main, ecosystem, spacer, foot and user, plus optional update button.
    let update = if with_update {
        UPDATE_H + BLOCK_GAP
    } else {
        0.0
    };
    // Three row groups (main, ecosystem, foot+theme), each with gaps between its own rows.
    HEADER_H + USER_H + DIVIDER_H + BLOCK_GAP * 5.0 + update + (ROWS - 3) as f32 * ROW_GAP
}

/// Height of a row in a window of `view_height`: they get shorter before the column overflows.
fn row_height(view_height: f32, with_update: bool) -> f32 {
    let share = (view_height - fixed_height(with_update)) / ROWS as f32;
    share.floor().clamp(MIN_ROW_H, ROW_H)
}

/// One line of the column: an icon and its label, which becomes a tooltip in the collapsed bar.
fn side_row(
    look: Look,
    id: impl Into<ElementId>,
    label: &'static str,
    icon: LucideIcon,
    active: bool,
    collapsed: bool,
    height: f32,
) -> Stateful<Div> {
    let ui = look.ui;
    let icon_size = (height - 12.0).clamp(16.0, 20.0);
    look.row(id, active)
        .h(look.px(height))
        .flex_shrink_0()
        .items_center()
        .gap(look.px(10.0))
        .aria_label(label)
        .when(collapsed, |row| {
            row.justify_center()
                .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
        })
        .when(!collapsed, |row| row.px(look.px(14.0)))
        .child(
            Icon::new(icon)
                .size(look.px(icon_size))
                .text_color(if active { ui.accent } else { ui.muted }),
        )
        .when(!collapsed, |row| {
            row.child(
                look.text(text::BODY, if active { ui.text } else { ui.muted }, label)
                    .flex_1()
                    .truncate()
                    .when(active, |t| t.font_semibold()),
            )
        })
}

fn ecosystem_row(
    look: Look,
    index: usize,
    label: &'static str,
    url: &'static str,
    collapsed: bool,
    height: f32,
) -> Stateful<Div> {
    side_row(
        look,
        ("eco", index),
        label,
        LucideIcon::ExternalLink,
        false,
        collapsed,
        height,
    )
    .on_click(move |_, _, cx| {
        cx.open_url(url);
    })
}

fn nav_row(
    app: &DoClipApp,
    look: Look,
    page: PageId,
    icon: LucideIcon,
    collapsed: bool,
    height: f32,
    cx: &mut Context<DoClipApp>,
) -> Stateful<Div> {
    side_row(
        look,
        ("nav", page as usize),
        page.label_for(app.lang),
        icon,
        app.active_page == page,
        collapsed,
        height,
    )
    .on_click(cx.listener(move |this, _, window, cx| {
        this.navigate_to(page, window, cx);
    }))
}

/// The initial of the user in a circle.
fn avatar(look: Look, username: &str) -> Div {
    let initial: String = username
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    div()
        .size(look.px(32.0))
        .flex_shrink_0()
        .rounded_full()
        .bg(look.ui.raised)
        .flex()
        .items_center()
        .justify_center()
        .child(look.text(text::BODY, look.ui.text, initial).font_semibold())
}

/// Switches between the light and the dark theme.
fn theme_row(
    app: &DoClipApp,
    look: Look,
    collapsed: bool,
    height: f32,
    cx: &mut Context<DoClipApp>,
) -> Stateful<Div> {
    let (key, icon) = if app.dark {
        ("theme.light", LucideIcon::Sun)
    } else {
        ("theme.dark", LucideIcon::Moon)
    };
    side_row(
        look,
        "side-theme",
        tr(app.lang, key),
        icon,
        false,
        collapsed,
        height,
    )
    .on_click(cx.listener(|this, _, window, cx| this.toggle_theme(window, cx)))
}

/// The user, the version and the way out.
fn user_block(app: &DoClipApp, collapsed: bool, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let username = app.session.username.clone();
    let logout = app.auth_enabled.then(|| {
        look.icon_button(
            "side-logout",
            tr(app.lang, "auth.logout"),
            LucideIcon::LogOut,
        )
        .w(look.px(36.0))
        .h(look.px(36.0))
        .on_click(cx.listener(|this, _, window, cx| {
            this.stop_video_player(window, cx);
            this.preview.clear();
            cx.emit(LogoutRequested);
        }))
    });

    h_flex()
        .h(look.px(USER_H))
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap(look.px(10.0))
        .border_t_1()
        .border_color(look.ui.line)
        .when(collapsed, |row| row.justify_center())
        .when(!collapsed, |row| {
            row.pl(look.px(8.0)).child(avatar(look, &username)).child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        look.text(text::BODY, look.ui.text, username)
                            .truncate()
                            .font_semibold(),
                    )
                    .child(
                        look.text(
                            text::LABEL,
                            look.ui.dim,
                            concat!("v", env!("CARGO_PKG_VERSION")),
                        )
                        .id("side-version")
                        .role(accesskit::Role::Label)
                        .aria_label(concat!("v", env!("CARGO_PKG_VERSION")))
                        .truncate(),
                    ),
            )
        })
        .children(logout)
}

pub(crate) fn render_sidebar(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> AnyElement {
    let look = app.look();
    let ui = look.ui;
    let lang = app.lang;
    let view = app.view();
    let collapsed = view.side_collapsed;
    // A window too narrow for the labels forces the collapsed bar, so there is nothing to toggle.
    let forced = collapsed && !app.side_min;
    let with_update = app.update_control_visible();
    let row_h = row_height(view.height, with_update);

    let main: Vec<_> = MAIN_ITEMS
        .iter()
        .map(|&(page, icon)| nav_row(app, look, page, icon, collapsed, row_h, cx))
        .collect();
    let ecosystem: Vec<_> = ECOSYSTEM_LINKS
        .iter()
        .enumerate()
        .map(|(index, link)| ecosystem_row(look, index, link.label, link.url, collapsed, row_h))
        .collect();
    let foot: Vec<_> = FOOT_ITEMS
        .iter()
        .map(|&(page, icon)| nav_row(app, look, page, icon, collapsed, row_h, cx))
        .collect();
    let theme = theme_row(app, look, collapsed, row_h, cx);
    let update = with_update.then(|| {
        render_update_control(
            app,
            "side-update-cta",
            f32::from(look.px(UPDATE_H)),
            collapsed,
            cx,
        )
    });
    let toggle = (!forced).then(|| {
        look.icon_button(
            "btn-toggle-sidebar",
            tr(
                lang,
                if collapsed {
                    "ui.sidebar.expand"
                } else {
                    "ui.sidebar.collapse"
                },
            ),
            if collapsed {
                LucideIcon::PanelLeftOpen
            } else {
                LucideIcon::PanelLeftClose
            },
        )
        .w(look.px(32.0))
        .h(look.px(32.0))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
    });

    let logo = img(LOGO_ASSET_PATH)
        .size(look.px(32.0))
        .object_fit(ObjectFit::Contain);
    let header = if collapsed {
        v_flex()
            .h(look.px(HEADER_H))
            .items_center()
            .justify_center()
            .gap(look.px(2.0))
            .child(logo)
            .children(toggle)
    } else {
        h_flex()
            .h(look.px(HEADER_H))
            .items_center()
            .gap(look.px(10.0))
            .px(look.px(8.0))
            .child(logo)
            .child(
                look.text(text::SECTION, ui.text, "DoClip")
                    .flex_1()
                    .font_bold(),
            )
            .children(toggle)
    };

    v_flex()
        .w(px(app.sidebar_width()))
        .h_full()
        .flex_shrink_0()
        .overflow_hidden()
        .border_r_1()
        .border_color(ui.line)
        .bg(ui.side)
        .px(look.px(12.0))
        .gap(look.px(BLOCK_GAP))
        .child(header.w_full().flex_shrink_0())
        .child(v_flex().w_full().gap(look.px(ROW_GAP)).children(main))
        .child(
            v_flex()
                .w_full()
                .border_t_1()
                .border_color(ui.line)
                .pt(look.px(DIVIDER_H))
                .gap(look.px(ROW_GAP))
                .children(ecosystem),
        )
        .child(div().flex_1().min_h_0())
        .child(
            v_flex()
                .w_full()
                .gap(look.px(ROW_GAP))
                .children(foot)
                .child(theme),
        )
        .children(update)
        .child(user_block(app, collapsed, cx))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // Not `super::*`, which would pull in GPUI's `test` attribute.
    use super::{ROW_GAP, ROW_H, ROWS, fixed_height, row_height};
    use crate::domain::{DisplayProfile, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};

    /// Native title bar, subtracted when the minimum size applies to the whole window.
    const TITLE_BAR: f32 = 40.0;

    #[test]
    fn rows_only_shrink_when_the_window_is_short() {
        let full = fixed_height(true) + ROWS as f32 * ROW_H;
        assert_eq!(row_height(full, true), ROW_H);
        assert!(row_height(full - ROW_GAP * ROWS as f32, true) < ROW_H);
    }

    #[test]
    fn everything_fits_without_scrolling_on_any_window_and_zoom() {
        let screens = [
            (1280, 720),
            (1366, 768),
            (1600, 900),
            (1920, 1080),
            (2560, 1080),
            (3440, 1440),
            (3840, 2160),
        ];
        for (screen_w, screen_h) in screens {
            for height in [MIN_WINDOW_HEIGHT as u32, screen_h] {
                let height = height - TITLE_BAR as u32;
                let profile =
                    DisplayProfile::for_window(MIN_WINDOW_WIDTH as u32, height, screen_w, screen_h);
                for zoom in [80, 100, 120] {
                    let view = profile.view(zoom, false);
                    let case = format!("{screen_w}x{screen_h}, window {height} @{zoom}%");
                    let used = fixed_height(true) + ROWS as f32 * row_height(view.height, true);
                    assert!(used <= view.height + 0.01, "{case}: {view:?}");
                }
            }
        }
    }
}
