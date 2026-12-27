//! The Download screen: one page that tells the site from the link, reads it and saves it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::text;
use crate::domain::{
    DownloadFormat, MediaPlatform, format_duration, sanitize_filename, validate_asset_name,
    vault_media_subdir,
};
use crate::i18n::{Lang, tr};
use crate::media::RemoteProbe;
use crate::ui::DoClipApp;
use crate::ui::common::size_label;
use crate::ui::components::{ButtonKind, Look, Tone};
use crate::ui::library::kind_icon;
use crate::ui::preview::{Stepping, render_player};
use crate::ui::studio::{
    aside_width, asset_meta, asset_poster, category_select, page_width, playlist_select, poster,
};

/// How long the link must stay still before it is read.
const PROBE_DELAY: Duration = Duration::from_millis(500);
const RECENT_DOWNLOADS: usize = 12;
/// Browsers yt-dlp can take cookies from.
const COOKIE_BROWSERS: [&str; 4] = ["firefox", "chrome", "edge", "brave"];

/// Two-stage download loading indicator.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadStage {
    Idle,
    /// Stage 1: fetching video metadata & preview thumbnail from URL.
    FetchingPreview,
    /// Stage 2: downloading video with live 0..100% progress.
    Downloading {
        percent: f32,
    },
}

pub struct DownloadUiState {
    pub url_input: Entity<InputState>,
    pub name_input: Entity<InputState>,
    pub format: DownloadFormat,
    pub target_vault_id: Option<i64>,
    pub target_category_id: Option<i64>,
    pub stage: DownloadStage,
    /// What was read from a link, with the link it was read from.
    pub probe: Option<(String, RemoteProbe)>,
    /// Why a link could not be read, with that link.
    pub probe_error: Option<(String, String)>,
    /// Link that failed because the site required authentication; reveals the cookie row only then.
    pub auth_failed_url: Option<String>,
    /// Dropping it gives up on the link being read.
    probe_task: Option<Task<()>>,
    /// The name filled in from the last link, replaced by the next one unless it was edited.
    suggested: String,
    /// The download being played on this screen.
    pub watching: Option<i64>,
    _url_sub: Subscription,
}

impl DownloadUiState {
    pub fn new(lang: Lang, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let url_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "ui.link.hint")));
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder(tr(lang, "ui.name")));
        let _url_sub = cx.subscribe_in(&url_input, window, |app, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                app.read_download_link(window, cx);
            }
        });
        Self {
            url_input,
            name_input,
            format: DownloadFormat::Mp4,
            target_vault_id: None,
            target_category_id: None,
            stage: DownloadStage::Idle,
            probe: None,
            probe_error: None,
            auth_failed_url: None,
            probe_task: None,
            suggested: String::new(),
            watching: None,
            _url_sub,
        }
    }

    #[must_use]
    pub fn is_busy(&self) -> bool {
        !matches!(self.stage, DownloadStage::Idle)
    }
}

/// The name a link is saved under when nothing else is typed, if its title can be one.
fn suggested_name(title: &str) -> Option<String> {
    let name = sanitize_filename(title, "");
    validate_asset_name(&name).is_ok().then_some(name)
}

/// Where the file goes, seen from the folder of all clips.
fn shown_destination(file: &Path, root: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .display()
        .to_string()
}

