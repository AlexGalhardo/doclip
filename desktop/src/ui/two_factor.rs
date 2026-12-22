//! Offline Two-Factor Authentication (TOTP / Google Authenticator) UI card for Settings.

use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use image::{Frame, RgbaImage};

use crate::auth::{self, TotpSetup};
use crate::i18n::tr;
use crate::ui::DoClipApp;
use crate::ui::common::{highlight, indigo, indigo_soft, status_soft, status_text};

pub struct TotpUiState {
    pub enabled: bool,
    pub pending_setup: Option<TotpSetup>,
    pub qr_image: Option<Arc<RenderImage>>,
    pub code_input: Entity<InputState>,
    pub disable_input: Entity<InputState>,
}

impl TotpUiState {
    pub fn new(enabled: bool, window: &mut Window, cx: &mut Context<DoClipApp>) -> Self {
        let code_input = cx.new(|cx| InputState::new(window, cx).placeholder("123456"));
        let disable_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Password or 6-digit code")
                .masked(true)
        });
        Self {
            enabled,
            pending_setup: None,
            qr_image: None,
            code_input,
            disable_input,
        }
    }
}

/// Renders a QR code module matrix into a crisp BGRA `RenderImage` with a 4-module white quiet zone.
fn build_qr_render_image(width: usize, modules: &[bool]) -> Option<Arc<RenderImage>> {
    if width == 0 || modules.len() != width * width {
        return None;
    }
    let quiet = 4usize;
    let scale = 6usize;
    let total_mods = width + quiet * 2;
    let px_dim = u32::try_from(total_mods * scale).ok()?;
    let mut buf = vec![255u8; (px_dim as usize) * (px_dim as usize) * 4];
    for my in 0..width {
        for mx in 0..width {
            if modules[my * width + mx] {
                let x0 = (mx + quiet) * scale;
                let y0 = (my + quiet) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        let idx = ((y0 + dy) * (px_dim as usize) + (x0 + dx)) * 4;
                        buf[idx] = 0;
                        buf[idx + 1] = 0;
                        buf[idx + 2] = 0;
                        buf[idx + 3] = 255;
                    }
                }
            }
        }
    }
    let rgba = RgbaImage::from_raw(px_dim, px_dim, buf)?;
    Some(Arc::new(RenderImage::new([Frame::new(rgba)])))
}

impl DoClipApp {
    pub fn begin_totp_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.username.trim().is_empty() {
            self.toast_error(
                "Sign in with an existing account before configuring 2FA.",
                window,
                cx,
            );
            return;
        }
        match auth::build_totp_setup(&self.session.username) {
            Ok(setup) => {
                let qr = build_qr_render_image(setup.qr_width, &setup.qr_modules);
                self.totp_ui.pending_setup = Some(setup);
                self.totp_ui.qr_image = qr;
                self.totp_ui
                    .code_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                cx.notify();
            }
            Err(err) => {
                self.toast_error(err, window, cx);
            }
        }
    }

    pub fn cancel_totp_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.totp_ui.pending_setup = None;
        self.totp_ui.qr_image = None;
        self.totp_ui
            .code_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }

    pub fn confirm_totp_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(setup) = self.totp_ui.pending_setup.clone() else {
            return;
        };
        let code = self.totp_ui.code_input.read(cx).value().to_string();
        match self
            .backend
            .enable_user_totp(&self.session.username, &setup.secret_base32, &code)
        {
            Ok(()) => {
                self.totp_ui.enabled = true;
                self.totp_ui.pending_setup = None;
                self.totp_ui.qr_image = None;
                self.totp_ui
                    .code_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.reload_snapshot();
                self.toast_success("2FA (Google Authenticator) enabled.", window, cx);
                cx.notify();
            }
            Err(err) => {
                self.toast_error(err, window, cx);
            }
        }
    }

    pub fn disable_totp(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cred = self.totp_ui.disable_input.read(cx).value().to_string();
        match self
            .backend
            .disable_user_totp(&self.session.username, &cred)
        {
            Ok(()) => {
                self.totp_ui.enabled = false;
                self.totp_ui
                    .disable_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.reload_snapshot();
                self.toast_success("2FA disabled.", window, cx);
                cx.notify();
            }
            Err(err) => {
                self.toast_error(err, window, cx);
            }
        }
    }
}

