//! Offline two-step verification (TOTP / Google Authenticator) in Settings.

use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{StyledExt as _, h_flex, v_flex};
use gpui_kit::*;
use image::{Frame, RgbaImage};

use crate::auth::{self, TotpSetup};
use crate::design::text;
use crate::i18n::{Lang, tr};
use crate::ui::DoClipApp;
use crate::ui::components::ButtonKind;

pub struct TotpUiState {
    pub enabled: bool,
    pub pending_setup: Option<TotpSetup>,
    pub qr_image: Option<Arc<RenderImage>>,
    pub code_input: Entity<InputState>,
    pub disable_input: Entity<InputState>,
}

impl TotpUiState {
    pub fn new(
        enabled: bool,
        lang: Lang,
        window: &mut Window,
        cx: &mut Context<DoClipApp>,
    ) -> Self {
        let code_input = cx.new(|cx| InputState::new(window, cx).placeholder("123456"));
        let disable_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr(lang, "ui.cfg.2fa_disable_placeholder"))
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
            self.toast_error(tr(self.lang, "ui.msg.totp_sign_in"), window, cx);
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
                self.toast_success(tr(self.lang, "ui.msg.totp_on"), window, cx);
                cx.notify();
            }
            Err(_) => {
                self.toast_error(tr(self.lang, "auth.2fa_invalid"), window, cx);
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
                self.toast_success(tr(self.lang, "ui.msg.totp_off"), window, cx);
                cx.notify();
            }
            Err(_) => {
                self.toast_error(tr(self.lang, "cfg.2fa_disable_hint"), window, cx);
            }
        }
    }
}

/// The row of the account section, with the setup opening under it.
pub(crate) fn render_two_factor_row(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let enabled = app.totp_ui.enabled;
    let pending = app.totp_ui.pending_setup.clone();

    let turn_on = (!enabled && pending.is_none()).then(|| {
        look.button(
            "cfg-2fa-setup",
            ButtonKind::Secondary,
            None,
            tr(lang, "ui.cfg.2fa_enable"),
        )
        .on_click(cx.listener(|this, _, window, cx| this.begin_totp_setup(window, cx)))
    });
    let hint = tr(
        lang,
        if enabled {
            "ui.cfg.on_2fa_hint"
        } else {
            "ui.cfg.off_2fa_hint"
        },
    );
    let head = h_flex()
        .w_full()
        .justify_between()
        .gap(look.px(16.0))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    look.text(text::BODY, look.ui.text, tr(lang, "ui.cfg.2fa_title"))
                        .font_semibold(),
                )
                .child(look.text(text::SUPPORT, look.ui.muted, hint)),
        )
        .children(turn_on);

    let setup = pending.map(|setup| {
        let key = setup.secret_base32.clone();
        let qr = app.totp_ui.qr_image.clone().map(|qr| {
            div()
                .p(look.px(6.0))
                .rounded(look.px(6.0))
                .bg(gpui_kit::white())
                .child(
                    img(ImageSource::Render(qr))
                        .size(look.px(172.0))
                        .object_fit(ObjectFit::Contain),
                )
        });
        h_flex()
            .w_full()
            .flex_wrap()
            .items_start()
            .gap(look.px(16.0))
            .children(qr)
            .child(
                v_flex()
                    .flex_1()
                    .min_w(look.px(260.0))
                    .gap(look.px(12.0))
                    .child(
                        look.field(
                            tr(lang, "cfg.2fa_manual_key"),
                            h_flex()
                                .gap(look.px(8.0))
                                .child(
                                    look.text(
                                        text::SUPPORT,
                                        look.ui.text,
                                        setup.formatted_secret.clone(),
                                    )
                                    .flex_1()
                                    .font_semibold(),
                                )
                                .child(
                                    look.icon_button(
                                        "cfg-2fa-copy-key",
                                        tr(lang, "ui.cfg.copy_key"),
                                        LucideIcon::Copy,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, window, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                key.clone(),
                                            ));
                                            this.toast_success(
                                                tr(this.lang, "ui.msg.key_copied"),
                                                window,
                                                cx,
                                            );
                                        },
                                    )),
                                ),
                            None,
                        ),
                    )
                    .child(look.field(
                        tr(lang, "auth.2fa_code_label"),
                        look.input(&app.totp_ui.code_input, None),
                        None,
                    ))
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap(look.px(8.0))
                            .child(
                                look.button(
                                    "cfg-2fa-confirm",
                                    ButtonKind::Primary,
                                    None,
                                    tr(lang, "cfg.2fa_confirm_btn"),
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.confirm_totp_setup(window, cx);
                                    },
                                )),
                            )
                            .child(
                                look.button(
                                    "cfg-2fa-cancel",
                                    ButtonKind::Quiet,
                                    None,
                                    tr(lang, "btn.cancel"),
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.cancel_totp_setup(window, cx);
                                    },
                                )),
                            ),
                    ),
            )
    });

    let turn_off = enabled.then(|| {
        v_flex()
            .w_full()
            .gap(look.px(6.0))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(look.px(8.0))
                    .child(
                        div()
                            .w(look.px(300.0))
                            .child(look.input(&app.totp_ui.disable_input, None).mask_toggle()),
                    )
                    .child(
                        look.button(
                            "cfg-2fa-disable",
                            ButtonKind::Secondary,
                            None,
                            tr(lang, "ui.cfg.2fa_disable"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.disable_totp(window, cx);
                        })),
                    ),
            )
            .child(look.text(text::LABEL, look.ui.dim, tr(lang, "cfg.2fa_disable_hint")))
    });

    v_flex()
        .w_full()
        .gap(look.px(12.0))
        .child(head)
        .children(setup)
        .children(turn_off)
}