impl DoClipApp {
    /// Reads the link once it stops changing, to show what it is before downloading it.
    pub(crate) fn read_download_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.download_ui.probe_task = None;
        self.download_ui.probe_error = None;
        self.download_ui.auth_failed_url = None;
        self.download_ui.watching = None;
        cx.notify();
        let url = self
            .download_ui
            .url_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let Some(platform) = MediaPlatform::detect_from_url(&url) else {
            return;
        };
        if self
            .download_ui
            .probe
            .as_ref()
            .is_some_and(|(read, _)| *read == url)
        {
            return;
        }
        let backend = self.backend.clone();
        self.download_ui.probe_task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PROBE_DELAY).await;
            let link = url.clone();
            let read = cx
                .background_executor()
                .spawn(async move { backend.probe_remote_url(platform, &link) })
                .await;
            let _ = this.update_in(cx, |app, window, cx| {
                match read {
                    Ok(probe) => {
                        app.download_ui.auth_failed_url = None;
                        app.keep_download_probe(url, probe, window, cx);
                    }
                    Err(err) => {
                        if crate::media::error_suggests_cookies(&err) {
                            app.download_ui.auth_failed_url = Some(url.clone());
                        }
                        app.download_ui.probe_error = Some((url, err));
                    }
                }
                cx.notify();
            });
        }));
    }

    pub(crate) fn keep_download_probe(
        &mut self,
        url: String,
        probe: RemoteProbe,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let typed = self.download_ui.name_input.read(cx).value().to_string();
        if typed.trim().is_empty() || typed == self.download_ui.suggested {
            let name = suggested_name(&probe.title).unwrap_or_default();
            self.download_ui.suggested.clone_from(&name);
            self.download_ui
                .name_input
                .update(cx, |input, cx| input.set_value(name, window, cx));
        }
        self.download_ui.probe = Some((url, probe));
    }

    /// Empties the link and what was read from it.
    pub(crate) fn clear_download_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.download_ui.probe = None;
        self.download_ui.suggested.clear();
        for input in [&self.download_ui.url_input, &self.download_ui.name_input] {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.read_download_link(window, cx);
    }
}

pub fn render_download_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let url = app
        .download_ui
        .url_input
        .read(cx)
        .value()
        .trim()
        .to_string();
    let platform = MediaPlatform::detect_from_url(&url);
    let watching = app.download_ui.watching.filter(|id| {
        app.preview
            .asset
            .as_ref()
            .is_some_and(|asset| asset.id == *id)
    });
    let card = (platform.is_some() || watching.is_some())
        .then(|| render_card(app, &url, platform, watching.is_some(), cx));

    let clear = look
        .button(
            "dl-clear",
            ButtonKind::Secondary,
            Some(LucideIcon::X),
            tr(lang, "ui.dl.clear"),
        )
        .disabled(url.is_empty() || app.download_ui.is_busy())
        .on_click(cx.listener(|this, _, window, cx| this.clear_download_link(window, cx)));

    h_flex()
        .size_full()
        .items_start()
        .gap(look.px(16.0))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(look.px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .gap(look.px(10.0))
                        .child(
                            div().flex_1().min_w_0().child(
                                look.input(&app.download_ui.url_input, Some(LucideIcon::Link)),
                            ),
                        )
                        .child(clear),
                )
                .child(render_sites(look, lang, &url, platform))
                .child(
                    look.panel()
                        .w_full()
                        .flex_1()
                        .min_h_0()
                        .child(card.unwrap_or_else(|| nothing_yet(look, lang))),
                ),
        )
        .child(
            render_recent(app, cx)
                .w(aside_width(app))
                .flex_shrink_0()
                .h_full(),
        )
}

/// What the panel says before there is a link.
fn nothing_yet(look: Look, lang: Lang) -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap(look.px(12.0))
        .p(look.px(24.0))
        .child(
            Icon::new(LucideIcon::Download)
                .size(look.px(36.0))
                .text_color(look.ui.dim),
        )
        .child(look.text(text::BODY, look.ui.muted, tr(lang, "ui.dl.empty")))
}

/// Under the link: the sites that work, and which one was recognised.
fn render_sites(look: Look, lang: Lang, url: &str, platform: Option<MediaPlatform>) -> Div {
    let others = MediaPlatform::download_platforms()
        .iter()
        .filter(|site| Some(**site) != platform)
        .map(|site| site.display_name())
        .collect::<Vec<_>>()
        .join(", ");
    let (tag, key) = match platform {
        Some(found) => (
            Some(look.tag(Tone::Done, found.display_name())),
            "ui.dl.also",
        ),
        None => (
            (!url.is_empty()).then(|| look.tag(Tone::Error, tr(lang, "ui.dl.unknown"))),
            "ui.dl.works",
        ),
    };
    h_flex()
        .w_full()
        .flex_wrap()
        .gap(look.px(10.0))
        .children(tag)
        .child(look.text(
            text::SUPPORT,
            look.ui.muted,
            tr(lang, key).replace("{sites}", &others),
        ))
}

