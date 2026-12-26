use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{DoClipApp, LogoutRequested};
use crate::auth::{self, USERNAME_MAX_LEN, USERNAME_MIN_LEN};
use crate::domain::{AccentColor, AuthSession};
use crate::i18n::{Lang, tr};
use crate::services::backend::DesktopBackend;
use crate::services::display::window_profile;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::{apply_theme_and_zoom, highlight};

const LOGIN_FORM_WIDTH: f32 = 292.0;

/// Returns `true` when the keystroke is a bare `F11` press (ignoring laptop `Fn` modifier).
#[must_use]
pub fn is_fullscreen_shortcut(keystroke: &Keystroke) -> bool {
    keystroke.key.eq_ignore_ascii_case("f11")
        && !keystroke.modifiers.control
        && !keystroke.modifiers.alt
        && !keystroke.modifiers.shift
        && !keystroke.modifiers.platform
}

/// Root view toggling between Auth flows (First-Time Setup / Create Account / 5 Backup Codes /
/// Login / Backup Code Recovery) and authenticated `DoClipApp`, while keeping `F11` active.
pub struct DesktopRoot {
    state: RootState,
    _keystroke_sub: Subscription,
}

enum RootState {
    Auth(LoginForm),
    App {
        app: Entity<DoClipApp>,
        backend: DesktopBackend,
        _logout: Subscription,
    },
}

#[derive(Clone)]
enum AuthMode {
    Login,
    TwoFactor {
        session: AuthSession,
    },
    Register,
    BackupCodes {
        session: AuthSession,
        codes: Vec<String>,
        copied: bool,
    },
    Recover,
}

pub struct LoginForm {
    backend: DesktopBackend,
    mode: AuthMode,
    username: Entity<InputState>,
    password: Entity<InputState>,
    totp_code: Entity<InputState>,
    backup_code: Entity<InputState>,
    remember_login: bool,
    dark: bool,
    lang: Lang,
    accent: AccentColor,
    error_msg: Option<String>,
    _subs: Vec<Subscription>,
}

