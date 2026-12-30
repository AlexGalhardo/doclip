//! The Settings screen: an index on the left and every setting as a row of its section.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{AUTO_LOGOUT_OPTIONS, AccentColor};
use crate::i18n::{Lang, tr};
use crate::services::backend::reveal_in_explorer;
use crate::services::updater::{self, GITHUB_RELEASE_UPGRADE_ENABLED, UpdateCheckResult};
use crate::ui::DoClipApp;
use crate::ui::common::highlight;
use crate::ui::components::{ButtonKind, Look, Tone};
use crate::ui::download::cookies_select;
use crate::ui::two_factor::render_two_factor_row;
use crate::ui::update::{UpdatePhase, render_update_control};

/// The sections, in the order of the index.
const SECTIONS: [(&str, LucideIcon); 4] = [
    ("cfg.appearance", LucideIcon::Palette),
    ("ui.cfg.account", LucideIcon::ShieldCheck),
    ("ui.cfg.folders", LucideIcon::FolderOpen),
    ("ui.cfg.updates", LucideIcon::Download),
];
/// Width of the index, and the least each column of sections takes.
const INDEX_W: f32 = 230.0;
const COLUMN_MIN_W: f32 = 520.0;
const ZOOM_CHOICES: [u16; 3] = [80, 100, 120];

/// Where the settings are scrolled to.
pub struct SettingsUi {
    section: usize,
    scroll: ScrollHandle,
    anchors: [ScrollAnchor; 4],
}

impl SettingsUi {
    #[must_use]
    pub fn new() -> Self {
        let scroll = ScrollHandle::new();
        let anchors = std::array::from_fn(|_| ScrollAnchor::for_handle(scroll.clone()));
        Self {
            section: 0,
            scroll,
            anchors,
        }
    }
}

impl Default for SettingsUi {
    fn default() -> Self {
        Self::new()
    }
}

fn auto_logout_label(lang: Lang, mins: u32) -> &'static str {
    match mins {
        0 => tr(lang, "cfg.auto_logout_never"),
        5 => tr(lang, "cfg.auto_logout_5m"),
        15 => tr(lang, "cfg.auto_logout_15m"),
        30 => tr(lang, "cfg.auto_logout_30m"),
        _ => tr(lang, "cfg.auto_logout_60m"),
    }
}

/// A setting: what it is on the left, how to change it on the right.
fn setting_row(
    look: Look,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    control: impl IntoElement,
) -> Div {
    h_flex()
        .w_full()
        .justify_between()
        .gap(look.px(16.0))
        .py(look.px(12.0))
        .border_t_1()
        .border_color(look.ui.line)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(look.text(text::BODY, look.ui.text, title).font_semibold())
                .child(look.text(text::SUPPORT, look.ui.muted, hint)),
        )
        .child(div().flex_shrink_0().child(control))
}

/// A `Select` of a fixed list of choices, each known by its position.
#[allow(clippy::too_many_arguments)]
fn setting_select(
    look: Look,
    id: &'static str,
    name: &'static str,
    choices: Vec<SharedString>,
    current: usize,
    pick: fn(&mut DoClipApp, usize, &mut Window, &mut Context<DoClipApp>),
    cx: &mut Context<DoClipApp>,
) -> Div {
    let view = cx.entity();
    let value = choices.get(current).cloned().unwrap_or_default();
    let select = look.select(id, name, value).w_full();
    div()
        .w(look.px(180.0))
        .child(
            select.dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                choices
                    .iter()
                    .enumerate()
                    .fold(menu, |menu, (index, label)| {
                        menu.item(look.choice_item(
                            label.clone(),
                            index == current,
                            &view,
                            move |this: &mut DoClipApp, window, cx| pick(this, index, window, cx),
                        ))
                    })
            }),
        )
}

