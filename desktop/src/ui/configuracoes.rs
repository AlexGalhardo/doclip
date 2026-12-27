use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::domain::{AUTO_LOGOUT_OPTIONS, AccentColor};
use crate::i18n::{Lang, tr};
use crate::services::backend::reveal_in_explorer;
use crate::services::updater::{
    self, GITHUB_RELEASE_UPGRADE_ENABLED, GITHUB_REPO, UpdateCheckResult,
};
use crate::ui::DoClipApp;
use crate::ui::common::{
    amber_text, highlight, indigo, indigo_soft, red_soft, red_text, status_soft, status_text,
};
use crate::ui::update::{UpdatePhase, render_update_control};

pub fn render_configuracoes_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let dark = app.dark;
    let lang = app.lang;
    let card_bg = theme.secondary;
    let subtle_bg = theme.background;
    let border = theme.border;
    let muted = theme.muted_foreground;
    let session_delete_enabled = app.session_delete_enabled;
    let auto_upgrade = app.auto_upgrade;
    let auto_logout_mins = app.auto_logout_mins;
    let auto_logout_open = app.auto_logout_dropdown_open;
    let auto_logout_label = |mins: u32| -> &'static str {
        match mins {
            0 => tr(lang, "cfg.auto_logout_never"),
            5 => tr(lang, "cfg.auto_logout_5m"),
            15 => tr(lang, "cfg.auto_logout_15m"),
            30 => tr(lang, "cfg.auto_logout_30m"),
            _ => tr(lang, "cfg.auto_logout_60m"),
        }
    };
    let danger = theme.danger;
    let build_label = match updater::candidate_update_dirs().first() {
        Some(dir) => format!(
            "Build {} · Monitored folder: {}",
            crate::BUILD_DISPLAY,
            dir.display()
        ),
        None => format!("Build {}", crate::BUILD_DISPLAY),
    };
    let update_check = app.update_check.clone();
    let remote_update = app.remote_update.clone();
    // A local build has its own card below.
    let offers_release =
        remote_update.is_some() || !matches!(app.update_ui.phase, UpdatePhase::Idle);
    let update_control = offers_release
        .then(|| render_update_control(app, "cfg-apply-remote-update", 34.0, false, cx));
    let update_failure = match &app.update_ui.phase {
        UpdatePhase::Failed(err) => Some(err.clone()),
        _ => None,
    };
    let update_error = app.update_error.clone();

    let exports_path = app.backend.default_vault_root().to_path_buf();
    let exports_display = std::path::absolute(&exports_path)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| exports_path.display().to_string());

    let uploads_path = app.backend.uploads_dir();
    let uploads_display = std::path::absolute(&uploads_path)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| uploads_path.display().to_string());

    let db_path = app.backend.db_path().to_path_buf();
    let db_display = std::path::absolute(&db_path)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| db_path.display().to_string());

    let has_yt_dlp = app.tools.yt_dlp.is_some();
    let has_ffmpeg = app.tools.ffmpeg.is_some();

    let compact = app.display_profile.is_compact();

    v_flex()
        .w_full()
        .max_w(px(app.display_profile.content_max_w))
        .when(compact, |col| col.gap_3p5())
        .when(!compact, |col| col.gap_5())
        // Accent color of the player, Library highlights and badges
        .child(
            v_flex()
                .when(compact, |c| c.p_4().gap_2p5())
                .when(!compact, |c| c.p_5().gap_3())
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .child(tr(lang, "cfg.accent_title")),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(tr(lang, "cfg.accent_desc")),
                        ),
                )
                .child(h_flex().flex_wrap().gap_2().children(
                    AccentColor::ALL.into_iter().map(|option| {
                        let color = highlight(option, dark).color;
                        let active = app.accent == option;
                        h_flex()
                            .id(format!("cfg-accent-{}", option.code()))
                            .px_3()
                            .py_2()
                            .gap_2()
                            .items_center()
                            .rounded_md()
                            .bg(subtle_bg)
                            .border_1()
                            .border_color(if active { color } else { border })
                            .cursor_pointer()
                            .hover(move |s| s.border_color(color))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_accent(option, cx);
                            }))
                            .child(div().size(px(18.)).rounded_full().bg(color))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .child(tr(lang, option.label_key())),
                            )
                            .when(active, |row| {
                                row.child(
                                    div()
                                        .text_xs()
                                        .font_bold()
                                        .text_color(color)
                                        .child("✓"),
                                )
                            })
                    }),
                )),
        )
        // With accounts turned off there is no account to protect.
        .children(
            app.auth_enabled
                .then(|| crate::ui::two_factor::render_two_factor_card(app, cx)),
        )
        .child(crate::ui::error_reports::render_error_reports_card(
            app, cx,
        ))
        // 0. Language (i18n): English (default), Português, Español
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_base()
                                        .font_semibold()
                                        .child(tr(lang, "cfg.lang_title")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "cfg.lang_desc")),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .gap_2()
                                .children(Lang::all().iter().copied().map(|opt| {
                                    let active = app.lang == opt;
                                    let btn = Button::new(format!("cfg-lang-{}", opt.code()))
                                        .small()
                                        .label(opt.label())
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.set_language(opt, window, cx);
                                        }));
                                    if active { btn.primary() } else { btn.outline() }
                                })),
                        ),
                ),
        )
        // 0a. Auto Display Profile (background monitor detection)
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_base()
                                        .font_semibold()
                                        .child(tr(lang, "cfg.display_profile")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "cfg.display_profile_desc")),
                                ),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_sm()
                                .bg(subtle_bg)
                                .border_1()
                                .border_color(border)
                                .text_xs()
                                .font_semibold()
                                .child(format!(
                                    "{}×{} · {} · {:.1}px · sidebar {:.0}px",
                                    app.display_profile.width,
                                    app.display_profile.height,
                                    app.display_profile.tier.label(),
                                    app.display_profile.base_font_px,
                                    app.display_profile.sidebar_width(false, app.zoom_pct),
                                )),
                        ),
                ),
        )
        // 0b. Auto-logout inactivity timer dropdown (Nunca, 5m, 15m, 30m default, 1h)
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Icon::new(IconName::User)
                                                .small()
                                                .text_color(indigo()),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_semibold()
                                                .child(tr(lang, "cfg.auto_logout_title")),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "cfg.auto_logout_desc")),
                                ),
                        )
                        .child(
                            v_flex()
                                .min_w(px(210.))
                                .gap_1()
                                .child(
                                    h_flex()
                                        .id("cfg-auto-logout-trigger")
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .px_3()
                                        .py_2()
                                        .rounded_sm()
                                        .bg(subtle_bg)
                                        .border_1()
                                        .border_color(if auto_logout_open {
                                            indigo()
                                        } else {
                                            border
                                        })
                                        .text_sm()
                                        .font_medium()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.auto_logout_dropdown_open =
                                                !this.auto_logout_dropdown_open;
                                            cx.notify();
                                        }))
                                        .child(auto_logout_label(auto_logout_mins))
                                        .child(
                                            Icon::new(if auto_logout_open {
                                                IconName::ChevronUp
                                            } else {
                                                IconName::ChevronDown
                                            })
                                            .xsmall()
                                            .text_color(muted),
                                        ),
                                )
                                .when(auto_logout_open, |el| {
                                    el.child(
                                        v_flex()
                                            .w_full()
                                            .p_1()
                                            .rounded_sm()
                                            .bg(subtle_bg)
                                            .border_1()
                                            .border_color(border)
                                            .gap_0p5()
                                            .children(AUTO_LOGOUT_OPTIONS.iter().copied().map(
                                                |opt_mins| {
                                                    let selected = auto_logout_mins == opt_mins;
                                                    h_flex()
                                                        .id(format!(
                                                            "cfg-auto-logout-opt-{opt_mins}"
                                                        ))
                                                        .w_full()
                                                        .items_center()
                                                        .justify_between()
                                                        .px_2p5()
                                                        .py_1p5()
                                                        .rounded_md()
                                                        .text_xs()
                                                        .font_medium()
                                                        .cursor_pointer()
                                                        .when(selected, |row| {
                                                            row.bg(indigo_soft(dark))
                                                                .text_color(indigo())
                                                                .font_semibold()
                                                        })
                                                        .when(!selected, |row| {
                                                            row.hover(|s| s.bg(card_bg))
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.set_auto_logout_mins(
                                                                    opt_mins, window, cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(auto_logout_label(opt_mins))
                                                        .when(selected, |row| {
                                                            row.child(
                                                                Icon::new(IconName::Check)
                                                                    .xsmall()
                                                                    .text_color(indigo()),
                                                            )
                                                        })
                                                },
                                            )),
                                    )
                                }),
                        ),
                ),
        )
        // 1. Session Delete Guard (disabled by default — Patrimonio pattern)
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_4()
                .child(
                    h_flex()
                        .w_full()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Icon::new(if session_delete_enabled {
                                                IconName::CircleCheck
                                            } else {
                                                IconName::CircleX
                                            })
                                            .small()
                                            .text_color(if session_delete_enabled {
                                                red_text(dark)
                                            } else {
                                                status_text(app.accent, dark)
                                            }),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_semibold()
                                                .child(tr(lang, "cfg.delete_title")),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "cfg.delete_desc")),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .px_2p5()
                                .py_1()
                                .rounded_md()
                                .bg(if session_delete_enabled {
                                    red_soft(dark)
                                } else {
                                    status_soft(app.accent, dark)
                                })
                                .text_xs()
                                .font_semibold()
                                .text_color(if session_delete_enabled {
                                    red_text(dark)
                                } else {
                                    status_text(app.accent, dark)
                                })
                                .child(if session_delete_enabled {
                                    tr(lang, "cfg.delete_on")
                                } else {
                                    tr(lang, "cfg.delete_off")
                                }),
                        ),
                )
                .child(
                    h_flex().gap_3().child(
                        Button::new("cfg-toggle-session-delete")
                            .outline()
                            .icon(if session_delete_enabled {
                                IconName::CircleX
                            } else {
                                IconName::CircleCheck
                            })
                            .label(if session_delete_enabled {
                                tr(lang, "cfg.delete_btn_off")
                            } else {
                                tr(lang, "cfg.delete_btn_on")
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_session_delete(window, cx);
                            })),
                    ),
                ),
        )
        // 2. Auto-upgrade (Patrimonio pattern)
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_4()
                .child(
                    h_flex()
                        .w_full()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Icon::new(IconName::RefreshCw)
                                                .small()
                                                .text_color(indigo()),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_semibold()
                                                .child(tr(lang, "cfg.upgrade_title")),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(build_label),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .px_2p5()
                                .py_1()
                                .rounded_md()
                                .bg(if auto_upgrade {
                                    indigo_soft(dark)
                                } else {
                                    subtle_bg
                                })
                                .text_xs()
                                .font_semibold()
                                .text_color(if auto_upgrade { indigo() } else { muted })
                                .child(if auto_upgrade {
                                    "Auto-upgrade: ON"
                                } else {
                                    "Auto-upgrade: OFF"
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            Button::new("cfg-toggle-auto-upgrade")
                                .outline()
                                .icon(if auto_upgrade {
                                    IconName::CircleCheck
                                } else {
                                    IconName::CircleX
                                })
                                .label(if auto_upgrade {
                                    "Disable auto-upgrade"
                                } else {
                                    "Enable auto-upgrade"
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_auto_upgrade(window, cx);
                                })),
                        )
                        .child(
                            Button::new("cfg-check-updates")
                                .primary()
                                .icon(IconName::RefreshCw)
                                .label(tr(lang, "cfg.upgrade_check"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.check_for_updates(window, cx);
                                })),
                        ),
                )
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(subtle_bg)
                        .border_1()
                        .border_color(border)
                        .text_xs()
                        .text_color(muted)
                        .child(if GITHUB_RELEASE_UPGRADE_ENABLED {
                            format!(
                                "GitHub Releases ({GITHUB_REPO} · latest): Enabled — checks automatically on session start and every 1 hour"
                            )
                        } else {
                            format!("GitHub Releases ({GITHUB_REPO}): Disabled")
                        }),
                )
                .when_some(update_control, |card, control| {
                    let orange = Hsla::from(rgb(0xf97316));
                    let orange_bg = if dark {
                        Hsla::from(rgb(0x2c1404))
                    } else {
                        Hsla::from(rgb(0xfff7ed))
                    };
                    card.child(
                        h_flex()
                            .p_3()
                            .rounded_sm()
                            .bg(orange_bg)
                            .border_2()
                            .border_color(orange)
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        div().text_sm().font_bold().text_color(orange).child(
                                            match &remote_update {
                                                Some(remote) => format!(
                                                    "{}: {}",
                                                    tr(lang, "upd.available_title"),
                                                    remote.tag_name
                                                ),
                                                None => tr(lang, "upd.available_title").to_string(),
                                            },
                                        ),
                                    )
                                    .when_some(remote_update.as_ref(), |col, remote| {
                                        col.child(div().text_xs().text_color(muted).child(
                                            if remote.asset_name.is_empty() {
                                                remote.html_url.clone()
                                            } else {
                                                remote.asset_name.clone()
                                            },
                                        ))
                                    }),
                            )
                            .child(div().w(px(260.)).flex_shrink_0().child(control)),
                    )
                })
                .when_some(update_failure, |card, err| {
                    card.child(div().text_xs().text_color(danger).child(err))
                        .child(
                            h_flex().child(
                                Button::new("cfg-update-release-page")
                                    .outline()
                                    .small()
                                    .icon(IconName::ExternalLink)
                                    .label(tr(lang, "upd.release_page"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        if let Err(err) = updater::open_release_upgrade_url(
                                            crate::domain::GITHUB_LATEST_RELEASE_PAGE_URL,
                                        ) {
                                            this.toast_error(err, window, cx);
                                        }
                                    })),
                            ),
                        )
                })
                .when_some(update_error, |card, err| {
                    card.child(div().text_xs().text_color(danger).child(err))
                })
                .when_some(update_check, |card, result| match result {
                    UpdateCheckResult::Available(update) => {
                        let update_for_btn = update.clone();
                        card.child(
                            h_flex()
                                .p_3()
                                .rounded_sm()
                                .bg(indigo_soft(dark))
                                .border_1()
                                .border_color(indigo())
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .text_color(indigo())
                                                .child(format!(
                                                    "New local build available: Build {}",
                                                    update.build_display
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(update.file_name),
                                        ),
                                )
                                .child(
                                    Button::new("cfg-apply-update")
                                        .primary()
                                        .small()
                                        .icon(IconName::ArrowUp)
                                        .label("Update & Restart")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.apply_local_update(
                                                update_for_btn.clone(),
                                                window,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                    }
                    UpdateCheckResult::UpToDate {
                        current_display,
                        scanned_dir,
                    } => card.child(
                        div()
                            .text_xs()
                            .text_color(status_text(app.accent, dark))
                            .child(format!(
                                "Up to date (Build {current_display}). No newer build in {scanned_dir}."
                            )),
                    ),
                }),
        )
        // 3. Appearance, Fullscreen & Zoom
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_4()
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_base()
                                        .font_semibold()
                                        .child(tr(lang, "cfg.appearance")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!(
                                            "@{} · Build {}",
                                            app.session.username,
                                            crate::BUILD_DISPLAY
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("cfg-toggle-theme")
                                        .outline()
                                        .small()
                                        .icon(if dark { IconName::Sun } else { IconName::Moon })
                                        .label(if dark {
                                            tr(lang, "theme.light")
                                        } else {
                                            tr(lang, "theme.dark")
                                        })
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_theme(window, cx);
                                        })),
                                )
                                .child({
                                    let btn = Button::new("cfg-toggle-fullscreen")
                                        .small()
                                        .icon(IconName::Maximize)
                                        .label(if app.fullscreen {
                                            tr(lang, "cfg.fullscreen_on")
                                        } else {
                                            tr(lang, "cfg.fullscreen_off")
                                        })
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_fullscreen(window, cx);
                                        }));
                                    if app.fullscreen {
                                        btn.primary()
                                    } else {
                                        btn.outline()
                                    }
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(subtle_bg)
                        .border_1()
                        .border_color(border)
                        .child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .border_1()
                                .border_color(border)
                                .text_xs()
                                .font_semibold()
                                .child("F11"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(tr(lang, "cfg.fullscreen_shortcut")),
                        ),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .pt_3()
                        .border_t_1()
                        .border_color(border)
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .child(tr(lang, "cfg.zoom_title")),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .children(
                                    [
                                        (80_u16, "cfg-zoom-80", "-20% (80%)"),
                                        (100_u16, "cfg-zoom-100", "100%"),
                                        (120_u16, "cfg-zoom-120", "+20% (120%)"),
                                    ]
                                    .into_iter()
                                    .map(|(pct, id, label)| {
                                        let active = app.zoom_pct == pct;
                                        let btn = Button::new(id)
                                            .small()
                                            .label(label)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.set_zoom_pct(pct, window, cx);
                                            }));
                                        if active { btn.primary() } else { btn.outline() }
                                    }),
                                ),
                        ),
                ),
        )
        // 4. Default folders (exports/, uploads/) + Shared SQLite (shared/doclip.sqlite)
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(
                    div()
                        .text_base()
                        .font_semibold()
                        .child(tr(lang, "cfg.paths_title")),
                )
                .child(render_path_row(
                    "Vault Videos & Audio (exports/)",
                    exports_display,
                    exports_path,
                    "cfg-open-exports",
                    subtle_bg,
                    border,
                    muted,
                    lang,
                    cx,
                ))
                .child(render_path_row(
                    "Uploaded Files (uploads/)",
                    uploads_display,
                    uploads_path,
                    "cfg-open-uploads",
                    subtle_bg,
                    border,
                    muted,
                    lang,
                    cx,
                ))
                .child(render_path_row(
                    "Shared SQLite Database (shared/doclip.sqlite)",
                    db_display,
                    db_path,
                    "cfg-open-db",
                    subtle_bg,
                    border,
                    muted,
                    lang,
                    cx,
                )),
        )
        // 5. Media tools (yt-dlp / FFmpeg)
        .child(
            v_flex()
                .p_5()
                .rounded_md()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(
                    div()
                        .text_base()
                        .font_semibold()
                        .child(tr(lang, "cfg.tools_title")),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex()
                                .child(div().text_sm().font_medium().child("yt-dlp / youtube-dl"))
                                .child(div().text_xs().text_color(muted).child(
                                    app.tools
                                        .yt_dlp
                                        .as_ref()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| "Not found".into()),
                                )),
                        )
                        .child(if has_yt_dlp {
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(status_text(app.accent, dark))
                                .child("OK")
                                .into_any_element()
                        } else {
                            Button::new("cfg-install-ytdlp")
                                .primary()
                                .small()
                                .label(if app.installing_yt_dlp {
                                    "Downloading..."
                                } else {
                                    "Install yt-dlp"
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.install_yt_dlp(window, cx);
                                }))
                                .into_any_element()
                        }),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .pt_2()
                        .border_t_1()
                        .border_color(border)
                        .child(
                            v_flex()
                                .child(div().text_sm().font_medium().child("FFmpeg / FFprobe"))
                                .child(div().text_xs().text_color(muted).child(
                                    app.tools
                                        .ffmpeg
                                        .as_ref()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| "Not found".into()),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(if has_ffmpeg {
                                    status_text(app.accent, dark)
                                } else {
                                    amber_text(dark)
                                })
                                .child(if has_ffmpeg { "OK" } else { "Missing" }),
                        ),
                )
                // Reddit / Social Authentication Cookies (yt-dlp --cookies / --cookies-from-browser)
                .child(
                    v_flex()
                        .pt_3()
                        .border_t_1()
                        .border_color(border)
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .child(tr(lang, "reddit.auth_title")),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .text_xs()
                                .text_color(muted)
                                .child("1. Open reddit.com in Brave, Chrome, Edge, or Firefox and sign in to your account.")
                                .child("2. Install 'Get cookies.txt LOCALLY' and export your reddit.com cookies as cookies.txt.")
                                .child("3. Click 'Select cookies.txt' below (recommended on Windows — Brave/Chrome/Edge lock their live DB via DPAPI).")
                                .child("4. YouTube, X.com, Instagram, and TikTok always try anonymous download first so browser cookies never break them."),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("cfg-pick-cookies")
                                        .outline()
                                        .small()
                                        .icon(IconName::FolderOpen)
                                        .label(tr(lang, "reddit.pick_cookies"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.pick_cookies_file(window, cx);
                                        })),
                                )
                                .children(["firefox", "chrome", "edge", "brave"].into_iter().map(
                                    |b| {
                                        let active = app
                                            .tools
                                            .cookies_browser
                                            .as_deref()
                                            .is_some_and(|cur| cur == b);
                                        let btn = Button::new(format!("cfg-cookies-browser-{b}"))
                                            .small()
                                            .label(b)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.set_cookies_browser(b, window, cx);
                                            }));
                                        if active { btn.primary() } else { btn.outline() }
                                    },
                                ))
                                .when(
                                    app.tools.cookies_file.is_some()
                                        || app.tools.cookies_browser.is_some(),
                                    |row| {
                                        row.child(
                                            Button::new("cfg-clear-cookies")
                                                .ghost()
                                                .small()
                                                .label(tr(lang, "reddit.clear_cookies"))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.clear_cookies(window, cx);
                                                })),
                                        )
                                    },
                                ),
                        )
                        .when_some(app.tools.cookies_file.clone(), |el, path| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(status_text(app.accent, dark))
                                    .child(format!("Active cookies.txt: {}", path.display())),
                            )
                        }),
                ),
        )
}

