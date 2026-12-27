//! The Assistants screen: connect an AI assistant in three steps, with HTTP access as an option.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::{Value, json};

use crate::design::text;
use crate::i18n::tr;
use crate::services::mcp::{self, DEFAULT_MCP_HTTP_PORT, MCP_RESOURCES};
use crate::ui::DoClipApp;
use crate::ui::components::{ButtonKind, Look, Tone};
use crate::ui::studio::aside_width;

/// The assistant the setup is written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Assistant {
    #[default]
    ClaudeDesktop,
    ClaudeCode,
    Cursor,
    VsCode,
    Other,
}

impl Assistant {
    const ALL: [Self; 5] = [
        Self::ClaudeDesktop,
        Self::ClaudeCode,
        Self::Cursor,
        Self::VsCode,
        Self::Other,
    ];

    fn label(self, other: &'static str) -> &'static str {
        match self {
            Self::ClaudeDesktop => "Claude Desktop",
            Self::ClaudeCode => "Claude Code",
            Self::Cursor => "Cursor",
            Self::VsCode => "VS Code",
            Self::Other => other,
        }
    }

    /// Where the setup goes.
    fn where_key(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "ui.mcp.where_claude_desktop",
            Self::ClaudeCode => "ui.mcp.where_claude_code",
            Self::Cursor => "ui.mcp.where_cursor",
            Self::VsCode => "ui.mcp.where_vscode",
            Self::Other => "ui.mcp.where_other",
        }
    }

    /// The setup of an assistant that starts DoClip itself.
    fn setup(self, exe: &str, db: &str) -> String {
        let args = ["--mcp", "--db", db];
        match self {
            Self::ClaudeCode => {
                format!("claude mcp add doclip -- \"{exe}\" --mcp --db \"{db}\"")
            }
            Self::VsCode => pretty(&json!({
                "servers": { "doclip": { "type": "stdio", "command": exe, "args": args } }
            })),
            Self::ClaudeDesktop | Self::Cursor | Self::Other => pretty(&json!({
                "mcpServers": { "doclip": { "command": exe, "args": args } }
            })),
        }
    }

    /// The setup of an assistant that connects to the running HTTP access.
    fn http_setup(self, url: &str) -> String {
        match self {
            Self::ClaudeCode => format!("claude mcp add --transport http doclip-http {url}"),
            Self::VsCode => pretty(&json!({
                "servers": { "doclip-http": { "type": "http", "url": url } }
            })),
            Self::ClaudeDesktop | Self::Cursor | Self::Other => pretty(&json!({
                "mcpServers": { "doclip-http": { "url": url } }
            })),
        }
    }
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

/// What the screen remembers while the app is open.
#[derive(Debug, Default)]
pub struct AssistantUi {
    pub assistant: Assistant,
    /// The list of what the assistant can do is open.
    pub show_tools: bool,
}

fn copy_button(
    look: Look,
    id: &'static str,
    label: &'static str,
    copied: &'static str,
    kind: ButtonKind,
    value: String,
    cx: &mut Context<DoClipApp>,
) -> gpui_kit::component::button::Button {
    look.button(id, kind, Some(LucideIcon::Copy), label)
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
            this.toast_success(copied, window, cx);
        }))
}

/// A setup to paste, with its copy button above it.
fn code_box(look: Look, content: String, button: gpui_kit::component::button::Button) -> Div {
    v_flex()
        .w_full()
        .gap(look.px(8.0))
        .p(look.px(16.0))
        .rounded(look.px(6.0))
        .border_1()
        .border_color(look.ui.line)
        .bg(look.ui.bg)
        .child(h_flex().w_full().justify_end().child(button))
        .child(
            div()
                .w_full()
                .min_w_0()
                .font_family("Consolas")
                .text_size(look.font(text::SUPPORT))
                .text_color(look.ui.text)
                .child(content),
        )
}

fn step_title(look: Look, title: &'static str) -> Div {
    look.text(text::BODY, look.ui.text, title).font_bold()
}

