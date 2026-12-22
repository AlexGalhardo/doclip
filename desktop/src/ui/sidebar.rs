//! Collapsible sidebar. It never scrolls: rows shrink to the height of the window.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::i18n::tr;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::{PageId, accent_fg, indigo_soft};
use crate::ui::update::render_update_control;
use crate::ui::{DoClipApp, LogoutRequested};

const SIDEBAR_MAIN_ITEMS: &[(PageId, IconName)] = &[
    (PageId::Vault, IconName::FolderOpen),
    (PageId::Library, IconName::BookOpen),
    (PageId::YouTube, IconName::Play),
    (PageId::X, IconName::Globe),
    (PageId::Reddit, IconName::Inbox),
    (PageId::Instagram, IconName::Frame),
    (PageId::TikTok, IconName::GalleryVerticalEnd),
    (PageId::EditVideo, IconName::Settings2),
    (PageId::Split60, IconName::RotateCw),
    (PageId::History, IconName::RefreshCw),
    (PageId::Mcp, IconName::SquareTerminal),
];

/// Vertical sizes, in px, that make the whole sidebar fit the window height.
#[derive(Debug, Clone, Copy)]
struct SidebarFit {
    padding: f32,
    gap: f32,
    header_h: f32,
    row_h: f32,
    build_h: f32,
    logo: f32,
}

impl SidebarFit {
    /// `rows` counts the equal-height rows: navigation, update, settings, theme and account.
    fn new(height: f32, rem: f32, collapsed: bool, rows: usize) -> Self {
        let short = height < 700.0;
        let logo = if short { 28.0 } else { 32.0 };
        // Air under the logo only where the height can spare it.
        let header_space = if height >= 900.0 { 26.0 } else { 8.0 };
        let mut fit = Self {
            padding: if short { 4.0 } else { 8.0 },
            gap: 2.0,
            // Collapsed, the expand button sits under the logo.
            header_h: logo + header_space + if collapsed { 18.0 } else { 0.0 },
            row_h: 0.0,
            build_h: (rem * 0.75 * 1.35).ceil(),
            logo,
        };
        let natural = rem * 2.25;
        fit.row_h = natural
            .min((height - fit.total(rows)) / rows.max(1) as f32)
            .max(0.0)
            .floor();
        fit
    }

    /// Height of everything in the column: the rows plus header, spacer, divider, build label,
    /// the gaps between them and the vertical padding.
    fn total(self, rows: usize) -> f32 {
        let children = rows + 4;
        self.padding * 2.0
            + self.header_h
            + self.row_h * rows as f32
            + 1.0
            + self.build_h
            + self.gap * (children - 1) as f32
    }
}

