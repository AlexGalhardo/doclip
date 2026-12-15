use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::services::backend::reveal_in_explorer;
use crate::services::updater::{
    self, GITHUB_RELEASE_UPGRADE_ENABLED, GITHUB_REPO, UpdateCheckResult,
};
use crate::ui::MemeVaultApp;
use crate::ui::common::{
    amber_text, emerald_soft, emerald_text, indigo, indigo_soft, red_soft, red_text,
};

pub fn render_configuracoes_page(
    app: &MemeVaultApp,
    cx: &mut Context<MemeVaultApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    let dark = app.dark;
    let card_bg = theme.secondary;
    let subtle_bg = theme.background;
    let border = theme.border;
    let muted = theme.muted_foreground;
    let session_delete_enabled = app.session_delete_enabled;
    let auto_upgrade = app.auto_upgrade;
    let danger = theme.danger;
    let update_dirs = updater::candidate_update_dirs();
    let local_dir_label = update_dirs
        .first()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "pasta do executável".to_string());
    let update_check = app.update_check.clone();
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

    v_flex()
        .w_full()
        .max_w(px(920.))
        .gap_5()
        // 1. Proteção contra exclusão nesta sessão (padrão Patrimonio: disabled default)
        .child(
            v_flex()
                .p_5()
                .rounded_xl()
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
                                                emerald_text(dark)
                                            }),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_semibold()
                                                .child("Deletar itens nessa sessão?"),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Desativado por padrão ao iniciar o programa para evitar exclusões acidentais de vídeos, áudios ou pastas (vaults). Ative somente quando precisar excluir itens."),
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
                                    emerald_soft(dark)
                                })
                                .text_xs()
                                .font_semibold()
                                .text_color(if session_delete_enabled {
                                    red_text(dark)
                                } else {
                                    emerald_text(dark)
                                })
                                .child(if session_delete_enabled {
                                    "Enabled · Exclusão liberada"
                                } else {
                                    "Disabled · Protegido"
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
                                "Desativar exclusão nesta sessão"
                            } else {
                                "Ativar exclusão nesta sessão"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_session_delete(cx);
                            })),
                    ),
                ),
        )
        // 2. Atualizações do aplicativo (Auto-upgrade — padrão Patrimonio)
        .child(
            v_flex()
                .p_5()
                .rounded_xl()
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
                                                .child("Atualizações do aplicativo (Auto-upgrade)"),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Verifica automaticamente novas builds locais na pasta do launcher ao iniciar o sistema e remove executáveis/APKs obsoletos."),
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
                                    "Auto-upgrade: Ativado"
                                } else {
                                    "Auto-upgrade: Desativado"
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
                                    "Desativar auto-upgrade"
                                } else {
                                    "Ativar auto-upgrade"
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_auto_upgrade(cx);
                                })),
                        )
                        .child(
                            Button::new("cfg-check-updates")
                                .primary()
                                .icon(IconName::RefreshCw)
                                .label("Verificar atualizações")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.check_for_updates(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(subtle_bg)
                        .border_1()
                        .border_color(border)
                        .gap_1()
                        .child(
                            div().text_xs().text_color(muted).child(format!(
                                "Verificação local: Ativa · Pasta monitorada: {local_dir_label}"
                            )),
                        )
                        .child(
                            div().text_xs().text_color(muted).child(
                                if GITHUB_RELEASE_UPGRADE_ENABLED {
                                    format!("GitHub Releases ({GITHUB_REPO}): Ativado")
                                } else {
                                    format!(
                                        "GitHub Releases ({GITHUB_REPO}): Desativado (repositório privado — upgrade apenas local)"
                                    )
                                },
                            ),
                        ),
                )
                .when_some(update_error, |card, err| {
                    card.child(div().text_xs().text_color(danger).child(err))
                })
                .when_some(update_check, |card, result| match result {
                    UpdateCheckResult::Available(update) => {
                        let update_for_btn = update.clone();
                        card.child(
                            h_flex()
                                .p_3()
                                .rounded_lg()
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
                                                    "Nova versão local disponível: Build {}",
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
                                        .label("Atualizar e reiniciar agora")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.apply_local_update(update_for_btn.clone(), cx);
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
                            .text_color(emerald_text(dark))
                            .child(format!(
                                "Sistema atualizado (Build {current_display}). Nenhuma build mais recente encontrada em {scanned_dir}."
                            )),
                    ),
                }),
        )
        // 2. Aparência, Tela Cheia e Zoom Geral (padrão Patrimonio)
        .child(
            v_flex()
                .p_5()
                .rounded_xl()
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
                                .child(div().text_base().font_semibold().child("Aparência e tela"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!(
                                            "Usuário: @{} · Build {}",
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
                                            "Usar tema claro"
                                        } else {
                                            "Usar tema escuro"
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
                                            "Sair da tela cheia"
                                        } else {
                                            "Entrar em tela cheia"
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
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .pt_3()
                        .border_t_1()
                        .border_color(border)
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(div().text_sm().font_medium().child("Zoom geral da interface"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Ajuste a escala geral em -20%, padrão (100%) ou +20%."),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .children(
                                    [
                                        (80_u16, "cfg-zoom-80", "-20% (80%)"),
                                        (100_u16, "cfg-zoom-100", "Padrão (100%)"),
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
        // 3. Pastas padrão (exports/ e uploads/) + SQLite
        .child(
            v_flex()
                .p_5()
                .rounded_xl()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(div().text_base().font_semibold().child("Pastas Padrão e Banco SQLite"))
                .child(render_path_row(
                    "Pasta de Vídeos dos Vaults (exports/)",
                    exports_display,
                    exports_path,
                    "cfg-open-exports",
                    subtle_bg,
                    border,
                    muted,
                    cx,
                ))
                .child(render_path_row(
                    "Pasta de Uploads de Arquivos (uploads/)",
                    uploads_display,
                    uploads_path,
                    "cfg-open-uploads",
                    subtle_bg,
                    border,
                    muted,
                    cx,
                ))
                .child(render_path_row(
                    "Banco SQLite Local",
                    db_display,
                    db_path,
                    "cfg-open-db",
                    subtle_bg,
                    border,
                    muted,
                    cx,
                )),
        )
        // 4. Ferramentas de mídia (yt-dlp / FFmpeg)
        .child(
            v_flex()
                .p_5()
                .rounded_xl()
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .gap_3()
                .child(div().text_base().font_semibold().child("Ferramentas de Mídia"))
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
                                        .unwrap_or_else(|| "Não encontrado no PC".into()),
                                )),
                        )
                        .child(if has_yt_dlp {
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(emerald_text(dark))
                                .child("OK · Instalado")
                                .into_any_element()
                        } else {
                            Button::new("cfg-install-ytdlp")
                                .primary()
                                .small()
                                .label(if app.installing_yt_dlp {
                                    "Baixando yt-dlp..."
                                } else {
                                    "Instalar yt-dlp"
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.install_yt_dlp(cx);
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
                                        .unwrap_or_else(|| "Não encontrado no PC".into()),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(if has_ffmpeg {
                                    emerald_text(dark)
                                } else {
                                    amber_text(dark)
                                })
                                .child(if has_ffmpeg {
                                    "OK · Instalado"
                                } else {
                                    "Ausente"
                                }),
                        ),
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
    cx: &mut Context<MemeVaultApp>,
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
                                .label("Copiar")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        copy_str.clone(),
                                    ));
                                    this.set_status(
                                        "Caminho copiado para a área de transferência.",
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new(btn_id)
                                .outline()
                                .small()
                                .icon(IconName::ExternalLink)
                                .label("Abrir Pasta")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(err) = reveal_in_explorer(&path) {
                                        this.set_error(err, cx);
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
