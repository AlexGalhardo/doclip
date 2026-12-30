//! Offline Whisper Transcription screen: manage SHA-256 verified GGML models, run `whisper-cli`
//! on any vault clip, export TXT/SRT/WebVTT, and optionally attach subtitles beside the clip.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;

use crate::design::text;
use crate::i18n::tr;
use crate::transcribe::{
    self, ModelStore, TranscribeRequest, TranscribeResult, TranscriptFormat, WhisperModelStatus,
};
use crate::ui::DoClipApp;
use crate::ui::common::size_label;
use crate::ui::components::{ButtonKind, Look, Tone};

const LANG_OPTIONS: [(&str, &str); 4] = [
    ("auto", "transcribe.lang_auto"),
    ("en", "English"),
    ("pt", "Português"),
    ("es", "Español"),
];

pub struct TranscribeUiState {
    pub selected_asset_id: Option<i64>,
    pub selected_model: String,
    pub language: String,
    pub attach_subtitle: Option<TranscriptFormat>,
    pub models: Vec<WhisperModelStatus>,
    pub whisper_available: bool,
    pub installing_whisper: bool,
    pub downloading_model: Option<String>,
    pub busy: bool,
    pub result: Option<TranscribeResult>,
}

impl TranscribeUiState {
    pub fn new(data_dir: &std::path::Path) -> Self {
        let store = ModelStore::in_data_dir(data_dir);
        let models = store.list_models();
        let whisper_available = transcribe::discover_whisper_cli(Some(data_dir)).is_some();
        Self {
            selected_asset_id: None,
            selected_model: "small".to_owned(),
            language: "auto".to_owned(),
            attach_subtitle: Some(TranscriptFormat::Srt),
            models,
            whisper_available,
            installing_whisper: false,
            downloading_model: None,
            busy: false,
            result: None,
        }
    }
}