impl DesktopRoot {
    pub fn new(backend: DesktopBackend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = if !auth::enabled() {
            Self::open_app(backend, AuthSession::direct_access(), false, window, cx)
        } else {
            let prefs = backend.load_prefs().unwrap_or_default();
            let users = backend.list_users().unwrap_or_default();
            let initial_mode = if !prefs.setup_completed && users.len() <= 1 {
                AuthMode::Register
            } else {
                AuthMode::Login
            };
            Self::auth_screen(backend, initial_mode, window, cx)
        };

        let weak_root = cx.weak_entity();
        let _keystroke_sub = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(root) = weak_root.upgrade() else {
                return;
            };
            if is_fullscreen_shortcut(&event.keystroke) {
                root.update(cx, |this, cx| {
                    this.toggle_fullscreen(window, cx);
                });
                cx.stop_propagation();
            } else if event.keystroke.key == "escape"
                && root.update(cx, |this, cx| this.close_top_layer(window, cx))
            {
                cx.stop_propagation();
            }
        });

        Self {
            state,
            _keystroke_sub,
        }
    }

    fn toggle_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &mut self.state {
            RootState::App { app, .. } => {
                app.update(cx, |app, cx| {
                    app.toggle_fullscreen(window, cx);
                });
            }
            RootState::Auth(form) => {
                let next = !window.is_fullscreen();
                window.toggle_fullscreen();
                form.error_msg = form
                    .backend
                    .update_prefs(|prefs| prefs.fullscreen = next)
                    .err();
                cx.notify();
            }
        }
    }

    fn exit_video_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match &self.state {
            RootState::App { app, .. } => {
                app.update(cx, |app, cx| app.exit_video_fullscreen(window, cx))
            }
            RootState::Auth(_) => false,
        }
    }

    /// What `Esc` closes: the video view first, then a dialog.
    fn close_top_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.exit_video_fullscreen(window, cx) {
            return true;
        }
        match &self.state {
            RootState::App { app, .. } => app.update(cx, |app, cx| app.close_modal(cx)),
            RootState::Auth(_) => false,
        }
    }

    fn auth_screen(
        backend: DesktopBackend,
        mode: AuthMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> RootState {
        let prefs = backend.load_prefs().unwrap_or_default();
        let dark = prefs.theme != "light";
        let lang = Lang::from_code(&prefs.lang);
        let display = window_profile(window, cx);
        apply_theme_and_zoom(dark, prefs.accent, prefs.zoom_pct, display, window, cx);
        if prefs.fullscreen && !window.is_fullscreen() {
            window.toggle_fullscreen();
        }

        let is_login = matches!(mode, AuthMode::Login);
        let saved_login = if is_login {
            backend.load_saved_login()
        } else {
            None
        };
        let remember_login = saved_login.is_some();
        let initial_user = saved_login
            .as_ref()
            .map(|s| s.username.clone())
            .unwrap_or_default();
        let initial_pass = saved_login
            .as_ref()
            .map(|s| s.password.clone())
            .unwrap_or_default();

        let username = cx.new(|cx| {
            let mut input = InputState::new(window, cx).placeholder("username (4-16 lowercase)");
            if !initial_user.is_empty() {
                input.set_value(initial_user.clone(), window, cx);
            }
            input
        });
        let password = cx.new(|cx| {
            let mut input = InputState::new(window, cx).masked(true);
            if !initial_pass.is_empty() {
                input.set_value(initial_pass.clone(), window, cx);
            }
            input
        });
        let totp_code = cx.new(|cx| InputState::new(window, cx).placeholder("123456"));
        let backup_code = cx.new(|cx| InputState::new(window, cx).placeholder("XXXX-XXXX"));

        // Live lowercase + length (max 16) normalization while typing username
        let user_change =
            cx.subscribe_in(
                &username,
                window,
                |this, input, event, window, cx| match event {
                    InputEvent::Change => {
                        let cur = input.read(cx).value().to_string();
                        let clean = auth::sanitize_username_input(&cur);
                        if clean != cur {
                            input.update(cx, |s, cx| s.set_value(clean, window, cx));
                        }
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        this.submit(window, cx);
                    }
                    _ => {}
                },
            );
        let pass_sub = cx.subscribe_in(
            &password,
            window,
            |this, _, event, window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.submit(window, cx),
                _ => {}
            },
        );
        let totp_sub = cx.subscribe_in(&totp_code, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });
        let code_sub = cx.subscribe_in(&backup_code, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });

        if is_login && remember_login {
            password.update(cx, |input, cx| input.focus(window, cx));
        } else {
            username.update(cx, |input, cx| input.focus(window, cx));
        }

        RootState::Auth(LoginForm {
            backend,
            mode,
            username,
            password,
            totp_code,
            backup_code,
            remember_login,
            dark,
            lang,
            accent: prefs.accent,
            error_msg: None,
            _subs: vec![user_change, pass_sub, totp_sub, code_sub],
        })
    }

    fn switch_mode(&mut self, next_mode: AuthMode, window: &mut Window, cx: &mut Context<Self>) {
        let RootState::Auth(form) = &mut self.state else {
            return;
        };
        form.mode = next_mode.clone();
        form.error_msg = None;
        form.totp_code
            .update(cx, |s, cx| s.set_value("", window, cx));
        form.backup_code
            .update(cx, |s, cx| s.set_value("", window, cx));
        if matches!(next_mode, AuthMode::Register) {
            form.username
                .update(cx, |s, cx| s.set_value("", window, cx));
            form.password
                .update(cx, |s, cx| s.set_value("", window, cx));
            form.username.update(cx, |s, cx| s.focus(window, cx));
        } else if matches!(next_mode, AuthMode::Login) {
            if let Some(saved) = form.backend.load_saved_login() {
                form.remember_login = true;
                form.username
                    .update(cx, |s, cx| s.set_value(saved.username, window, cx));
                form.password
                    .update(cx, |s, cx| s.set_value(saved.password, window, cx));
                form.password.update(cx, |s, cx| s.focus(window, cx));
            } else {
                form.remember_login = false;
                form.username
                    .update(cx, |s, cx| s.set_value("", window, cx));
                form.password
                    .update(cx, |s, cx| s.set_value("", window, cx));
                form.username.update(cx, |s, cx| s.focus(window, cx));
            }
        } else {
            form.password
                .update(cx, |s, cx| s.set_value("", window, cx));
            form.username.update(cx, |s, cx| s.focus(window, cx));
        }
        cx.notify();
    }

    fn open_app(
        backend: DesktopBackend,
        session: AuthSession,
        auth_enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> RootState {
        let app_backend = backend.clone();
        let app = cx.new(|cx| DoClipApp::new(app_backend, session, auth_enabled, window, cx));
        let _logout = cx.subscribe_in(&app, window, |this, _, _: &LogoutRequested, window, cx| {
            this.logout(window, cx);
        });
        RootState::App {
            app,
            backend,
            _logout,
        }
    }

    fn logout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.exit_video_fullscreen(window, cx);
        let RootState::App { backend, .. } = &self.state else {
            return;
        };
        let backend = backend.clone();
        self.state = Self::auth_screen(backend, AuthMode::Login, window, cx);
        cx.notify();
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let RootState::Auth(form) = &mut self.state else {
            return;
        };
        let dark = !form.dark;
        match form
            .backend
            .update_prefs(|prefs| prefs.theme = if dark { "dark" } else { "light" }.into())
        {
            Ok(prefs) => {
                form.dark = dark;
                let display = window_profile(window, cx);
                apply_theme_and_zoom(dark, prefs.accent, prefs.zoom_pct, display, window, cx);
            }
            Err(err) => form.error_msg = Some(err),
        }
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let RootState::Auth(form) = &mut self.state else {
            return;
        };
        let mode = form.mode.clone();
        let username = form.username.read(cx).value().to_string();
        let password = form.password.read(cx).value().to_string();
        let totp_code = form.totp_code.read(cx).value().to_string();
        let backup_code = form.backup_code.read(cx).value().to_string();
        let remember = form.remember_login;

        match mode {
            AuthMode::Login => {
                let users = form.backend.list_users().unwrap_or_default();
                if let Some(session) = auth::authenticate_with_users(&username, &password, &users) {
                    let _ = form.backend.mark_setup_completed();
                    if remember {
                        let _ = form.backend.save_saved_login(&username, &password);
                    } else {
                        let _ = form.backend.clear_saved_login();
                    }
                    if form
                        .backend
                        .is_totp_enabled(&session.username)
                        .unwrap_or(false)
                    {
                        form.error_msg = None;
                        form.totp_code.update(cx, |input, cx| {
                            input.set_value("", window, cx);
                            input.focus(window, cx);
                        });
                        form.mode = AuthMode::TwoFactor { session };
                    } else {
                        let backend = form.backend.clone();
                        self.state = Self::open_app(backend, session, true, window, cx);
                    }
                } else {
                    form.error_msg = Some(tr(form.lang, "login.invalid").to_string());
                    form.password.update(cx, |input, cx| {
                        input.set_value("", window, cx);
                        input.focus(window, cx);
                    });
                }
            }
            AuthMode::TwoFactor { session } => {
                let ok = form
                    .backend
                    .verify_user_totp_or_backup(&session.username, &totp_code)
                    .unwrap_or(false);
                if ok {
                    let backend = form.backend.clone();
                    self.state = Self::open_app(backend, session, true, window, cx);
                } else {
                    form.error_msg = Some(tr(form.lang, "auth.2fa_invalid").to_string());
                    form.totp_code.update(cx, |input, cx| {
                        input.set_value("", window, cx);
                        input.focus(window, cx);
                    });
                }
            }
            AuthMode::Register => match form.backend.register_user_account(&username, &password) {
                Ok(created) => {
                    form.error_msg = None;
                    form.mode = AuthMode::BackupCodes {
                        session: created.session,
                        codes: created.backup_codes,
                        copied: false,
                    };
                }
                Err(err) => {
                    form.error_msg = Some(err);
                }
            },
            AuthMode::Recover => {
                match form.backend.reset_password_with_backup_code(
                    &username,
                    &backup_code,
                    &password,
                ) {
                    Ok(session) => {
                        let backend = form.backend.clone();
                        self.state = Self::open_app(backend, session, true, window, cx);
                    }
                    Err(err) => {
                        form.error_msg = Some(err);
                    }
                }
            }
            AuthMode::BackupCodes { session, .. } => {
                let backend = form.backend.clone();
                self.state = Self::open_app(backend, session, true, window, cx);
            }
        }
        cx.notify();
    }
}