/// What the link holds, or the download being played, beside the form that saves it.
fn render_card(
    app: &DoClipApp,
    url: &str,
    platform: Option<MediaPlatform>,
    watching: bool,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let look = app.look();
    let room = page_width(app) - aside_width(app) - look.px(16.0 + 40.0 + 2.0);
    let wide = room >= look.px(700.0);
    let preview_w = if wide {
        px((f32::from(room - look.px(20.0)) * 0.58).floor())
    } else {
        room
    };
    let preview = render_link_preview(app, url, watching, preview_w, cx);
    let form = platform.map(|platform| render_form(app, url, platform, cx));

    div().size_full().child(
        div()
            .size_full()
            .overflow_y_scrollbar()
            .p(look.px(20.0))
            .flex()
            .gap(look.px(20.0))
            .map(|body| {
                if wide {
                    body.flex_row().items_start()
                } else {
                    body.flex_col()
                }
            })
            .child(preview.w(preview_w).flex_shrink_0())
            .children(form.map(|form| form.min_w_0().when(wide, |form| form.flex_1()))),
    )
}

fn render_link_preview(
    app: &DoClipApp,
    url: &str,
    watching: bool,
    width: Pixels,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let look = app.look();
    let lang = app.lang;
    let height = width * (9.0 / 16.0);
    let column = v_flex().gap(look.px(8.0));
    let titled = |column: Div, title: String, meta: String| {
        column
            .child(
                look.text(text::SECTION, look.ui.text, title)
                    .font_bold()
                    .truncate(),
            )
            .child(look.text(text::SUPPORT, look.ui.muted, meta).truncate())
    };

    if let Some(asset) = app.preview.asset.as_ref().filter(|_| watching) {
        let (title, meta) = (asset.title.clone(), asset_meta(asset, lang));
        let player = render_player(app, Stepping::default(), width, height, cx);
        return titled(column.child(player), title, meta);
    }

    if let Some((_, probe)) = app
        .download_ui
        .probe
        .as_ref()
        .filter(|(read, _)| read == url)
    {
        let mut meta = vec![probe.uploader.clone(), format_duration(probe.duration_secs)];
        let short_side = probe.width.min(probe.height);
        if short_side > 0 {
            meta.push(format!("{short_side}p"));
        }
        meta.retain(|part| !part.is_empty());
        let picture = poster(
            look,
            probe.local_thumbnail.clone(),
            LucideIcon::Film,
            width,
            None,
        );
        return titled(column.child(picture), probe.title.clone(), meta.join(" · "));
    }

    if let Some((_, err)) = app
        .download_ui
        .probe_error
        .as_ref()
        .filter(|(read, _)| read == url)
    {
        let retry = look
            .button(
                "dl-retry",
                ButtonKind::Secondary,
                Some(LucideIcon::RotateCcw),
                tr(lang, "ui.dl.retry"),
            )
            .on_click(cx.listener(|this, _, window, cx| this.read_download_link(window, cx)));
        return column.child(look.status_bar(Tone::Error, err.clone(), Some(retry)));
    }

    column.child(
        div()
            .w(width)
            .h(height)
            .rounded(look.px(6.0))
            .bg(look.ui.raised)
            .flex()
            .items_center()
            .justify_center()
            .child(look.text(text::BODY, look.ui.muted, tr(lang, "ui.dl.reading"))),
    )
}