#[allow(clippy::too_many_arguments)]
fn render_path_row(
    label: &str,
    path_display: String,
    path: std::path::PathBuf,
    btn_id: &'static str,
    subtle_bg: Hsla,
    border: Hsla,
    muted: Hsla,
    lang: Lang,
    cx: &mut Context<DoClipApp>,
) -> impl IntoElement {
    let copy_str = path_display.clone();
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(div().text_xs().font_semibold().child(label.to_string()))
                .child(
                    h_flex()
                        .gap_1p5()
                        .child(
                            Button::new(format!("{btn_id}-copy"))
                                .outline()
                                .small()
                                .icon(IconName::Copy)
                                .label(tr(lang, "btn.copy_path"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        copy_str.clone(),
                                    ));
                                    this.toast_success("Path copied to clipboard.", window, cx);
                                })),
                        )
                        .child(
                            Button::new(btn_id)
                                .outline()
                                .small()
                                .icon(IconName::ExternalLink)
                                .label(tr(lang, "btn.open_folder"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if let Err(err) = reveal_in_explorer(&path) {
                                        this.toast_error(err, window, cx);
                                    }
                                })),
                        ),
                ),
        )
        .child(
            div()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(subtle_bg)
                .border_1()
                .border_color(border)
                .text_xs()
                .text_color(muted)
                .child(path_display),
        )
}