pub fn render_two_factor_card(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let dark = app.dark;
    let lang = app.lang;
    let compact = app.display_profile.is_compact();
    let card_bg = theme.secondary;
    let subtle_bg = theme.background;
    let border = theme.border;
    let muted = theme.muted_foreground;
    let accent = highlight(app.accent, dark).color;
    let enabled = app.totp_ui.enabled;
    let pending = app.totp_ui.pending_setup.clone();
    let qr_image = app.totp_ui.qr_image.clone();

    v_flex()
        .when(compact, |c| c.p_4().gap_3())
        .when(!compact, |c| c.p_5().gap_3p5())
        .rounded_md()
        .bg(card_bg)
        .border_1()
        .border_color(if enabled || pending.is_some() {
            accent
        } else {
            border
        })
        .child(
            h_flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    v_flex()
                        .gap_0p5()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .child(tr(lang, "cfg.2fa_title")),
                        )
                        .child(div().text_xs().text_color(muted).child(format!(
                            "@{} · {}",
                            app.session.username,
                            tr(lang, "cfg.2fa_desc")
                        ))),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .px_2p5()
                                .py_1()
                                .rounded_full()
                                .bg(if enabled {
                                    status_soft(app.accent, dark)
                                } else {
                                    indigo_soft(dark)
                                })
                                .text_xs()
                                .font_semibold()
                                .text_color(if enabled {
                                    status_text(app.accent, dark)
                                } else {
                                    indigo()
                                })
                                .child(if enabled {
                                    tr(lang, "cfg.2fa_enabled")
                                } else {
                                    tr(lang, "cfg.2fa_disabled")
                                }),
                        )
                        .when(!enabled && pending.is_none(), |row| {
                            row.child(
                                Button::new("cfg-2fa-setup")
                                    .primary()
                                    .small()
                                    .label(tr(lang, "cfg.2fa_setup_btn"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.begin_totp_setup(window, cx);
                                    })),
                            )
                        }),
                ),
        )
        .when_some(pending, |card, setup| {
            let key_copy = setup.secret_base32.clone();
            let qr_side = if compact { 148.0 } else { 172.0 };
            card.child(
                h_flex()
                    .flex_wrap()
                    .items_start()
                    .gap_4()
                    .pt_2()
                    .border_t_1()
                    .border_color(border)
                    .when_some(qr_image, |row, qr| {
                        row.child(
                            div()
                                .p_1p5()
                                .rounded_md()
                                .bg(gpui_kit::white())
                                .border_1()
                                .border_color(border)
                                .child(
                                    img(ImageSource::Render(qr))
                                        .size(px(qr_side))
                                        .object_fit(ObjectFit::Contain),
                                ),
                        )
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(260.))
                            .gap_2p5()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(muted)
                                            .child(tr(lang, "cfg.2fa_manual_key")),
                                    )
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .px_3()
                                                    .py_1p5()
                                                    .rounded_sm()
                                                    .bg(subtle_bg)
                                                    .border_1()
                                                    .border_color(border)
                                                    .text_xs()
                                                    .font_bold()
                                                    .child(setup.formatted_secret.clone()),
                                            )
                                            .child(
                                                Button::new("cfg-2fa-copy-key")
                                                    .outline()
                                                    .small()
                                                    .icon(IconName::Copy)
                                                    .label("Copy")
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.write_to_clipboard(
                                                                ClipboardItem::new_string(
                                                                    key_copy.clone(),
                                                                ),
                                                            );
                                                            this.toast_success(
                                                                "2FA setup key copied.",
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(muted)
                                            .child(tr(lang, "auth.2fa_code_label")),
                                    )
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div().w(px(160.)).child(
                                                    Input::new(&app.totp_ui.code_input)
                                                        .id("cfg-2fa-code"),
                                                ),
                                            )
                                            .child(
                                                Button::new("cfg-2fa-confirm")
                                                    .primary()
                                                    .small()
                                                    .label(tr(lang, "cfg.2fa_confirm_btn"))
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.confirm_totp_setup(window, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new("cfg-2fa-cancel")
                                                    .outline()
                                                    .small()
                                                    .label(tr(lang, "btn.cancel"))
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.cancel_totp_setup(window, cx);
                                                        },
                                                    )),
                                            ),
                                    ),
                            ),
                    ),
            )
        })
        .when(enabled, |card| {
            card.child(
                h_flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(border)
                    .child(
                        div().w(px(240.)).child(
                            Input::new(&app.totp_ui.disable_input)
                                .id("cfg-2fa-disable-input")
                                .mask_toggle(),
                        ),
                    )
                    .child(
                        Button::new("cfg-2fa-disable")
                            .outline()
                            .small()
                            .label(tr(lang, "cfg.2fa_disable_btn"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.disable_totp(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(tr(lang, "cfg.2fa_disable_hint")),
                    ),
            )
        })
}