fn render_form(
    app: &DoClipApp,
    url: &str,
    platform: MediaPlatform,
    cx: &mut Context<DoClipApp>,
) -> Div {
    let look = app.look();
    let lang = app.lang;
    let snap = &app.snapshot;
    let state = &app.download_ui;
    let vault_id = state
        .target_vault_id
        .or_else(|| snap.vaults.first().map(|v| v.id));
    let vault = vault_id.and_then(|id| snap.vaults.iter().find(|v| v.id == id));
    let category_id = state
        .target_category_id
        .or_else(|| snap.categories.first().map(|c| c.id));

    let ext = state.format.extension();
    let typed = state.name_input.read(cx).value().to_string();
    let stem = sanitize_filename(&typed, "clip");
    let destination: Option<PathBuf> = vault.map(|v| {
        let folder = vault_media_subdir(Path::new(&v.folder_path), ext);
        std::path::absolute(&folder)
            .unwrap_or(folder)
            .join(format!("{stem}.{ext}"))
    });

    let video = state.format == DownloadFormat::Mp4;
    let label = match &state.stage {
        DownloadStage::Idle => tr(
            lang,
            if video {
                "ui.dl.download_video"
            } else {
                "ui.dl.download_audio"
            },
        )
        .to_string(),
        DownloadStage::FetchingPreview => tr(lang, "ui.dl.reading").to_string(),
        DownloadStage::Downloading { percent } => {
            tr(lang, "ui.dl.progress").replace("{percent}", &format!("{percent:.0}"))
        }
    };
    let busy = state.is_busy();

    let view = cx.entity();
    let formats = [
        SharedString::from(tr(lang, "ui.dl.video")),
        SharedString::from(tr(lang, "ui.dl.audio")),
    ];
    let format = look.segmented(
        "dl-format",
        &formats,
        usize::from(!video),
        move |index, _, cx| {
            view.update(cx, |this, cx| {
                this.download_ui.format = if index == 0 {
                    DownloadFormat::Mp4
                } else {
                    DownloadFormat::Mp3
                };
                cx.notify();
            });
        },
    );

    let folder = playlist_select(
        app,
        "dl-playlist",
        vault_id,
        |app, id| app.download_ui.target_vault_id = Some(id),
        cx,
    );
    let category = category_select(
        app,
        "dl-category",
        category_id,
        |app, id| app.download_ui.target_category_id = Some(id),
        cx,
    );
    let cookies = (state.auth_failed_url.as_deref() == Some(url)).then(|| {
        look.field(
            tr(lang, "ui.cookies.title"),
            cookies_select(app, "dl-cookies", cx),
            Some(tr(lang, "ui.cookies.help").into()),
        )
    });

    let goes_to = destination.map(|file| {
        let root = app.backend.default_vault_root();
        let root = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
        let shown = shown_destination(&file, &root);
        let full = file.display().to_string();
        h_flex()
            .w_full()
            .gap(look.px(8.0))
            .child(
                look.text(
                    text::LABEL,
                    look.ui.muted,
                    tr(lang, "ui.dl.goes_to").replace("{path}", &shown),
                )
                .flex_1()
                .truncate(),
            )
            .child(
                look.icon_button(
                    "dl-copy-dest",
                    tr(lang, "ui.clip.copy_path"),
                    LucideIcon::Copy,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(full.clone()));
                    this.toast_success(tr(this.lang, "ui.clip.path_copied"), window, cx);
                })),
            )
    });

    let progress = match &state.stage {
        DownloadStage::Downloading { percent } => Some(*percent),
        _ => None,
    };
    let url = url.to_string();

    v_flex()
        .gap(look.px(14.0))
        .child(look.field(tr(lang, "ui.form.format"), format, None))
        .child(look.field(
            tr(lang, "ui.form.name"),
            look.input(&state.name_input, None),
            Some(tr(lang, "ui.form.name_hint").into()),
        ))
        .child(look.field(tr(lang, "ui.form.playlist"), folder, None))
        .child(look.field(tr(lang, "ui.form.category"), category, None))
        .children(cookies)
        .when(snap.vaults.is_empty(), |form| {
            form.child(look.status_bar(Tone::Warning, tr(lang, "ui.dl.no_playlists"), None))
        })
        .child(
            look.button(
                "dl-start",
                ButtonKind::Primary,
                Some(LucideIcon::Download),
                label,
            )
            .w_full()
            .disabled(busy || vault.is_none())
            .loading(busy)
            .on_click(cx.listener(move |this, _, window, cx| {
                // A link edited after it was drawn must be checked again.
                let current = this.download_ui.url_input.read(cx).value();
                if current.trim() == url {
                    this.start_platform_download(platform, window, cx);
                }
            })),
        )
        .when_some(progress, |form, percent| {
            form.child(
                div()
                    .w_full()
                    .h(look.px(8.0))
                    .rounded_full()
                    .bg(look.ui.raised)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative((percent / 100.0).clamp(0.02, 1.0)))
                            .bg(look.ui.accent),
                    ),
            )
        })
        .children(goes_to)
}