fn accent_swatches(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let dark = app.dark;
    h_flex()
        .gap(look.px(10.0))
        .children(AccentColor::ALL.into_iter().map(|option| {
            let tone = highlight(option, dark);
            let active = app.accent == option;
            let name = tr(lang, option.label_key());
            div()
                .id(SharedString::from(format!("cfg-accent-{}", option.code())))
                .role(accesskit::Role::Button)
                .aria_label(name)
                .size(look.px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(tone.color)
                .border_2()
                .border_color(if active { look.ui.text } else { look.ui.line })
                .focus_visible(move |s| s.border_color(look.ui.text))
                .tab_index(0)
                .cursor_pointer()
                .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_accent(option, window, cx);
                }))
                .when(active, |swatch| {
                    swatch.child(
                        Icon::new(LucideIcon::Check)
                            .size(look.px(18.0))
                            .text_color(tone.foreground),
                    )
                })
        }))
}

fn appearance_rows(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Vec<Div> {
    let look = app.look();
    let lang = app.lang;
    let dark = app.dark;

    let view = cx.entity();
    let themes = [
        SharedString::from(tr(lang, "ui.cfg.dark")),
        SharedString::from(tr(lang, "ui.cfg.light")),
    ];
    let theme = look.segmented(
        "cfg-theme",
        &themes,
        usize::from(!dark),
        move |index, window, cx| {
            view.update(cx, |this, cx| {
                if this.dark != (index == 0) {
                    this.toggle_theme(window, cx);
                }
            });
        },
    );

    let zoom = setting_select(
        look,
        "cfg-zoom",
        tr(lang, "ui.cfg.text_size"),
        ZOOM_CHOICES.map(|pct| format!("{pct}%").into()).to_vec(),
        ZOOM_CHOICES
            .iter()
            .position(|&pct| pct == app.zoom_pct)
            .unwrap_or(1),
        |this, index, window, cx| this.set_zoom_pct(ZOOM_CHOICES[index], window, cx),
        cx,
    );
    let screen = format!(
        "{}×{}",
        app.display_profile.width, app.display_profile.height
    );

    let language = setting_select(
        look,
        "cfg-language",
        tr(lang, "cfg.lang_title"),
        Lang::all().iter().map(|l| l.label().into()).collect(),
        Lang::all()
            .iter()
            .position(|&l| l == lang)
            .unwrap_or_default(),
        |this, index, window, cx| this.set_language(Lang::all()[index], window, cx),
        cx,
    );

    let fullscreen = look
        .switch(
            "cfg-fullscreen",
            tr(lang, "ui.cfg.fullscreen"),
            app.fullscreen,
        )
        .on_click(cx.listener(|this, _, window, cx| this.toggle_fullscreen(window, cx)));

    vec![
        setting_row(
            look,
            tr(lang, "ui.cfg.theme"),
            tr(lang, "ui.cfg.theme_hint"),
            theme,
        ),
        setting_row(
            look,
            tr(lang, "cfg.accent_title"),
            tr(lang, "ui.cfg.accent_hint"),
            accent_swatches(app, cx),
        ),
        setting_row(
            look,
            tr(lang, "ui.cfg.text_size"),
            tr(lang, "ui.cfg.text_size_hint").replace("{screen}", &screen),
            zoom,
        ),
        setting_row(
            look,
            tr(lang, "cfg.lang_title"),
            tr(lang, "ui.cfg.lang_hint"),
            language,
        ),
        setting_row(
            look,
            tr(lang, "ui.cfg.fullscreen"),
            format!("{} (F11)", tr(lang, "ui.cfg.fullscreen_hint")),
            fullscreen,
        ),
    ]
}

fn account_rows(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Vec<Div> {
    let look = app.look();
    let lang = app.lang;

    let logout = setting_select(
        look,
        "cfg-auto-logout",
        tr(lang, "cfg.auto_logout_title"),
        AUTO_LOGOUT_OPTIONS
            .iter()
            .map(|&mins| auto_logout_label(lang, mins).into())
            .collect(),
        AUTO_LOGOUT_OPTIONS
            .iter()
            .position(|&mins| mins == app.auto_logout_mins)
            .unwrap_or_default(),
        |this, index, window, cx| {
            this.set_auto_logout_mins(AUTO_LOGOUT_OPTIONS[index], window, cx);
        },
        cx,
    );
    let deletion = look
        .switch(
            "cfg-toggle-session-delete",
            tr(lang, "ui.cfg.delete_title"),
            app.session_delete_enabled,
        )
        .on_click(cx.listener(|this, _, window, cx| this.toggle_session_delete(window, cx)));

    let mut rows = Vec::new();
    // With accounts turned off there is no account to protect.
    if app.auth_enabled {
        rows.push(
            div()
                .w_full()
                .py(look.px(12.0))
                .border_t_1()
                .border_color(look.ui.line)
                .child(render_two_factor_row(app, cx)),
        );
    }
    rows.push(setting_row(
        look,
        tr(lang, "cfg.auto_logout_title"),
        tr(lang, "cfg.auto_logout_desc"),
        logout,
    ));
    rows.push(setting_row(
        look,
        tr(lang, "ui.cfg.delete_title"),
        tr(lang, "ui.cfg.delete_hint"),
        deletion,
    ));
    rows
}

/// A folder or file of the library, with the ways to copy its path and to open it.
fn path_row(
    app: &DoClipApp,
    id: &'static str,
    title: &'static str,
    path: PathBuf,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let look = app.look();
    let lang = app.lang;
    let shown = std::path::absolute(&path).unwrap_or(path);
    let copied = shown.display().to_string();
    let display = copied.clone();
    let actions = h_flex()
        .gap(look.px(6.0))
        .child(
            look.icon_button(
                SharedString::from(format!("{id}-copy")),
                tr(lang, "ui.clip.copy_path"),
                LucideIcon::Copy,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                this.toast_success(tr(this.lang, "ui.clip.path_copied"), window, cx);
            })),
        )
        .child(
            look.button(id, ButtonKind::Secondary, None, tr(lang, "ui.cfg.open"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Err(err) = reveal_in_explorer(&shown) {
                        this.toast_error(err, window, cx);
                    }
                })),
        );
    setting_row(look, title, display, actions)
}