impl DoClipApp {
    pub(crate) fn whisper_data_dir(&self) -> PathBuf {
        self.backend
            .db_path()
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.backend.default_vault_root().to_path_buf())
    }

    pub(crate) fn refresh_whisper_models(&mut self) {
        let dir = self.whisper_data_dir();
        let store = ModelStore::in_data_dir(&dir);
        self.transcribe_ui.models = store.list_models();
        self.transcribe_ui.whisper_available =
            transcribe::discover_whisper_cli(Some(&dir)).is_some();
    }

    pub(crate) fn install_whisper_cli(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.transcribe_ui.installing_whisper {
            return;
        }
        let dir = self.whisper_data_dir();
        self.transcribe_ui.installing_whisper = true;
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    transcribe::install_whisper_cli(&dir).map_err(|err| err.to_string())
                })
                .await;

            let _ = this.update_in(cx, |app, window, cx| {
                app.transcribe_ui.installing_whisper = false;
                app.refresh_whisper_models();
                match result {
                    Ok(_) => {
                        app.toast_success(tr(app.lang, "transcribe.cli_ready"), window, cx);
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn download_whisper_model(
        &mut self,
        model_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.transcribe_ui.downloading_model.is_some() {
            return;
        }
        let dir = self.whisper_data_dir();
        self.transcribe_ui.downloading_model = Some(model_id.clone());
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let id_for_bg = model_id.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let store = ModelStore::in_data_dir(&dir);
                    store
                        .download_model(&id_for_bg)
                        .map_err(|err| err.to_string())
                })
                .await;

            let _ = this.update_in(cx, |app, window, cx| {
                app.transcribe_ui.downloading_model = None;
                app.refresh_whisper_models();
                match result {
                    Ok(_) => {
                        app.transcribe_ui.selected_model = model_id.clone();
                        let msg =
                            tr(app.lang, "transcribe.model_ready").replace("{name}", &model_id);
                        app.toast_success(msg, window, cx);
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_whisper_model(
        &mut self,
        model_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let store = ModelStore::in_data_dir(&self.whisper_data_dir());
        match store.delete_model(model_id) {
            Ok(()) => {
                self.refresh_whisper_models();
                let msg = tr(self.lang, "transcribe.model_deleted").replace("{name}", model_id);
                self.toast_success(msg, window, cx);
            }
            Err(err) => self.toast_error(err.to_string(), window, cx),
        }
        cx.notify();
    }

    pub(crate) fn run_transcribe(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.transcribe_ui.busy {
            return;
        }
        let asset = self
            .transcribe_ui
            .selected_asset_id
            .and_then(|id| self.snapshot.assets.iter().find(|a| a.id == id))
            .or_else(|| self.snapshot.assets.first())
            .cloned();
        let Some(asset) = asset else {
            self.toast_warning(tr(self.lang, "convert.no_clips"), window, cx);
            return;
        };

        let dir = self.whisper_data_dir();
        let tools = self.tools.clone();
        let req = TranscribeRequest {
            input: PathBuf::from(&asset.file_path),
            model: self.transcribe_ui.selected_model.clone(),
            language: self.transcribe_ui.language.clone(),
            attach_subtitle_format: self.transcribe_ui.attach_subtitle,
        };

        self.transcribe_ui.busy = true;
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let store = ModelStore::in_data_dir(&dir);
                    transcribe::transcribe_media(&tools, &store, &req)
                        .map_err(|err| err.to_string())
                })
                .await;

            let _ = this.update_in(cx, |app, window, cx| {
                app.transcribe_ui.busy = false;
                app.refresh_whisper_models();
                match result {
                    Ok(res) => {
                        let count = res.segments.len();
                        app.transcribe_ui.result = Some(res);
                        app.reload_snapshot();
                        let msg =
                            tr(app.lang, "transcribe.done").replace("{n}", &count.to_string());
                        app.toast_success(msg, window, cx);
                    }
                    Err(err) => app.toast_error(err, window, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn pick_dropdown(
    look: Look,
    id: &'static str,
    name: &'static str,
    choices: Vec<SharedString>,
    current: usize,
    pick: fn(&mut DoClipApp, usize, &mut Context<DoClipApp>),
    cx: &mut Context<DoClipApp>,
) -> Div {
    let view = cx.entity();
    let value = choices.get(current).cloned().unwrap_or_default();
    let select = look.select(id, name, value).w_full();
    div().w_full().child(
        select.dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| {
            choices
                .iter()
                .enumerate()
                .fold(menu.scrollable(true), |menu, (index, label)| {
                    menu.item(look.choice_item(
                        label.clone(),
                        index == current,
                        &view,
                        move |this: &mut DoClipApp, _, cx| {
                            pick(this, index, cx);
                            cx.notify();
                        },
                    ))
                })
        }),
    )
}

pub(crate) fn render_transcribe_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let state = &app.transcribe_ui;
    let assets = &app.snapshot.assets;

    let selected_idx = state
        .selected_asset_id
        .and_then(|id| assets.iter().position(|a| a.id == id))
        .unwrap_or(0);
    let asset_choices: Vec<SharedString> = assets
        .iter()
        .map(|a| format!("{} ({})", a.title, a.format.to_ascii_uppercase()).into())
        .collect();

    let model_idx = state
        .models
        .iter()
        .position(|m| m.id == state.selected_model)
        .unwrap_or(0);
    let model_choices: Vec<SharedString> = state
        .models
        .iter()
        .map(|m| {
            let status = if m.installed {
                tr(lang, "transcribe.installed")
            } else {
                tr(lang, "ui.cfg.tool_missing")
            };
            format!("{} — {status}", m.label).into()
        })
        .collect();

    let lang_idx = LANG_OPTIONS
        .iter()
        .position(|&(code, _)| code == state.language)
        .unwrap_or(0);
    let lang_choices: Vec<SharedString> = LANG_OPTIONS
        .iter()
        .map(|&(code, label)| {
            if code == "auto" {
                tr(lang, label).into()
            } else {
                label.into()
            }
        })
        .collect();

    const ATTACH_CHOICES: [Option<TranscriptFormat>; 3] = [
        None,
        Some(TranscriptFormat::Srt),
        Some(TranscriptFormat::Vtt),
    ];
    let attach_idx = ATTACH_CHOICES
        .iter()
        .position(|&a| a == state.attach_subtitle)
        .unwrap_or(1);
    let attach_labels: Vec<SharedString> = vec![
        tr(lang, "transcribe.attach_none").into(),
        "SRT (.srt)".into(),
        "WebVTT (.vtt)".into(),
    ];

    let whisper_warning = (!state.whisper_available).then(|| {
        let install_btn = transcribe::can_auto_install_whisper_cli().then(|| {
            look.button(
                "tr-install-cli",
                ButtonKind::Secondary,
                Some(LucideIcon::Download),
                if state.installing_whisper {
                    tr(lang, "transcribe.installing_cli")
                } else {
                    tr(lang, "transcribe.install_cli")
                },
            )
            .loading(state.installing_whisper)
            .disabled(state.installing_whisper || state.busy)
            .on_click(cx.listener(|this, _, window, cx| this.install_whisper_cli(window, cx)))
        });
        look.status_bar(
            Tone::Warning,
            tr(lang, "transcribe.whisper_missing"),
            install_btn,
        )
    });

    let clip_field = if assets.is_empty() {
        look.status_bar(Tone::Warning, tr(lang, "convert.no_clips"), None)
    } else {
        look.field(
            tr(lang, "transcribe.select_clip"),
            pick_dropdown(
                look,
                "tr-clip",
                tr(lang, "transcribe.select_clip"),
                asset_choices,
                selected_idx,
                |this, idx, _| {
                    if let Some(asset) = this.snapshot.assets.get(idx) {
                        this.transcribe_ui.selected_asset_id = Some(asset.id);
                    }
                },
                cx,
            ),
            None,
        )
    };

    let form_card = look.panel().w_full().p(look.px(20.0)).child(
        v_flex()
            .w_full()
            .gap(look.px(14.0))
            .children(whisper_warning)
            .child(clip_field)
            .child(
                h_flex()
                    .w_full()
                    .gap(look.px(14.0))
                    .child(div().flex_1().child(look.field(
                        tr(lang, "transcribe.model"),
                        pick_dropdown(
                            look,
                            "tr-model",
                            tr(lang, "transcribe.model"),
                            model_choices,
                            model_idx,
                            |this, idx, _| {
                                if let Some(m) = this.transcribe_ui.models.get(idx) {
                                    this.transcribe_ui.selected_model = m.id.clone();
                                }
                            },
                            cx,
                        ),
                        None,
                    )))
                    .child(div().flex_1().child(look.field(
                        tr(lang, "transcribe.language"),
                        pick_dropdown(
                            look,
                            "tr-lang",
                            tr(lang, "transcribe.language"),
                            lang_choices,
                            lang_idx,
                            |this, idx, _| {
                                if let Some(&(code, _)) = LANG_OPTIONS.get(idx) {
                                    this.transcribe_ui.language = code.to_owned();
                                }
                            },
                            cx,
                        ),
                        None,
                    )))
                    .child(div().flex_1().child(look.field(
                        tr(lang, "transcribe.attach_sub"),
                        pick_dropdown(
                            look,
                            "tr-attach",
                            tr(lang, "transcribe.attach_sub"),
                            attach_labels,
                            attach_idx,
                            |this, idx, _| {
                                const LIST: [Option<TranscriptFormat>; 3] = [
                                    None,
                                    Some(TranscriptFormat::Srt),
                                    Some(TranscriptFormat::Vtt),
                                ];
                                if let Some(&a) = LIST.get(idx) {
                                    this.transcribe_ui.attach_subtitle = a;
                                }
                            },
                            cx,
                        ),
                        None,
                    ))),
            )
            .child(
                h_flex().w_full().justify_end().child(
                    look.button(
                        "tr-run",
                        ButtonKind::Primary,
                        Some(LucideIcon::Captions),
                        if state.busy {
                            tr(lang, "transcribe.running")
                        } else {
                            tr(lang, "transcribe.run")
                        },
                    )
                    .loading(state.busy)
                    .disabled(state.busy || assets.is_empty())
                    .on_click(cx.listener(|this, _, window, cx| this.run_transcribe(window, cx))),
                ),
            ),
    );

    let model_rows = state.models.iter().enumerate().map(|(idx, model)| {
        let model_id = model.id.clone();
        let is_downloading = state.downloading_model.as_deref() == Some(model.id.as_str());
        let action: AnyElement = if model.installed {
            h_flex()
                .gap(look.px(8.0))
                .child(look.tag(Tone::Done, tr(lang, "transcribe.installed")))
                .child(
                    look.button(
                        ("tr-del-model", idx),
                        ButtonKind::Quiet,
                        None,
                        tr(lang, "transcribe.delete_model"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.delete_whisper_model(&model_id, window, cx);
                    })),
                )
                .into_any_element()
        } else {
            look.button(
                ("tr-dl-model", idx),
                ButtonKind::Secondary,
                Some(LucideIcon::Download),
                if is_downloading {
                    tr(lang, "transcribe.downloading")
                } else {
                    tr(lang, "transcribe.download_model")
                },
            )
            .loading(is_downloading)
            .disabled(state.downloading_model.is_some())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.download_whisper_model(model_id.clone(), window, cx);
            }))
            .into_any_element()
        };

        h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .gap(look.px(12.0))
            .py(look.px(10.0))
            .border_t_1()
            .border_color(look.ui.line)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        look.text(text::BODY, look.ui.text, model.label.clone())
                            .font_semibold(),
                    )
                    .child(look.text(
                        text::LABEL,
                        look.ui.muted,
                        format!("{} · {}", model.note, size_label(model.size_bytes, lang)),
                    )),
            )
            .child(action)
    });

    let models_card = look.panel().w_full().p(look.px(20.0)).child(
        v_flex()
            .w_full()
            .gap(look.px(4.0))
            .child(
                look.text(
                    text::SECTION,
                    look.ui.text,
                    tr(lang, "transcribe.models_title"),
                )
                .font_bold()
                .pb(look.px(6.0)),
            )
            .children(model_rows),
    );

    let result_card = match &state.result {
        Some(res) => {
            let txt = res.text.clone();
            let srt = res.srt.clone();
            let vtt = res.vtt.clone();
            let copy_buttons = h_flex()
                .gap(look.px(8.0))
                .child(
                    look.button(
                        "tr-copy-txt",
                        ButtonKind::Secondary,
                        Some(LucideIcon::Copy),
                        tr(lang, "transcribe.copy_txt"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(txt.clone()));
                        this.toast_success(tr(this.lang, "transcribe.copied"), window, cx);
                    })),
                )
                .child(
                    look.button(
                        "tr-copy-srt",
                        ButtonKind::Secondary,
                        Some(LucideIcon::Copy),
                        tr(lang, "transcribe.copy_srt"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(srt.clone()));
                        this.toast_success(tr(this.lang, "transcribe.copied"), window, cx);
                    })),
                )
                .child(
                    look.button(
                        "tr-copy-vtt",
                        ButtonKind::Secondary,
                        Some(LucideIcon::Copy),
                        tr(lang, "transcribe.copy_vtt"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(vtt.clone()));
                        this.toast_success(tr(this.lang, "transcribe.copied"), window, cx);
                    })),
                );

            let seg_rows = res.segments.iter().map(|seg| {
                let ts = format!(
                    "{:.1}s → {:.1}s",
                    seg.start_ms as f64 / 1000.0,
                    seg.end_ms as f64 / 1000.0
                );
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(look.px(12.0))
                    .py(look.px(6.0))
                    .border_t_1()
                    .border_color(look.ui.line)
                    .child(
                        look.text(text::LABEL, look.ui.dim, ts)
                            .w(look.px(110.0))
                            .flex_shrink_0(),
                    )
                    .child(
                        look.text(text::BODY, look.ui.text, seg.text.clone())
                            .flex_1(),
                    )
            });

            look.panel().w_full().p(look.px(20.0)).child(
                v_flex()
                    .w_full()
                    .gap(look.px(10.0))
                    .child(
                        h_flex()
                            .w_full()
                            .flex_wrap()
                            .justify_between()
                            .items_center()
                            .gap(look.px(10.0))
                            .child(
                                look.text(
                                    text::SECTION,
                                    look.ui.text,
                                    tr(lang, "transcribe.result_title"),
                                )
                                .font_bold(),
                            )
                            .child(copy_buttons),
                    )
                    .children(seg_rows),
            )
        }
        None => look.panel().w_full().p(look.px(20.0)).child(
            v_flex()
                .w_full()
                .gap(look.px(6.0))
                .child(
                    look.text(
                        text::SECTION,
                        look.ui.text,
                        tr(lang, "transcribe.result_title"),
                    )
                    .font_bold(),
                )
                .child(look.text(
                    text::SUPPORT,
                    look.ui.muted,
                    tr(lang, "transcribe.empty_result"),
                )),
        ),
    };

    div().size_full().min_h_0().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .gap(look.px(16.0))
            .child(
                v_flex()
                    .w_full()
                    .max_w(look.px(980.0))
                    .gap(look.px(16.0))
                    .child(form_card)
                    .child(result_card)
                    .child(models_card),
            )
            .child(app.mini_room()),
    )
}