fn render_password_check_row(
    label: &'static str,
    met: bool,
    ok_col: Hsla,
    muted: Hsla,
) -> impl IntoElement {
    h_flex()
        .items_center()
        .gap_1p5()
        .child(
            div()
                .text_xs()
                .font_bold()
                .text_color(if met { ok_col } else { muted })
                .child(if met { "✓" } else { "○" }),
        )
        .child(
            div()
                .text_xs()
                .text_color(if met { ok_col } else { muted })
                .child(label),
        )
}

impl Render for DesktopRoot {
    #[allow(clippy::too_many_lines)]
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = match &self.state {
            RootState::App { app, .. } => return app.clone().into_any_element(),
            RootState::Auth(form) => form,
        };
        let theme = cx.theme();
        let danger = theme.danger;
        let muted = theme.muted_foreground;
        let border = theme.border;
        let sec_bg = theme.secondary;
        let dark = form.dark;
        let lang = form.lang;
        let accent = highlight(form.accent, dark).color;
        let mode = form.mode.clone();
        let cur_user = form.username.read(cx).value().to_string();
        let cur_pass = form.password.read(cx).value().to_string();
        let pw_checks = auth::evaluate_password_strength(&cur_pass);
        let user_len_ok = (USERNAME_MIN_LEN..=USERNAME_MAX_LEN).contains(&cur_user.len());
        let error_msg = form.error_msg.clone();

        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .items_center()
            .child(
                v_flex()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap_4()
                    .px_4()
                    .child(
                        v_flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                img(LOGO_ASSET_PATH)
                                    .size(px(56.))
                                    .rounded_md()
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(div().text_xl().font_bold().child(match &mode {
                                AuthMode::Login => "Login",
                                AuthMode::TwoFactor { .. } => tr(lang, "auth.2fa_title"),
                                AuthMode::Register => "Create Account",
                                AuthMode::BackupCodes { .. } => "Backup Codes",
                                AuthMode::Recover => "Recover Account",
                            })),
                    )
                    .child(match mode {
                        AuthMode::BackupCodes {
                            session,
                            codes,
                            copied,
                        } => {
                            let all_codes_text = codes.join("\n");
                            let session_enter = session.clone();
                            v_flex()
                                .w(px(LOGIN_FORM_WIDTH + 40.0))
                                .p_4()
                                .gap_3()
                                .rounded_md()
                                .border_1()
                                .border_color(accent)
                                .bg(sec_bg)
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(tr(lang, "auth.backup_codes_hint")),
                                )
                                .child(v_flex().gap_1p5().children(codes.iter().enumerate().map(
                                    |(idx, code)| {
                                        h_flex()
                                            .px_3()
                                            .py_1p5()
                                            .justify_between()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(border)
                                            .bg(theme.background)
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(format!("#{}", idx + 1)),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_bold()
                                                    .child(code.clone()),
                                            )
                                    },
                                )))
                                .child(
                                    Button::new("backup-copy-all")
                                        .outline()
                                        .w_full()
                                        .icon(IconName::Copy)
                                        .label(if copied {
                                            "✓ Copied all 5 backup codes"
                                        } else {
                                            "Copy all 5 backup codes"
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                all_codes_text.clone(),
                                            ));
                                            if let RootState::Auth(f) = &mut this.state
                                                && let AuthMode::BackupCodes { copied, .. } =
                                                    &mut f.mode
                                            {
                                                *copied = true;
                                            }
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("backup-continue")
                                        .primary()
                                        .w_full()
                                        .label("I saved my codes — Continue")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let RootState::Auth(f) = &this.state {
                                                let backend = f.backend.clone();
                                                this.state = Self::open_app(
                                                    backend,
                                                    session_enter.clone(),
                                                    true,
                                                    window,
                                                    cx,
                                                );
                                                cx.notify();
                                            }
                                        })),
                                )
                                .into_any_element()
                        }
                        AuthMode::TwoFactor { .. } => v_flex()
                            .w(px(LOGIN_FORM_WIDTH))
                            .gap_3()
                            .child(
                                div()
                                    .text_center()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(tr(lang, "auth.2fa_prompt")),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_medium()
                                            .child(tr(lang, "auth.2fa_code_label")),
                                    )
                                    .child(Input::new(&form.totp_code).id("login-totp-code")),
                            )
                            .when_some(error_msg, |col, msg| {
                                col.child(
                                    div().text_center().text_xs().text_color(danger).child(msg),
                                )
                            })
                            .child(
                                Button::new("totp-submit")
                                    .primary()
                                    .w_full()
                                    .label(tr(lang, "auth.2fa_verify"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.submit(window, cx);
                                    })),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .pt_1()
                                    .justify_center()
                                    .child(
                                        div()
                                            .id("totp-back-login")
                                            .text_xs()
                                            .text_color(muted)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(theme.foreground).underline())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.switch_mode(AuthMode::Login, window, cx);
                                            }))
                                            .child(tr(lang, "auth.2fa_back")),
                                    ),
                            )
                            .into_any_element(),
                        AuthMode::Login => {
                            let remember_checked = form.remember_login;
                            v_flex()
                                .w(px(LOGIN_FORM_WIDTH))
                                .gap_3()
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_medium()
                                                .child(tr(lang, "login.username")),
                                        )
                                        .child(Input::new(&form.username).id("login-username")),
                                )
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_medium()
                                                .child(tr(lang, "login.password")),
                                        )
                                        .child(
                                            Input::new(&form.password)
                                                .id("login-password")
                                                .mask_toggle(),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .id("login-remember-toggle")
                                        .items_center()
                                        .gap_2()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let RootState::Auth(f) = &mut this.state {
                                                f.remember_login = !f.remember_login;
                                                if !f.remember_login {
                                                    let _ = f.backend.clear_saved_login();
                                                }
                                                cx.notify();
                                            }
                                        }))
                                        .child(
                                            div()
                                                .size(px(16.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_sm()
                                                .border_1()
                                                .border_color(if remember_checked {
                                                    accent
                                                } else {
                                                    border
                                                })
                                                .bg(if remember_checked {
                                                    accent
                                                } else {
                                                    sec_bg
                                                })
                                                .text_xs()
                                                .font_bold()
                                                .text_color(if remember_checked {
                                                    gpui_kit::black()
                                                } else {
                                                    muted
                                                })
                                                .child(if remember_checked { "✓" } else { "" }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(tr(lang, "login.remember")),
                                        ),
                                )
                                .when_some(error_msg, |col, msg| {
                                    col.child(
                                        div()
                                            .text_center()
                                            .text_xs()
                                            .text_color(danger)
                                            .child(msg),
                                    )
                                })
                                .child(
                                    Button::new("login-submit")
                                        .primary()
                                        .w_full()
                                        .label("Login")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.submit(window, cx);
                                        })),
                                )
                                .child(
                                    h_flex()
                                        .w_full()
                                        .pt_1()
                                        .justify_center()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            div()
                                                .id("login-goto-register")
                                                .text_xs()
                                                .text_color(muted)
                                                .cursor_pointer()
                                                .hover(|s| {
                                                    s.text_color(theme.foreground).underline()
                                                })
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.switch_mode(
                                                        AuthMode::Register,
                                                        window,
                                                        cx,
                                                    );
                                                }))
                                                .child("Create Account"),
                                        )
                                        .child(div().text_xs().text_color(muted).child("·"))
                                        .child(
                                            div()
                                                .id("login-goto-recover")
                                                .text_xs()
                                                .text_color(muted)
                                                .cursor_pointer()
                                                .hover(|s| {
                                                    s.text_color(theme.foreground).underline()
                                                })
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.switch_mode(AuthMode::Recover, window, cx);
                                                }))
                                                .child("Recover Account"),
                                        ),
                                )
                                .into_any_element()
                        }
                        AuthMode::Register => v_flex()
                            .w(px(LOGIN_FORM_WIDTH))
                            .gap_2p5()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_medium()
                                                    .child(tr(lang, "login.username")),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(if user_len_ok {
                                                        accent
                                                    } else {
                                                        muted
                                                    })
                                                    .child(format!(
                                                        "{}/{USERNAME_MAX_LEN} (min {USERNAME_MIN_LEN}, lowercase)",
                                                        cur_user.len()
                                                    )),
                                            ),
                                    )
                                    .child(Input::new(&form.username).id("reg-username")),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_medium()
                                            .child(tr(lang, "login.password")),
                                    )
                                    .child(
                                        Input::new(&form.password)
                                            .id("reg-password")
                                            .mask_toggle(),
                                    ),
                            )
                            // Live strong-password checklist
                            .child(
                                v_flex()
                                    .p_2p5()
                                    .gap_1()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(border)
                                    .bg(sec_bg)
                                    .child(render_password_check_row(
                                        "At least 8 characters",
                                        pw_checks.min_len,
                                        accent,
                                        muted,
                                    ))
                                    .child(render_password_check_row(
                                        "1 uppercase letter (A-Z)",
                                        pw_checks.has_upper,
                                        accent,
                                        muted,
                                    ))
                                    .child(render_password_check_row(
                                        "1 lowercase letter (a-z)",
                                        pw_checks.has_lower,
                                        accent,
                                        muted,
                                    ))
                                    .child(render_password_check_row(
                                        "1 number (0-9)",
                                        pw_checks.has_digit,
                                        accent,
                                        muted,
                                    ))
                                    .child(render_password_check_row(
                                        "1 special character (!@#$...)",
                                        pw_checks.has_special,
                                        accent,
                                        muted,
                                    )),
                            )
                            .when_some(error_msg, |col, msg| {
                                col.child(
                                    div().text_center().text_xs().text_color(danger).child(msg),
                                )
                            })
                            .child(
                                Button::new("reg-submit")
                                    .primary()
                                    .w_full()
                                    .label("Create Account")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.submit(window, cx);
                                    })),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .pt_1()
                                    .justify_center()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .id("reg-goto-login")
                                            .text_xs()
                                            .text_color(muted)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(theme.foreground).underline())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.switch_mode(AuthMode::Login, window, cx);
                                            }))
                                            .child("Login"),
                                    )
                                    .child(div().text_xs().text_color(muted).child("·"))
                                    .child(
                                        div()
                                            .id("reg-goto-recover")
                                            .text_xs()
                                            .text_color(muted)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(theme.foreground).underline())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.switch_mode(AuthMode::Recover, window, cx);
                                            }))
                                            .child("Recover Account"),
                                    ),
                            )
                            .into_any_element(),
                        AuthMode::Recover => v_flex()
                            .w(px(LOGIN_FORM_WIDTH))
                            .gap_2p5()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_medium()
                                            .child(tr(lang, "login.username")),
                                    )
                                    .child(Input::new(&form.username).id("rec-username")),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_sm().font_medium().child("Backup Code"))
                                    .child(Input::new(&form.backup_code).id("rec-code")),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_sm().font_medium().child("New Strong Password"))
                                    .child(
                                        Input::new(&form.password)
                                            .id("rec-password")
                                            .mask_toggle(),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .p_2p5()
                                    .gap_1()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(border)
                                    .bg(sec_bg)
                                    .child(render_password_check_row(
                                        "At least 8 characters",
                                        pw_checks.min_len,
                                        accent,
                                        muted,
                                    ))
                                    .child(render_password_check_row(
                                        "1 uppercase (A-Z) · 1 lowercase (a-z)",
                                        pw_checks.has_upper && pw_checks.has_lower,
                                        accent,
                                        muted,
                                    ))
                                    .child(render_password_check_row(
                                        "1 number (0-9) · 1 special (!@#$...)",
                                        pw_checks.has_digit && pw_checks.has_special,
                                        accent,
                                        muted,
                                    )),
                            )
                            .when_some(error_msg, |col, msg| {
                                col.child(
                                    div().text_center().text_xs().text_color(danger).child(msg),
                                )
                            })
                            .child(
                                Button::new("rec-submit")
                                    .primary()
                                    .w_full()
                                    .label("Recover Account")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.submit(window, cx);
                                    })),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .pt_1()
                                    .justify_center()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .id("rec-goto-login")
                                            .text_xs()
                                            .text_color(muted)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(theme.foreground).underline())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.switch_mode(AuthMode::Login, window, cx);
                                            }))
                                            .child("Login"),
                                    )
                                    .child(div().text_xs().text_color(muted).child("·"))
                                    .child(
                                        div()
                                            .id("rec-goto-register")
                                            .text_xs()
                                            .text_color(muted)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(theme.foreground).underline())
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.switch_mode(
                                                    AuthMode::Register,
                                                    window,
                                                    cx,
                                                );
                                            }))
                                            .child("Create Account"),
                                    ),
                            )
                            .into_any_element(),
                    }),
            )
            .child(
                v_flex()
                    .items_center()
                    .gap_1()
                    .pb_4()
                    .child(
                        Button::new("login-theme")
                            .ghost()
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
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("Build {}", env!("CARGO_PKG_VERSION"))),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::is_fullscreen_shortcut;
    use gpui_kit::{Keystroke, Modifiers};

    #[test]
    fn f11_matches_fullscreen_shortcut_without_modifiers() {
        let bare = Keystroke::parse("f11").expect("parse f11");
        assert!(is_fullscreen_shortcut(&bare));

        let with_fn = Keystroke {
            modifiers: Modifiers {
                function: true,
                ..Modifiers::default()
            },
            ..bare
        };
        assert!(is_fullscreen_shortcut(&with_fn));
    }

    #[test]
    fn modified_or_other_keys_do_not_trigger_fullscreen_shortcut() {
        for combo in ["ctrl-f11", "alt-f11", "shift-f11", "f12", "escape"] {
            let ks = Keystroke::parse(combo).expect("parse keystroke");
            assert!(
                !is_fullscreen_shortcut(&ks),
                "unexpected fullscreen match for {combo}"
            );
        }
    }
}