fn folder_rows(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Vec<Div> {
    let look = app.look();
    let lang = app.lang;
    let found = |ready: bool| {
        if ready {
            look.tag(Tone::Done, tr(lang, "ui.cfg.tool_ready"))
        } else {
            look.tag(Tone::Warning, tr(lang, "ui.cfg.tool_missing"))
        }
    };
    let tool_hint = |path: Option<&PathBuf>| {
        path.map_or_else(
            || tr(lang, "ui.cfg.tool_missing_hint").to_string(),
            |p| p.display().to_string(),
        )
    };

    let installing = app.installing_yt_dlp;
    let yt_dlp = if app.tools.yt_dlp.is_some() {
        found(true).into_any_element()
    } else {
        look.button(
            "cfg-install-ytdlp",
            ButtonKind::Secondary,
            None,
            tr(
                lang,
                if installing {
                    "ui.cfg.installing"
                } else {
                    "ui.cfg.install"
                },
            ),
        )
        .disabled(installing)
        .on_click(cx.listener(|this, _, window, cx| this.install_yt_dlp(window, cx)))
        .into_any_element()
    };

    let whisper_dir = app.whisper_data_dir();
    let whisper_path = crate::transcribe::discover_whisper_cli(Some(&whisper_dir));
    let installing_whisper = app.transcribe_ui.installing_whisper;
    let whisper_control = if whisper_path.is_some() {
        found(true).into_any_element()
    } else if crate::transcribe::can_auto_install_whisper_cli() {
        look.button(
            "cfg-install-whisper",
            ButtonKind::Secondary,
            None,
            tr(
                lang,
                if installing_whisper {
                    "ui.cfg.installing"
                } else {
                    "ui.cfg.install"
                },
            ),
        )
        .disabled(installing_whisper)
        .on_click(cx.listener(|this, _, window, cx| this.install_whisper_cli(window, cx)))
        .into_any_element()
    } else {
        found(false).into_any_element()
    };

    vec![
        path_row(
            app,
            "cfg-open-exports",
            tr(lang, "ui.cfg.clips_folder"),
            app.backend.default_vault_root().to_path_buf(),
            cx,
        ),
        path_row(
            app,
            "cfg-open-uploads",
            tr(lang, "ui.cfg.uploads_folder"),
            app.backend.uploads_dir(),
            cx,
        ),
        path_row(
            app,
            "cfg-open-db",
            tr(lang, "ui.cfg.library_file"),
            app.backend.db_path().to_path_buf(),
            cx,
        ),
        setting_row(look, "yt-dlp", tool_hint(app.tools.yt_dlp.as_ref()), yt_dlp),
        setting_row(
            look,
            "FFmpeg",
            tool_hint(app.tools.ffmpeg.as_ref()),
            found(app.tools.ffmpeg.is_some()),
        ),
        setting_row(
            look,
            "whisper-cli",
            tool_hint(whisper_path.as_ref()),
            whisper_control,
        ),
        setting_row(
            look,
            tr(lang, "ui.cookies.title"),
            tr(lang, "ui.cookies.help"),
            div()
                .w(look.px(180.0))
                .child(cookies_select(app, "cfg-cookies", cx)),
        ),
        h_flex().w_full().child(
            look.button(
                "cfg-check-tools",
                ButtonKind::Quiet,
                Some(LucideIcon::RefreshCw),
                tr(lang, "ui.cfg.check_again"),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.tools = this.backend.discover_tools();
                this.refresh_whisper_models();
                cx.notify();
            })),
        ),
    ]
}

