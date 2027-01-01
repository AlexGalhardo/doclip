use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{DoClipApp, LogoutRequested};
use crate::auth::{self, USERNAME_MAX_LEN, USERNAME_MIN_LEN};
use crate::design::text;
use crate::domain::{AccentColor, AuthSession, DisplayProfile};
use crate::i18n::{Lang, tr};
use crate::services::backend::DesktopBackend;
use crate::services::display::window_profile;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::{Ui, apply_theme_and_zoom};
use crate::ui::components::{ButtonKind, Look, Tone};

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
    Auth(Box<LoginForm>),
    App {
        app: Entity<DoClipApp>,
        backend: Box<DesktopBackend>,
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
    zoom_pct: u16,
    /// What the text sizes were last set for, to set them again when the window changes.
    display: DisplayProfile,
    error_msg: Option<String>,
    /// No account exists yet, so there is nothing to sign in to or recover.
    first_run: bool,
    _subs: Vec<Subscription>,
}

impl DesktopRoot {
    pub fn new(backend: DesktopBackend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = if !auth::enabled() {
            Self::open_app(backend, AuthSession::direct_access(), false, window, cx)
        } else {
            // A read that fails is not a first run: it opens sign-in.
            let first_run = backend.list_users().is_ok_and(|users| users.is_empty());
            let initial_mode = if first_run {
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
            let mut input = InputState::new(window, cx).placeholder(tr(lang, "login.username"));
            if !initial_user.is_empty() {
                input.set_value(initial_user.clone(), window, cx);
            }
            input
        });
        let password = cx.new(|cx| {
            let mut input = InputState::new(window, cx)
                .placeholder(tr(lang, "login.password"))
                .masked(true);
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

        // Account creation is only opened this way when there is no account.
        let first_run = matches!(mode, AuthMode::Register);
        RootState::Auth(Box::new(LoginForm {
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
            zoom_pct: prefs.zoom_pct,
            display,
            error_msg: None,
            first_run,
            _subs: vec![user_change, pass_sub, totp_sub, code_sub],
        }))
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
            backend: Box::new(backend),
            _logout,
        }
    }

    fn logout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.exit_video_fullscreen(window, cx);
        let RootState::App { backend, .. } = &self.state else {
            return;
        };
        let backend = DesktopBackend::clone(backend);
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
            AuthMode::Register if refused_fields(form.lang, &username, &password).is_some() => {
                form.error_msg = refused_fields(form.lang, &username, &password);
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
                    form.error_msg = Some(account_error(form.lang, &err));
                }
            },
            AuthMode::Recover if refused_fields(form.lang, &username, &password).is_some() => {
                form.error_msg = refused_fields(form.lang, &username, &password);
            }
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
                        form.error_msg = Some(account_error(form.lang, &err));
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

/// What went wrong with an account, in the language of the screen.
fn account_error(lang: Lang, error: &str) -> String {
    let key = if error.contains("already taken") {
        "ui.auth.name_taken"
    } else if error.contains("backup code") {
        "ui.auth.recover_failed"
    } else {
        return error.to_string();
    };
    tr(lang, key).to_string()
}

/// Why a new name and password cannot be used yet, checked before asking the database.
fn refused_fields(lang: Lang, username: &str, password: &str) -> Option<String> {
    if auth::validate_username(username).is_err() {
        return Some(username_hint(lang));
    }
    (!auth::evaluate_password_strength(password).is_strong())
        .then(|| tr(lang, "ui.auth.password_rules").to_string())
}

fn username_hint(lang: Lang) -> String {
    tr(lang, "ui.auth.username_hint")
        .replace("{min}", &USERNAME_MIN_LEN.to_string())
        .replace("{max}", &USERNAME_MAX_LEN.to_string())
}

fn password_rules(look: Look, lang: Lang, password: &str) -> Div {
    let checks = auth::evaluate_password_strength(password);
    let rules = [
        ("ui.auth.rule_length", checks.min_len),
        ("ui.auth.rule_upper", checks.has_upper),
        ("ui.auth.rule_lower", checks.has_lower),
        ("ui.auth.rule_digit", checks.has_digit),
        ("ui.auth.rule_special", checks.has_special),
    ];
    v_flex()
        .gap(look.px(4.0))
        .children(rules.into_iter().map(|(key, met)| {
            let ink = if met { look.ui.ok } else { look.ui.muted };
            h_flex()
                .gap(look.px(8.0))
                .child(
                    Icon::new(if met {
                        LucideIcon::CircleCheck
                    } else {
                        LucideIcon::Circle
                    })
                    .size(look.px(16.0))
                    .text_color(ink),
                )
                .child(look.text(text::LABEL, ink, tr(lang, key)))
        }))
}

/// A link under a form, reachable by keyboard.
fn link(
    look: Look,
    id: &'static str,
    label: &'static str,
    mode: AuthMode,
    cx: &mut Context<DesktopRoot>,
) -> Button {
    look.button(id, ButtonKind::Quiet, None, label)
        .px(look.px(4.0))
        .text_size(look.font(text::SUPPORT))
        .text_color(look.ui.accent)
        .on_click(cx.listener(move |this, _, window, cx| {
            this.switch_mode(mode.clone(), window, cx);
        }))
}

fn submit_button(
    look: Look,
    id: &'static str,
    label: &'static str,
    cx: &mut Context<DesktopRoot>,
) -> Button {
    look.button(id, ButtonKind::Primary, None, label)
        .w_full()
        .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)))
}