fn render_steps(app: &DoClipApp, exe: &str, db: &str, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let chosen = app.assistant_ui.assistant;
    let ui = look.ui;

    let choices = Assistant::ALL
        .into_iter()
        .enumerate()
        .map(|(index, assistant)| {
            let active = assistant == chosen;
            div()
                .id(("mcp-assistant", index))
                .role(accesskit::Role::Button)
                .aria_label(assistant.label(tr(lang, "ui.mcp.other")))
                .flex_1()
                .min_w(look.px(120.0))
                .h(look.px(56.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(look.px(6.0))
                .border_1()
                .border_color(if active { ui.accent } else { ui.line })
                .when(active, |tile| tile.bg(ui.soft))
                .hover(move |s| s.border_color(ui.accent))
                .focus_visible(move |s| s.border_color(ui.accent).bg(ui.raised))
                .tab_index(0)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.assistant_ui.assistant = assistant;
                    cx.notify();
                }))
                .child(
                    look.text(
                        text::SUPPORT,
                        if active { ui.text } else { ui.muted },
                        assistant.label(tr(lang, "ui.mcp.other")),
                    )
                    .when(active, |label| label.font_semibold()),
                )
        })
        .collect::<Vec<_>>();

    let setup = chosen.setup(exe, db);
    let copy = copy_button(
        look,
        "mcp-copy-setup",
        tr(lang, "ui.mcp.copy"),
        tr(lang, "ui.mcp.copied"),
        ButtonKind::Primary,
        setup.clone(),
        cx,
    );

    look.panel().w_full().child(
        v_flex()
            .w_full()
            .p(look.px(20.0))
            .gap(look.px(14.0))
            .child(step_title(look, tr(lang, "ui.mcp.choose")))
            .child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .gap(look.px(10.0))
                    .children(choices),
            )
            .child(step_title(look, tr(lang, "ui.mcp.copy_config")))
            .child(look.text(text::SUPPORT, ui.muted, tr(lang, chosen.where_key())))
            .child(code_box(look, setup, copy))
            .child(step_title(look, tr(lang, "ui.mcp.restart")))
            .child(h_flex().child(look.tag(Tone::Done, tr(lang, "ui.mcp.works_closed")))),
    )
}

fn render_requests(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let requests = [
        "ui.mcp.ask_download",
        "ui.mcp.ask_cut",
        "ui.mcp.ask_split",
        "ui.mcp.ask_rename",
        "ui.mcp.ask_playlists",
    ];
    let rows = requests
        .into_iter()
        .enumerate()
        .map(|(index, key)| {
            let request = tr(lang, key);
            let copied = tr(lang, "ui.mcp.ask_copied");
            h_flex()
                .w_full()
                .gap(look.px(8.0))
                .pl(look.px(14.0))
                .py(look.px(4.0))
                .rounded(look.px(6.0))
                .border_1()
                .border_color(look.ui.line)
                .bg(look.ui.bg)
                .child(
                    look.text(text::SUPPORT, look.ui.text, request)
                        .flex_1()
                        .min_w_0(),
                )
                .child(
                    look.icon_button(
                        ("mcp-ask", index),
                        tr(lang, "ui.mcp.copy_ask"),
                        LucideIcon::Copy,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(request.to_string()));
                        this.toast_success(copied, window, cx);
                    })),
                )
        })
        .collect::<Vec<_>>();

    look.panel().w_full().child(
        v_flex()
            .w_full()
            .p(look.px(20.0))
            .gap(look.px(10.0))
            .child(step_title(look, tr(lang, "ui.mcp.try")))
            .children(rows),
    )
}

fn render_http(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let running = app.mcp_server.is_some();
    let url = app.mcp_server.as_ref().map_or_else(
        || format!("http://127.0.0.1:{DEFAULT_MCP_HTTP_PORT}/mcp"),
        |server| server.endpoint_url(),
    );
    let health = format!("http://127.0.0.1:{DEFAULT_MCP_HTTP_PORT}/health");
    let setup = app.assistant_ui.assistant.http_setup(&url);

    let details = running.then(|| {
        let copy_address = copy_button(
            look,
            "mcp-copy-address",
            tr(lang, "ui.mcp.copy_address"),
            tr(lang, "ui.mcp.address_copied"),
            ButtonKind::Secondary,
            url.clone(),
            cx,
        );
        let copy_setup = copy_button(
            look,
            "mcp-copy-http",
            tr(lang, "ui.mcp.copy_http"),
            tr(lang, "ui.mcp.copied"),
            ButtonKind::Secondary,
            setup.clone(),
            cx,
        );
        v_flex()
            .w_full()
            .gap(look.px(10.0))
            .child(look.field(
                tr(lang, "ui.mcp.address"),
                look.text(text::SUPPORT, look.ui.text, url.clone()),
                None,
            ))
            .child(h_flex().child(copy_address))
            .child(code_box(look, setup, copy_setup))
            .child(look.field(
                tr(lang, "ui.mcp.health"),
                look.text(text::SUPPORT, look.ui.text, health),
                None,
            ))
    });

    look.panel().w_full().child(
        v_flex()
            .w_full()
            .p(look.px(20.0))
            .gap(look.px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap(look.px(12.0))
                    .child(step_title(look, tr(lang, "ui.mcp.http")))
                    .child(
                        look.switch("mcp-http", tr(lang, "ui.mcp.http"), running)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_mcp_server(window, cx);
                            })),
                    ),
            )
            .child(look.text(text::SUPPORT, look.ui.muted, tr(lang, "ui.mcp.http_hint")))
            .children(details),
    )
}

