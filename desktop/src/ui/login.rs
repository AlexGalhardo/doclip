use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{LogoutRequested, MemeVaultApp, apply_ui_zoom};
use crate::auth;
use crate::domain::AuthSession;
use crate::services::backend::DesktopBackend;
use crate::ui::assets::LOGO_ASSET_PATH;

const LOGIN_WIDTH: f32 = 340.0;

/// Root view toggling between Login screen and authenticated `MemeVaultApp`.
pub enum DesktopRoot {
    Login(LoginForm),
    App {
        app: Entity<MemeVaultApp>,
        backend: DesktopBackend,
        _logout: Subscription,
    },
}

pub struct LoginForm {
    backend: DesktopBackend,
    username: Entity<InputState>,
    password: Entity<InputState>,
    dark: bool,
    invalid: bool,
    _subs: Vec<Subscription>,
}

fn apply_theme(dark: bool, window: &mut Window, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        Some(window),
        cx,
    );
}

impl DesktopRoot {
    pub fn new(backend: DesktopBackend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        if !auth::enabled() {
            return Self::open_app(backend, AuthSession::direct_access(), false, window, cx);
        }
        Self::login_screen(backend, window, cx)
    }

    fn login_screen(backend: DesktopBackend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prefs = backend.load_prefs().unwrap_or_default();
        let dark = prefs.theme != "light";
        apply_theme(dark, window, cx);
        apply_ui_zoom(prefs.zoom_pct, window, cx);
        if prefs.fullscreen && !window.is_fullscreen() {
            window.toggle_fullscreen();
        }

        let username = cx.new(|cx| {
            let mut input = InputState::new(window, cx).placeholder("usuário (ex.: alex)");
            input.set_value("alex", window, cx);
            input
        });
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("digite sua senha")
                .masked(true)
        });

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

        Self::Login(LoginForm {
            backend,
            username,
            password,
            dark,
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
    ) -> Self {
        let app_backend = backend.clone();
        let app = cx.new(|cx| MemeVaultApp::new(app_backend, session, auth_enabled, window, cx));
        let _logout = cx.subscribe_in(&app, window, |this, _, _: &LogoutRequested, window, cx| {
            this.logout(window, cx);
        });
        Self::App {
            app,
            backend,
            _logout,
        }
    }

    fn logout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Self::App { backend, .. } = self else {
            return;
        };
        let backend = backend.clone();
        *self = Self::login_screen(backend, window, cx);
        cx.notify();
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Self::Login(form) = self else { return };
        form.dark = !form.dark;
        apply_theme(form.dark, window, cx);
        let mut prefs = form.backend.load_prefs().unwrap_or_default();
        prefs.theme = if form.dark {
            "dark".into()
        } else {
            "light".into()
        };
        let _ = form.backend.save_prefs(&prefs);
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Self::Login(form) = self else { return };
        let users = form.backend.list_users().unwrap_or_default();
        let username = form.username.read(cx).value().to_string();
        let password = form.password.read(cx).value().to_string();

        if let Some(session) = auth::authenticate_with_users(&username, &password, &users) {
            let backend = form.backend.clone();
            *self = Self::open_app(backend, session, true, window, cx);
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
        let form = match self {
            Self::App { app, .. } => return app.clone().into_any_element(),
            Self::Login(form) => form,
        };
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let danger = theme.danger;
        let dark = form.dark;

        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .items_center()
            .justify_center()
            .p_6()
            .child(
                v_flex()
                    .w(px(LOGIN_WIDTH))
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.secondary)
                    .child(
                        v_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                img(LOGO_ASSET_PATH)
                                    .size(px(72.))
                                    .rounded_xl()
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(div().text_xl().font_bold().child("MemeVault"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("Hub de vídeos curtos, memes e edição rápida"),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_xs().font_semibold().child("Usuário"))
                                    .child(Input::new(&form.username)),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_xs().font_semibold().child("Senha"))
                                    .child(Input::new(&form.password).mask_toggle()),
                            )
                            .when(form.invalid, |el| {
                                el.child(
                                    div().text_xs().text_color(danger).child(
                                        "Usuário ou senha incorretos. (Padrão: alex / alex123)",
                                    ),
                                )
                            })
                            .child(
                                Button::new("login-submit")
                                    .primary()
                                    .w_full()
                                    .label("Entrar no MemeVault")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.submit(window, cx);
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .pt_2()
                            .border_t_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("Build {}", crate::BUILD_DISPLAY)),
                            )
                            .child(
                                Button::new("login-theme")
                                    .ghost()
                                    .small()
                                    .icon(if dark { IconName::Sun } else { IconName::Moon })
                                    .label(if dark { "Claro" } else { "Escuro" })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.toggle_theme(window, cx);
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