impl DesktopRoot {
    /// The title, the note and the fields of the current step.
    fn render_auth_step(
        &self,
        form: &LoginForm,
        look: Look,
        cx: &mut Context<Self>,
    ) -> (String, String, Div) {
        let lang = form.lang;
        let field = |key: &'static str, control: Input, hint: Option<SharedString>| {
            look.field(tr(lang, key), control, hint)
        };
        let error = form
            .error_msg
            .clone()
            .map(|message| look.status_bar(Tone::Error, message, None));
        let column = v_flex().w_full().gap(look.px(16.0));

        match &form.mode {
            AuthMode::Login => {
                let remember = look
                    .checkbox(
                        "login-remember-toggle",
                        tr(lang, "login.remember"),
                        form.remember_login,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let RootState::Auth(f) = &mut this.state {
                            f.remember_login = !f.remember_login;
                            if !f.remember_login {
                                let _ = f.backend.clear_saved_login();
                            }
                            cx.notify();
                        }
                    }));
                let body = column
                    .child(field(
                        "login.username",
                        look.input(&form.username, Some(LucideIcon::User))
                            .id("login-username"),
                        None,
                    ))
                    .child(field(
                        "login.password",
                        look.input(&form.password, Some(LucideIcon::Lock))
                            .id("login-password")
                            .mask_toggle(),
                        None,
                    ))
                    .child(remember)
                    .children(error)
                    .child(submit_button(
                        look,
                        "login-submit",
                        tr(lang, "ui.auth.sign_in"),
                        cx,
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .child(link(
                                look,
                                "login-goto-register",
                                tr(lang, "ui.auth.create"),
                                AuthMode::Register,
                                cx,
                            ))
                            .child(link(
                                look,
                                "login-goto-recover",
                                tr(lang, "ui.auth.forgot"),
                                AuthMode::Recover,
                                cx,
                            )),
                    );
                (
                    tr(lang, "ui.auth.sign_in_title").to_string(),
                    String::new(),
                    body,
                )
            }
            AuthMode::TwoFactor { .. } => {
                let body = column
                    .child(field(
                        "auth.2fa_code_label",
                        look.input(&form.totp_code, None).id("login-totp-code"),
                        None,
                    ))
                    .children(error)
                    .child(submit_button(
                        look,
                        "totp-submit",
                        tr(lang, "auth.2fa_verify"),
                        cx,
                    ))
                    .child(h_flex().child(link(
                        look,
                        "totp-back-login",
                        tr(lang, "ui.auth.back"),
                        AuthMode::Login,
                        cx,
                    )));
                (
                    tr(lang, "auth.2fa_title").to_string(),
                    tr(lang, "auth.2fa_prompt").to_string(),
                    body,
                )
            }
            AuthMode::Register => {
                let password = form.password.read(cx).value().to_string();
                let body = column
                    .child(field(
                        "login.username",
                        look.input(&form.username, Some(LucideIcon::User))
                            .id("reg-username"),
                        Some(username_hint(lang).into()),
                    ))
                    .child(field(
                        "login.password",
                        look.input(&form.password, Some(LucideIcon::Lock))
                            .id("reg-password")
                            .mask_toggle(),
                        None,
                    ))
                    .child(password_rules(look, lang, &password))
                    .children(error)
                    .child(submit_button(
                        look,
                        "reg-submit",
                        tr(lang, "ui.auth.create"),
                        cx,
                    ))
                    .when(!form.first_run, |col| {
                        col.child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .child(link(
                                    look,
                                    "reg-goto-login",
                                    tr(lang, "ui.auth.back"),
                                    AuthMode::Login,
                                    cx,
                                ))
                                .child(link(
                                    look,
                                    "reg-goto-recover",
                                    tr(lang, "ui.auth.forgot"),
                                    AuthMode::Recover,
                                    cx,
                                )),
                        )
                    });
                (
                    tr(lang, "ui.auth.create_title").to_string(),
                    String::new(),
                    body,
                )
            }
            AuthMode::Recover => {
                let password = form.password.read(cx).value().to_string();
                let body = column
                    .child(field(
                        "login.username",
                        look.input(&form.username, Some(LucideIcon::User))
                            .id("rec-username"),
                        None,
                    ))
                    .child(field(
                        "ui.auth.backup_code",
                        look.input(&form.backup_code, None).id("rec-code"),
                        None,
                    ))
                    .child(field(
                        "ui.auth.new_password",
                        look.input(&form.password, Some(LucideIcon::Lock))
                            .id("rec-password")
                            .mask_toggle(),
                        None,
                    ))
                    .child(password_rules(look, lang, &password))
                    .children(error)
                    .child(submit_button(
                        look,
                        "rec-submit",
                        tr(lang, "ui.auth.recover"),
                        cx,
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .child(link(
                                look,
                                "rec-goto-login",
                                tr(lang, "ui.auth.back"),
                                AuthMode::Login,
                                cx,
                            ))
                            .child(link(
                                look,
                                "rec-goto-register",
                                tr(lang, "ui.auth.create"),
                                AuthMode::Register,
                                cx,
                            )),
                    );
                (
                    tr(lang, "ui.auth.recover_title").to_string(),
                    tr(lang, "ui.auth.recover_note").to_string(),
                    body,
                )
            }
            AuthMode::BackupCodes { codes, copied, .. } => {
                let all = codes.join("\n");
                let list = v_flex()
                    .w_full()
                    .p(look.px(16.0))
                    .gap(look.px(6.0))
                    .rounded(look.px(6.0))
                    .border_1()
                    .border_color(look.ui.line)
                    .bg(look.ui.card)
                    .children(codes.iter().map(|code| {
                        look.text(text::BODY, look.ui.text, code.clone())
                            .font_family("Consolas")
                    }));
                let copy = look
                    .button(
                        "backup-copy-all",
                        ButtonKind::Secondary,
                        Some(if *copied {
                            LucideIcon::Check
                        } else {
                            LucideIcon::Copy
                        }),
                        tr(
                            lang,
                            if *copied {
                                "ui.auth.copied_codes"
                            } else {
                                "ui.auth.copy_codes"
                            },
                        ),
                    )
                    .w_full()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(all.clone()));
                        if let RootState::Auth(f) = &mut this.state
                            && let AuthMode::BackupCodes { copied, .. } = &mut f.mode
                        {
                            *copied = true;
                        }
                        cx.notify();
                    }));
                let body = column.child(list).child(copy).child(submit_button(
                    look,
                    "backup-continue",
                    tr(lang, "ui.auth.enter"),
                    cx,
                ));
                (
                    tr(lang, "ui.auth.codes_title").to_string(),
                    tr(lang, "ui.auth.codes_hint").to_string(),
                    body,
                )
            }
        }
    }
}