fn update_rows(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Vec<Div> {
    let look = app.look();
    let lang = app.lang;

    let automatic = look
        .switch(
            "cfg-toggle-auto-upgrade",
            tr(lang, "ui.cfg.auto_upgrade"),
            app.auto_upgrade,
        )
        .on_click(cx.listener(|this, _, window, cx| this.toggle_auto_upgrade(window, cx)));
    let check = look
        .button(
            "cfg-check-updates",
            ButtonKind::Secondary,
            Some(LucideIcon::RefreshCw),
            tr(lang, "ui.cfg.check_updates"),
        )
        .disabled(app.checking_updates)
        .on_click(cx.listener(|this, _, window, cx| this.check_for_updates(window, cx)));
    let watched = updater::candidate_update_dirs().first().map_or_else(
        || format!("Build {}", crate::BUILD_DISPLAY),
        |dir| {
            tr(lang, "ui.cfg.watched_folder")
                .replace("{build}", crate::BUILD_DISPLAY)
                .replace("{path}", &dir.display().to_string())
        },
    );

    let mut rows = vec![
        setting_row(
            look,
            tr(lang, "ui.cfg.auto_upgrade"),
            tr(lang, "ui.cfg.auto_upgrade_hint"),
            automatic,
        ),
        setting_row(
            look,
            tr(lang, "ui.cfg.version").replace("{version}", crate::VERSION),
            watched,
            check,
        ),
    ];
    let note = |content: &'static str| {
        div()
            .w_full()
            .child(look.text(text::LABEL, look.ui.dim, content))
    };
    if !GITHUB_RELEASE_UPGRADE_ENABLED {
        rows.push(note(tr(lang, "ui.cfg.github_off")));
    }

    // A local build has its own message below.
    if app.remote_update.is_some() || !matches!(app.update_ui.phase, UpdatePhase::Idle) {
        let control = render_update_control(app, "cfg-apply-remote-update", 34.0, false, cx);
        let title = app.remote_update.as_ref().map_or_else(
            || tr(lang, "upd.available_title").to_string(),
            |remote| format!("{}: {}", tr(lang, "upd.available_title"), remote.tag_name),
        );
        rows.push(
            h_flex()
                .w_full()
                .gap(look.px(12.0))
                .child(look.status_bar(Tone::Warning, title, None).flex_1())
                .child(div().w(look.px(220.0)).flex_shrink_0().child(control)),
        );
    }
    if let UpdatePhase::Failed(err) = &app.update_ui.phase {
        let page = look
            .button(
                "cfg-update-release-page",
                ButtonKind::Secondary,
                Some(LucideIcon::ExternalLink),
                tr(lang, "upd.release_page"),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                if let Err(err) =
                    updater::open_release_upgrade_url(crate::domain::GITHUB_LATEST_RELEASE_PAGE_URL)
                {
                    this.toast_error(err, window, cx);
                }
            }));
        rows.push(
            div()
                .w_full()
                .child(look.status_bar(Tone::Error, err.clone(), Some(page))),
        );
    }
    if let Some(err) = app.update_error.clone() {
        rows.push(
            div()
                .w_full()
                .child(look.status_bar(Tone::Error, err, None)),
        );
    }
    match app.update_check.clone() {
        Some(UpdateCheckResult::Available(update)) => {
            let ready = tr(lang, "ui.cfg.new_build").replace("{build}", &update.build_display);
            let apply = look
                .button(
                    "cfg-apply-update",
                    ButtonKind::Primary,
                    Some(LucideIcon::ArrowUp),
                    tr(lang, "ui.cfg.update_restart"),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_local_update(update.clone(), window, cx);
                }));
            rows.push(
                div()
                    .w_full()
                    .child(look.status_bar(Tone::Info, ready, Some(apply))),
            );
        }
        Some(UpdateCheckResult::UpToDate { .. }) if app.remote_update.is_none() => {
            let message = tr(lang, "ui.msg.up_to_date").replace("{version}", crate::VERSION);
            rows.push(
                div()
                    .w_full()
                    .child(look.status_bar(Tone::Done, message, None)),
            );
        }
        _ => {}
    }
    rows
}