#[allow(clippy::too_many_arguments)]
fn sidebar_row(
    id: impl Into<ElementId>,
    icon: IconName,
    label: Option<&'static str>,
    active: bool,
    fit: SidebarFit,
    dark: bool,
    foreground: Hsla,
) -> Stateful<Div> {
    h_flex()
        .id(id)
        .w_full()
        .h(px(fit.row_h))
        .flex_shrink_0()
        .items_center()
        .when(label.is_none(), |el| el.justify_center())
        .gap_2p5()
        .px_2p5()
        .rounded_sm()
        .cursor_pointer()
        .bg(if active {
            accent_fg(dark)
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(match (active, dark) {
            (true, true) => gpui_kit::black(),
            (true, false) => gpui_kit::white(),
            (false, _) => foreground,
        })
        .hover(move |s| {
            s.bg(if active {
                accent_fg(dark)
            } else {
                indigo_soft(dark)
            })
        })
        .child(Icon::new(icon))
        .when_some(label, |el, label| {
            el.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_medium()
                    .child(label),
            )
        })
}

fn logout_button(id: &'static str, cx: &mut Context<DoClipApp>) -> Button {
    Button::new(id)
        .outline()
        .xsmall()
        .icon(IconName::ArrowLeft)
        .on_click(cx.listener(|this, _, window, cx| {
            this.stop_video_player(window, cx);
            this.preview.clear();
            cx.emit(LogoutRequested);
        }))
}

pub(crate) fn render_sidebar(
    app: &DoClipApp,
    window: &Window,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let theme = cx.theme();
    let foreground = theme.foreground;
    let muted = theme.muted_foreground;
    let border = theme.border;
    let background = theme.background;
    let surface = theme.secondary;
    let dark = app.dark;
    let lang = app.lang;
    let collapsed = app.side_min;
    let active_page = app.active_page;

    let update_visible = app.update_control_visible();
    let account_visible = !collapsed || app.auth_enabled;
    let rows =
        SIDEBAR_MAIN_ITEMS.len() + 2 + usize::from(update_visible) + usize::from(account_visible);
    let fit = SidebarFit::new(
        f32::from(window.viewport_size().height),
        f32::from(window.rem_size()),
        collapsed,
        rows,
    );
    let label_of = |text: &'static str| (!collapsed).then_some(text);

    v_flex()
        .w(px(app.sidebar_width()))
        .h_full()
        .flex_shrink_0()
        .overflow_hidden()
        .border_r_1()
        .border_color(border)
        .bg(surface)
        .px_2()
        .py(px(fit.padding))
        .gap(px(fit.gap))
        .child(
            h_flex()
                .h(px(fit.header_h))
                .flex_shrink_0()
                .items_center()
                .px_1()
                .when(!collapsed, |el| el.justify_between())
                .when(collapsed, |el| el.justify_center().flex_col().gap_1())
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(
                            img(LOGO_ASSET_PATH)
                                .size(px(fit.logo))
                                .rounded_sm()
                                .object_fit(ObjectFit::Contain),
                        )
                        .when(!collapsed, |el| {
                            el.child(div().text_base().font_bold().child("DoClip"))
                        }),
                )
                .child(
                    Button::new("btn-toggle-sidebar")
                        .ghost()
                        .xsmall()
                        .icon(if collapsed {
                            IconName::ChevronRight
                        } else {
                            IconName::ChevronLeft
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_sidebar(cx);
                        })),
                ),
        )
        .children(SIDEBAR_MAIN_ITEMS.iter().map(|(page, icon)| {
            let page = *page;
            sidebar_row(
                format!("nav-{page:?}"),
                icon.clone(),
                label_of(page.label_for(lang)),
                active_page == page,
                fit,
                dark,
                foreground,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.navigate_to(page, window, cx);
            }))
        }))
        .child(div().flex_1().min_h_0())
        .when(update_visible, |sidebar| {
            sidebar.child(render_update_control(
                app,
                "side-update-cta",
                fit.row_h,
                collapsed,
                cx,
            ))
        })
        .child(div().h(px(1.)).w_full().flex_shrink_0().bg(border))
        .child(
            sidebar_row(
                "nav-footer-settings",
                IconName::Settings,
                label_of(tr(lang, "nav.settings")),
                active_page == PageId::Configuracoes,
                fit,
                dark,
                foreground,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.navigate_to(PageId::Configuracoes, window, cx);
            })),
        )
        .child(
            sidebar_row(
                "footer-theme-toggle",
                if dark { IconName::Sun } else { IconName::Moon },
                label_of(if dark {
                    tr(lang, "theme.light")
                } else {
                    tr(lang, "theme.dark")
                }),
                false,
                fit,
                dark,
                foreground,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.toggle_theme(window, cx);
            })),
        )
        .when(!collapsed, |sidebar| {
            sidebar.child(
                h_flex()
                    .h(px(fit.row_h))
                    .flex_shrink_0()
                    .px_2p5()
                    .rounded_md()
                    .bg(background)
                    .border_1()
                    .border_color(border)
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .flex_1()
                            .child(
                                Icon::new(IconName::CircleUser)
                                    .small()
                                    .text_color(accent_fg(dark)),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .text_xs()
                                    .font_semibold()
                                    .truncate()
                                    .child(app.session.username.clone()),
                            ),
                    )
                    .when(app.auth_enabled, |row| {
                        row.child(logout_button("side-logout", cx).label(tr(lang, "auth.logout")))
                    }),
            )
        })
        .when(collapsed && app.auth_enabled, |sidebar| {
            sidebar.child(
                h_flex()
                    .h(px(fit.row_h))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .child(logout_button("side-logout-min", cx)),
            )
        })
        .child(
            div()
                .h(px(fit.build_h))
                .flex_shrink_0()
                .text_center()
                .text_xs()
                .text_color(muted)
                .child(if collapsed {
                    format!("v{}", env!("CARGO_PKG_VERSION"))
                } else {
                    format!("Build {}", env!("CARGO_PKG_VERSION"))
                }),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // Not `super::*`, which would pull in GPUI's `test` attribute.
    use super::{SIDEBAR_MAIN_ITEMS, SidebarFit};
    use crate::domain::{DisplayProfile, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};

    /// Native title bar, subtracted when the minimum size applies to the whole window.
    const TITLE_BAR: f32 = 40.0;

    #[test]
    fn everything_fits_without_scrolling_on_any_window_and_zoom() {
        // Navigation + update + settings + theme + account, the fullest sidebar.
        let rows = SIDEBAR_MAIN_ITEMS.len() + 4;
        let windows = [
            (MIN_WINDOW_WIDTH as u32, MIN_WINDOW_HEIGHT as u32),
            (1366, 768),
            (1600, 900),
            (1920, 1080),
            (2560, 1080),
            (3440, 1440),
            (3840, 2160),
        ];
        for (width, screen_height) in windows {
            for height in [MIN_WINDOW_HEIGHT as u32, screen_height] {
                let profile = DisplayProfile::for_window(width, height, width, screen_height);
                for zoom in [80.0, 100.0, 120.0] {
                    let rem = profile.base_font_px * zoom / 100.0;
                    for collapsed in [false, true] {
                        let available = height as f32 - TITLE_BAR;
                        let fit = SidebarFit::new(available, rem, collapsed, rows);
                        let case = format!("{width}x{height} @{zoom}% collapsed={collapsed}");
                        assert!(fit.total(rows) <= available, "{case}: {fit:?}");
                        // Rows still hold the label text (`text_sm`).
                        assert!(fit.row_h >= rem * 0.875 * 1.15, "{case}: {fit:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn rows_keep_their_natural_height_on_tall_windows() {
        let fit = SidebarFit::new(1400.0, 16.0, false, 15);
        assert!((fit.row_h - 36.0).abs() < 0.001);
    }
}