/// The reference of what an assistant can do and read, closed until asked for.
fn render_reference(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let lang = app.lang;
    let tools = mcp::tool_specs();
    let open = app.assistant_ui.show_tools;
    let entry = |name: &'static str, description: &'static str| {
        v_flex()
            .w_full()
            .pt(look.px(8.0))
            .border_t_1()
            .border_color(look.ui.line)
            .child(look.text(text::SUPPORT, look.ui.text, name).font_semibold())
            .child(look.text(text::LABEL, look.ui.muted, description))
    };
    let body = open.then(|| {
        v_flex()
            .w_full()
            .gap(look.px(8.0))
            .children(tools.iter().map(|spec| entry(spec.name, spec.description)))
            .child(
                look.text(text::BODY, look.ui.text, tr(lang, "ui.mcp.resources"))
                    .pt(look.px(12.0))
                    .font_bold(),
            )
            .children(
                MCP_RESOURCES
                    .iter()
                    .map(|resource| entry(resource.name, resource.description)),
            )
    });

    look.panel().w_full().child(
        v_flex()
            .w_full()
            .p(look.px(20.0))
            .gap(look.px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap(look.px(12.0))
                    .child(
                        look.text(
                            text::BODY,
                            look.ui.text,
                            tr(lang, "ui.mcp.tools").replace("{n}", &tools.len().to_string()),
                        )
                        .font_bold(),
                    )
                    .child(
                        look.button(
                            "mcp-toggle-tools",
                            ButtonKind::Quiet,
                            None,
                            tr(lang, if open { "ui.mcp.hide" } else { "ui.mcp.show" }),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.assistant_ui.show_tools = !this.assistant_ui.show_tools;
                            cx.notify();
                        })),
                    ),
            )
            .children(body),
    )
}

pub fn render_mcp_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> Div {
    let look = app.look();
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "doclip-desktop.exe".to_string());
    let db = app.backend.db_path().display().to_string();

    let content = div()
        .flex()
        .flex_wrap()
        .w_full()
        .min_h_full()
        .gap(look.px(16.0))
        .child(
            v_flex()
                .flex_1()
                .min_w(look.px(520.0))
                .gap(look.px(16.0))
                .child(render_steps(app, &exe, &db, cx).flex_grow(1.0))
                .child(render_reference(app, cx)),
        )
        .child(
            v_flex()
                .w(aside_width(app))
                .flex_shrink_0()
                .gap(look.px(16.0))
                .child(render_requests(app, cx))
                .child(render_http(app, cx).flex_grow(1.0)),
        );
    div().size_full().child(
        div()
            .id("mcp-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(content)
            .child(app.mini_room()),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::Assistant;

    const EXE: &str = r"C:\Program Files\DoClip\doclip-desktop.exe";
    const DB: &str = r"C:\clips\doclip.sqlite";

    fn parsed(setup: &str) -> Value {
        serde_json::from_str(setup).expect("the setup is valid JSON")
    }

    #[test]
    fn every_json_setup_starts_this_program_with_its_library() {
        for assistant in [
            Assistant::ClaudeDesktop,
            Assistant::Cursor,
            Assistant::Other,
        ] {
            let server = parsed(&assistant.setup(EXE, DB))["mcpServers"]["doclip"].clone();
            assert_eq!(server["command"], EXE);
            assert_eq!(server["args"], serde_json::json!(["--mcp", "--db", DB]));
        }
        let code = parsed(&Assistant::VsCode.setup(EXE, DB))["servers"]["doclip"].clone();
        assert_eq!(code["type"], "stdio");
        assert_eq!(code["command"], EXE);
    }

    #[test]
    fn the_command_of_claude_code_quotes_paths_with_spaces() {
        let command = Assistant::ClaudeCode.setup(EXE, DB);

        assert!(command.contains(&format!("\"{EXE}\"")), "{command}");
        assert!(command.ends_with(&format!("--db \"{DB}\"")), "{command}");
    }

    #[test]
    fn the_http_setup_points_at_the_address() {
        let url = "http://127.0.0.1:7337/mcp";
        let json = parsed(&Assistant::Other.http_setup(url));

        assert_eq!(json["mcpServers"]["doclip-http"]["url"], url);
        assert!(Assistant::ClaudeCode.http_setup(url).ends_with(url));
    }
}
