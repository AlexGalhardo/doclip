use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, IconName, Sizable as _, StyledExt as _, v_flex};
use gpui_kit::*;

use super::{DoClipApp, LogoutRequested};
use crate::auth;
use crate::domain::AuthSession;
use crate::i18n::{Lang, tr};
use crate::services::backend::DesktopBackend;
use crate::ui::assets::LOGO_ASSET_PATH;
use crate::ui::common::apply_theme_and_zoom;

const LOGIN_FORM_WIDTH: f32 = 280.0;

/// Returns `true` when the keystroke is a bare `F11` press (ignoring laptop `Fn` modifier).
#[must_use]
pub fn is_fullscreen_shortcut(keystroke: &Keystroke) -> bool {
    keystroke.key.eq_ignore_ascii_case("f11")
        && !keystroke.modifiers.control
        && !keystroke.modifiers.alt
        && !keystroke.modifiers.shift
        && !keystroke.modifiers.platform
}

/// Root view toggling between flat Login screen (Patrimonio style) and authenticated `DoClipApp`,
/// while keeping the global `F11` fullscreen shortcut active across the whole desktop window.
pub struct DesktopRoot {
    state: RootState,
    _keystroke_sub: Subscription,
}

enum RootState {
    Login(LoginForm),
    App {
        app: Entity<DoClipApp>,
        backend: DesktopBackend,
        _logout: Subscription,
    },
}

pub struct LoginForm {
    backend: DesktopBackend,
    username: Entity<InputState>,
    password: Entity<InputState>,
    dark: bool,
    lang: Lang,
    invalid: bool,
    _subs: Vec<Subscription>,
}

impl DesktopRoot {
    pub fn new(backend: DesktopBackend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = if !auth::enabled() {
            Self::open_app(backend, AuthSession::direct_access(), false, window, cx)
        } else {
            Self::login_screen(backend, window, cx)
        };

        let weak_root = cx.weak_entity();
        let _keystroke_sub = cx.intercept_keystrokes(move |event, window, cx| {
            if !is_fullscreen_shortcut(&event.keystroke) {
                return;
            }
            if let Some(root) = weak_root.upgrade() {
                root.update(cx, |this, cx| {
                    this.toggle_fullscreen(window, cx);
                });
                cx.stop_propagation();
            }
        });

        Self {
            state,
            _keystroke_sub,
        }
    }

    fn toggle_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &self.state {
            RootState::App { app, .. } => {
                app.update(cx, |app, cx| {
                    app.toggle_fullscreen(window, cx);
                });
            }
            RootState::Login(form) => {
                let next = !window.is_fullscreen();
                window.toggle_fullscreen();
                let mut prefs = form.backend.load_prefs().unwrap_or_default();
                prefs.fullscreen = next;
                let _ = form.backend.save_prefs(&prefs);
                cx.notify();
            }
        }
    }

    fn login_screen(
        backend: DesktopBackend,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> RootState {
        let prefs = backend.load_prefs().unwrap_or_default();
        let dark = prefs.theme != "light";
        let lang = Lang::from_code(&prefs.lang);
        apply_theme_and_zoom(dark, prefs.zoom_pct, window, cx);
        if prefs.fullscreen && !window.is_fullscreen() {
            window.toggle_fullscreen();
        }

        let username = cx.new(|cx| {
            let mut input = InputState::new(window, cx).placeholder("alex");
            input.set_value("alex", window, cx);
            input
        });
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));

        let submit_sub = cx.subscribe_in(&password, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });
        let user_enter = cx.subscribe_in(&username, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });

        password.update(cx, |input, cx| {
            input.focus(window, cx);
        });

        RootState::Login(LoginForm {
            backend,
            username,
            password,
            dark,
            lang,
            invalid: false,
            _subs: vec![submit_sub, user_enter],
        })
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
        let RootState::App { backend, .. } = &self.state else {
            return;
        };
        let backend = backend.clone();
        self.state = Self::login_screen(backend, window, cx);
        cx.notify();
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let RootState::Login(form) = &mut self.state else {
            return;
        };
        form.dark = !form.dark;
        let mut prefs = form.backend.load_prefs().unwrap_or_default();
        apply_theme_and_zoom(form.dark, prefs.zoom_pct, window, cx);
        prefs.theme = if form.dark {
            "dark".into()
        } else {
            "light".into()
        };
        let _ = form.backend.save_prefs(&prefs);
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let RootState::Login(form) = &mut self.state else {
            return;
        };
        let users = form.backend.list_users().unwrap_or_default();
        let username = form.username.read(cx).value().to_string();
        let password = form.password.read(cx).value().to_string();

        if let Some(session) = auth::authenticate_with_users(&username, &password, &users) {
            let backend = form.backend.clone();
            self.state = Self::open_app(backend, session, true, window, cx);
        } else {
            form.invalid = true;
            form.password.update(cx, |input, cx| {
                input.set_value("", window, cx);
                input.focus(window, cx);
            });
        }
        cx.notify();
    }
}

impl Render for DesktopRoot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = match &self.state {
            RootState::App { app, .. } => return app.clone().into_any_element(),
            RootState::Login(form) => form,
        };
        let theme = cx.theme();
        let danger = theme.danger;
        let dark = form.dark;
        let lang = form.lang;

        // Flat login layout directly on background (no card box, no subtitle — Patrimonio pattern)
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
                    .gap_5()
                    .px_4()
                    .child(
                        v_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                img(LOGO_ASSET_PATH)
                                    .size(px(80.))
                                    .rounded_xl()
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(div().text_xl().font_bold().child("DoClip")),
                    )
                    .child(
                        v_flex()
                            .w(px(LOGIN_FORM_WIDTH))
                            .gap_3p5()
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
                                div()
                                    .h_4()
                                    .text_center()
                                    .text_xs()
                                    .text_color(danger)
                                    .child(if form.invalid {
                                        tr(lang, "login.invalid")
                                    } else {
                                        ""
                                    }),
                            )
                            .child(
                                Button::new("login-submit")
                                    .primary()
                                    .w_full()
                                    .label(tr(lang, "login.submit"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.submit(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .items_center()
                    .gap_1()
                    .pb_5()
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
                            .text_color(theme.muted_foreground)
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