/// Where the cookies for Reddit come from: nowhere, a browser or a file.
pub(crate) fn cookies_select(
    app: &DoClipApp,
    id: &'static str,
    cx: &mut Context<DoClipApp>,
) -> AnyElement {
    let look = app.look();
    let lang = app.lang;
    let file = app.tools.cookies_file.clone();
    let browser = app.tools.cookies_browser.clone();
    let value: SharedString = match (&file, &browser) {
        (Some(path), _) => path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
            .into(),
        (None, Some(browser)) => browser.clone().into(),
        (None, None) => tr(lang, "ui.cookies.none").into(),
    };
    let none = file.is_none() && browser.is_none();
    let view = cx.entity();
    let select: Button = look
        .select(id, tr(lang, "ui.cookies.title"), value)
        .w_full();
    select
        .dropdown_menu(move |menu, _, _| {
            let menu = menu.item(look.choice_item(
                tr(lang, "ui.cookies.none"),
                none,
                &view,
                |this: &mut DoClipApp, window, cx| this.clear_cookies(window, cx),
            ));
            let menu = COOKIE_BROWSERS.into_iter().fold(menu, |menu, name| {
                menu.item(look.choice_item(
                    name,
                    file.is_none() && browser.as_deref() == Some(name),
                    &view,
                    move |this: &mut DoClipApp, window, cx| {
                        this.set_cookies_browser(name, window, cx);
                    },
                ))
            });
            menu.item(look.menu_item(
                tr(lang, "reddit.pick_cookies"),
                LucideIcon::FolderOpen,
                &view,
                |this: &mut DoClipApp, window, cx| this.pick_cookies_file(window, cx),
            ))
        })
        .into_any_element()
}

fn render_recent(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let sites = MediaPlatform::download_platforms();
    let rows = app
        .snapshot
        .assets
        .iter()
        .filter(|a| {
            sites
                .iter()
                .any(|site| a.platform.eq_ignore_ascii_case(site.as_str()))
        })
        .take(RECENT_DOWNLOADS)
        .map(|asset| {
            let id = asset.id;
            let played = asset.clone();
            let selected = app.download_ui.watching == Some(id);
            let play: SharedString = tr(lang, "ui.dl.play")
                .replace("{name}", &asset.title)
                .into();
            let meta = format!(
                "{} · {}",
                asset.vault_name,
                size_label(asset.size_bytes, lang)
            );
            look.row(("dl-recent", id.unsigned_abs()), selected)
                .gap(look.px(12.0))
                .p(look.px(8.0))
                .tooltip(move |window, cx| Tooltip::new(play.clone()).build(window, cx))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_and_play_asset(played.clone(), window, cx);
                    this.download_ui.watching = Some(id);
                }))
                .child(poster(
                    look,
                    asset_poster(asset),
                    kind_icon(asset),
                    look.px(96.0),
                    Some(format_duration(asset.duration_secs)),
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            look.text(text::SUPPORT, look.ui.text, asset.title.clone())
                                .font_semibold()
                                .truncate(),
                        )
                        .child(look.text(text::LABEL, look.ui.muted, meta).truncate()),
                )
                .child(
                    Icon::new(LucideIcon::Play)
                        .size(look.px(18.0))
                        .text_color(look.ui.muted),
                )
        })
        .collect::<Vec<_>>();
    let empty = rows.is_empty();

    look.panel()
        .flex()
        .flex_col()
        .p(look.px(12.0))
        .gap(look.px(8.0))
        .child(
            look.text(text::BODY, look.ui.text, tr(lang, "ui.dl.recent"))
                .flex_shrink_0()
                .font_bold(),
        )
        .child(
            div().flex_1().min_h_0().child(
                v_flex()
                    .size_full()
                    .overflow_y_scrollbar()
                    .gap(look.px(2.0))
                    .children(rows)
                    .when(empty, |list| {
                        list.child(look.text(
                            text::SUPPORT,
                            look.ui.muted,
                            tr(lang, "ui.dl.none_recent"),
                        ))
                    })
                    .child(app.mini_room()),
            ),
        )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{shown_destination, suggested_name};

    #[test]
    fn a_title_becomes_a_name_only_when_it_can_be_one() {
        let name = suggested_name("Big Buck Bunny").expect("a usable title");
        assert!(name.len() >= 4 && !name.contains(' '), "{name}");
        assert_eq!(suggested_name("a"), None);
        assert_eq!(suggested_name("???"), None);
    }

    #[test]
    fn the_destination_is_shown_from_the_folder_of_the_clips() {
        let root = Path::new("library").join("exports");
        let file = root.join("games").join("video").join("boss.mp4");
        let inside = Path::new("games").join("video").join("boss.mp4");

        assert_eq!(
            shown_destination(&file, &root),
            inside.display().to_string()
        );
        assert_eq!(
            shown_destination(Path::new("other.mp4"), &root),
            "other.mp4"
        );
    }
}