impl Render for DesktopRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = match &mut self.state {
            RootState::App { app, .. } => return app.clone().into_any_element(),
            RootState::Auth(form) => form,
        };
        let display = window_profile(window, cx);
        if display != form.display {
            form.display = display;
            apply_theme_and_zoom(form.dark, form.accent, form.zoom_pct, display, window, cx);
        }
        let RootState::Auth(form) = &self.state else {
            return Empty.into_any_element();
        };
        let view = display.view(form.zoom_pct, false);
        let look = Look::new(Ui::new(form.dark, form.accent), view.unit);
        let lang = form.lang;
        let dark = form.dark;
        let (title, note, body) = self.render_auth_step(form, look, cx);

        let theme = look
            .button(
                "login-theme",
                ButtonKind::Quiet,
                Some(if dark {
                    LucideIcon::Sun
                } else {
                    LucideIcon::Moon
                }),
                tr(lang, if dark { "theme.light" } else { "theme.dark" }),
            )
            .on_click(cx.listener(|this, _, window, cx| this.toggle_theme(window, cx)));
        let is_fullscreen = window.is_fullscreen();
        let fullscreen_btn = look
            .icon_button(
                "auth-fullscreen-window",
                tr(
                    lang,
                    if is_fullscreen {
                        "player.exit_fullscreen"
                    } else {
                        "player.fullscreen"
                    },
                ),
                if is_fullscreen {
                    LucideIcon::Minimize2
                } else {
                    LucideIcon::Maximize
                },
            )
            .border_1()
            .border_color(look.ui.line)
            .bg(look.ui.card)
            .on_click(cx.listener(|this, _, window, cx| this.toggle_fullscreen(window, cx)));
        let top_bar = h_flex()
            .w_full()
            .flex_shrink_0()
            .justify_end()
            .pt(look.px(16.0))
            .child(fullscreen_btn);
        let footer = h_flex()
            .w(look.px(400.0))
            .max_w_full()
            .flex_shrink_0()
            .justify_between()
            .py(look.px(12.0))
            .child(theme)
            .child(look.text(
                text::LABEL,
                look.ui.dim,
                format!("DoClip {}", env!("CARGO_PKG_VERSION")),
            ));
        v_flex()
            .size_full()
            .bg(look.ui.bg)
            .text_color(look.ui.text)
            .items_center()
            .px(look.px(24.0))
            .child(top_bar)
            .child(
                v_flex()
                    .id("auth-form")
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .items_center()
                    .child(
                        v_flex()
                            .w(look.px(400.0))
                            .max_w_full()
                            .my_auto()
                            .flex_shrink_0()
                            .py(look.px(24.0))
                            .gap(look.px(12.0))
                            .child(
                                v_flex()
                                    .w_full()
                                    .items_center()
                                    .text_center()
                                    .gap(look.px(12.0))
                                    .child(
                                        img(LOGO_ASSET_PATH)
                                            .size(look.px(56.0))
                                            .object_fit(ObjectFit::Contain),
                                    )
                                    .child(look.text(text::TITLE, look.ui.text, title).font_bold())
                                    .when(!note.is_empty(), |header| {
                                        header.child(look.text(text::SUPPORT, look.ui.muted, note))
                                    }),
                            )
                            .child(body.pt(look.px(8.0))),
                    ),
            )
            .child(footer)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{account_error, is_fullscreen_shortcut, refused_fields};
    use crate::i18n::Lang;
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

    #[test]
    fn account_problems_are_told_in_the_language_of_the_screen() {
        let taken = account_error(Lang::Pt, "Username '@ana' is already taken.");
        assert!(!taken.is_empty() && !taken.contains("taken"), "{taken}");
        assert_eq!(account_error(Lang::Pt, "disk full"), "disk full");

        assert!(refused_fields(Lang::En, "ab", "Str0ng!pass").is_some());
        assert!(refused_fields(Lang::En, "maria", "weak").is_some());
        assert_eq!(refused_fields(Lang::En, "maria", "Str0ng!pass"), None);
    }
}