/// One section of the page, which the index scrolls to.
fn section(app: &DoClipApp, index: usize, rows: Vec<Div>) -> Stateful<Div> {
    let look = app.look();
    let title = tr(app.lang, SECTIONS[index].0);
    let signed_in = (index == 1).then(|| {
        look.text(
            text::SUPPORT,
            look.ui.muted,
            tr(app.lang, "ui.cfg.signed_in_as").replace("{name}", &app.session.username),
        )
    });
    div()
        .id(("cfg-section", index))
        .anchor_scroll(Some(app.settings_ui.anchors[index].clone()))
        .w_full()
        .child(
            look.panel().w_full().child(
                v_flex()
                    .w_full()
                    .p(look.px(20.0))
                    .gap(look.px(4.0))
                    .child(
                        look.text(text::SECTION, look.ui.text, title)
                            .font_bold()
                            .pb(look.px(6.0)),
                    )
                    .children(signed_in)
                    .children(rows),
            ),
        )
}

pub fn render_configuracoes_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;

    let index = SECTIONS.iter().enumerate().map(|(at, &(key, icon))| {
        let active = app.settings_ui.section == at;
        let ink = if active { look.ui.text } else { look.ui.muted };
        look.row(("cfg-index", at), active)
            .aria_label(tr(lang, key))
            .gap(look.px(12.0))
            .px(look.px(16.0))
            .h(look.px(44.0))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.settings_ui.section = at;
                this.settings_ui.anchors[at].scroll_to(window, cx);
                cx.notify();
            }))
            .child(Icon::new(icon).size(look.px(18.0)).text_color(if active {
                look.ui.accent
            } else {
                ink
            }))
            .child(
                look.text(text::SUPPORT, ink, tr(lang, key))
                    .when(active, |label| label.font_semibold()),
            )
    });
    let index = index.collect::<Vec<_>>();

    let appearance = section(app, 0, appearance_rows(app, cx));
    let account = section(app, 1, account_rows(app, cx));
    let folders = section(app, 2, folder_rows(app, cx));
    let updates = section(app, 3, update_rows(app, cx));
    // One column keeps the order of the index.
    let view = app.view();
    let room = view.width - view.side - view.pad * 2.0 - INDEX_W - 16.0;
    let two_columns = room >= COLUMN_MIN_W * 2.0 + 16.0;
    let column = || {
        v_flex()
            .flex_1()
            .min_w(look.px(COLUMN_MIN_W))
            .max_w(look.px(760.0))
            .gap(look.px(16.0))
    };

    h_flex()
        .size_full()
        .items_start()
        .gap(look.px(16.0))
        .child(
            v_flex()
                .w(look.px(INDEX_W))
                .flex_shrink_0()
                .gap(look.px(4.0))
                .children(index),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(
                    div()
                        .id("cfg-scroll")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&app.settings_ui.scroll)
                        .child(
                            h_flex()
                                .w_full()
                                .flex_wrap()
                                .items_start()
                                .gap(look.px(16.0))
                                .map(|page| {
                                    if two_columns {
                                        page.child(column().child(appearance).child(folders))
                                            .child(column().child(account).child(updates))
                                    } else {
                                        page.child(
                                            column()
                                                .child(appearance)
                                                .child(account)
                                                .child(folders)
                                                .child(updates),
                                        )
                                    }
                                }),
                        )
                        .child(app.mini_room()),
                )
                .vertical_scrollbar(&app.settings_ui.scroll),
        )
}
