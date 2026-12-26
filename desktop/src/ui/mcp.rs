use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::*;

use crate::services::mcp::{self, DEFAULT_MCP_HTTP_PORT, MCP_PROTOCOL_VERSION, MCP_RESOURCES};
use crate::ui::DoClipApp;
use crate::ui::common::{indigo, indigo_soft, status_soft, status_text};

// MCP screen typography scaled +50% relative to standard GPUI sizes at 100% zoom:
// text_xs (0.75rem = 12px) -> 1.125rem (18px)
// text_sm (0.875rem = 14px) -> 1.3125rem (21px)
// text_base (1.0rem = 16px) -> 1.5rem (24px)
const MCP_TEXT_BODY: f32 = 1.125;
const MCP_TEXT_SUBHEADING: f32 = 1.3125;
const MCP_TEXT_HEADING: f32 = 1.5;

pub fn render_mcp_page(app: &DoClipApp, cx: &mut Context<DoClipApp>) -> impl IntoElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let border = theme.border;
    let dark = app.dark;
    let compact = app.display_profile.is_compact();
    let text_body = if compact { 0.92 } else { MCP_TEXT_BODY };
    let text_subheading = if compact { 1.05 } else { MCP_TEXT_SUBHEADING };
    let text_heading = if compact { 1.2 } else { MCP_TEXT_HEADING };

    let running = app.mcp_server.is_some();
    let endpoint = app
        .mcp_server
        .as_ref()
        .map(|s| s.endpoint_url())
        .unwrap_or_else(|| format!("http://127.0.0.1:{DEFAULT_MCP_HTTP_PORT}/mcp"));
    let exe_path = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "C:\\path\\to\\doclip\\desktop\\doclip-desktop.exe".to_string());
    let db_path = app.backend.db_path().display().to_string();

    let stdio_json = format!(
        "{{\n  \"mcpServers\": {{\n    \"doclip\": {{\n      \"command\": \"{}\",\n      \"args\": [\"--mcp\", \"--db\", \"{}\"]\n    }}\n  }}\n}}",
        exe_path.replace('\\', "\\\\"),
        db_path.replace('\\', "\\\\"),
    );
    let http_json = format!(
        "{{\n  \"mcpServers\": {{\n    \"doclip-http\": {{\n      \"url\": \"{endpoint}\"\n    }}\n  }}\n}}"
    );

    let stdio_copy = stdio_json.clone();
    let http_copy = http_json.clone();
    let endpoint_copy = endpoint.clone();
    let tools = mcp::tool_specs();

    v_flex()
        .w_full()
        .max_w(px(app.display_profile.content_max_w.max(1080.0)))
        .gap_6()
        // 1. Live Local HTTP MCP Server Control
        .child(
            v_flex()
                .p_6()
                .gap_4()
                .rounded_md()
                .border_1()
                .border_color(border)
                .bg(theme.secondary)
                .child(
                    h_flex()
                        .flex_wrap()
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(rems(text_heading))
                                        .font_bold()
                                        .child("DoClip MCP Server (JSON-RPC 2.0)"),
                                )
                                .child(
                                    div()
                                        .text_size(rems(text_body))
                                        .text_color(muted)
                                        .child(format!(
                                            "Protocol {MCP_PROTOCOL_VERSION} · {} autonomous tools + {} live resources · stdio & local HTTP",
                                            tools.len(),
                                            MCP_RESOURCES.len()
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .px_4()
                                .py_1p5()
                                .rounded_full()
                                .bg(if running {
                                    status_soft(app.accent, dark)
                                } else {
                                    indigo_soft(dark)
                                })
                                .text_size(rems(text_body))
                                .font_semibold()
                                .text_color(if running {
                                    status_text(app.accent, dark)
                                } else {
                                    indigo()
                                })
                                .child(if running {
                                    "HTTP Server: RUNNING"
                                } else {
                                    "HTTP Server: STOPPED (stdio --mcp always ready)"
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .child(
                            Button::new("mcp-toggle-http")
                                .primary()
                                .large()
                                .text_size(rems(text_body))
                                .icon(if running {
                                    IconName::SquareTerminal
                                } else {
                                    IconName::Play
                                })
                                .label(if running {
                                    "Stop Local HTTP MCP Server"
                                } else {
                                    "Start Local HTTP MCP Server (127.0.0.1:7337)"
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_mcp_server(window, cx);
                                })),
                        )
                        .child(
                            Button::new("mcp-copy-endpoint")
                                .outline()
                                .large()
                                .text_size(rems(text_body))
                                .icon(IconName::Copy)
                                .label("Copy HTTP Endpoint")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        endpoint_copy.clone(),
                                    ));
                                    this.toast_success("MCP HTTP endpoint copied.", window, cx);
                                })),
                        ),
                )
                .child(
                    div()
                        .px_4()
                        .py_3()
                        .rounded_md()
                        .bg(theme.background)
                        .border_1()
                        .border_color(border)
                        .text_size(rems(text_body))
                        .text_color(muted)
                        .child(format!(
                            "POST {endpoint}  |  GET http://127.0.0.1:{DEFAULT_MCP_HTTP_PORT}/health"
                        )),
                ),
        )
        // 2. Step-by-Step Setup Tutorial for AI Agents (Claude Desktop, Cursor, Antigravity, VS Code)
        .child(
            v_flex()
                .p_6()
                .gap_4()
                .rounded_md()
                .border_1()
                .border_color(border)
                .bg(theme.secondary)
                .child(
                    div()
                        .text_size(rems(text_heading))
                        .font_bold()
                        .child("Step-by-Step Guide: Connect an AI Agent to DoClip"),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .text_size(rems(text_body))
                        .text_color(muted)
                        .child("1. Choose your transport: stdio (`--mcp`, works even when the Desktop window is closed) or local HTTP (`127.0.0.1:7337/mcp`, click Start above).")
                        .child("2. Copy one of the ready-to-use JSON configurations below using the Copy button.")
                        .child("3. Paste it into your AI client's MCP settings (Claude Desktop `claude_desktop_config.json`, Cursor `.cursor/mcp.json`, Antigravity MCP config, or VS Code `mcp.json`).")
                        .child("4. Restart your AI agent and ask e.g.: \"List my DoClip folders, create exports/games/gta6, and download this YouTube short into it.\""),
                )
                .child(
                    v_flex()
                        .w_full()
                        .gap_4()
                        .child(
                            v_flex()
                                .w_full()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_size(rems(text_body))
                                                .font_bold()
                                                .text_color(indigo())
                                                .child("Option A: stdio Transport (Recommended)"),
                                        )
                                        .child(
                                            Button::new("mcp-copy-stdio")
                                                .outline()
                                                .text_size(rems(text_body))
                                                .icon(IconName::Copy)
                                                .label("Copy stdio JSON")
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                stdio_copy.clone(),
                                                            ),
                                                        );
                                                        this.toast_success(
                                                            "MCP stdio JSON config copied.",
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .p_4()
                                        .rounded_sm()
                                        .bg(theme.background)
                                        .border_1()
                                        .border_color(border)
                                        .text_size(rems(text_body))
                                        .child(stdio_json),
                                ),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_size(rems(text_body))
                                                .font_bold()
                                                .text_color(indigo())
                                                .child("Option B: Local HTTP Transport"),
                                        )
                                        .child(
                                            Button::new("mcp-copy-http")
                                                .outline()
                                                .text_size(rems(text_body))
                                                .icon(IconName::Copy)
                                                .label("Copy HTTP JSON")
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                http_copy.clone(),
                                                            ),
                                                        );
                                                        this.toast_success(
                                                            "MCP HTTP JSON config copied.",
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .p_4()
                                        .rounded_sm()
                                        .bg(theme.background)
                                        .border_1()
                                        .border_color(border)
                                        .text_size(rems(text_body))
                                        .child(http_json),
                                ),
                        ),
                ),
        )
        // 3. Complete MCP Tools & Resources Reference
        .child(
            v_flex()
                .p_6()
                .gap_4()
                .rounded_md()
                .border_1()
                .border_color(border)
                .bg(theme.secondary)
                .child(
                    div()
                        .text_size(rems(text_heading))
                        .font_bold()
                        .child(format!(
                            "Available MCP Tools ({}) & Resources ({})",
                            tools.len(),
                            MCP_RESOURCES.len()
                        )),
                )
                .child(
                    v_flex().gap_3().children(tools.into_iter().map(|spec| {
                        v_flex()
                            .p_4()
                            .gap_1p5()
                            .rounded_sm()
                            .bg(theme.background)
                            .border_1()
                            .border_color(border)
                            .child(
                                div()
                                    .text_size(rems(text_subheading))
                                    .font_bold()
                                    .text_color(indigo())
                                    .child(spec.name),
                            )
                            .child(
                                div()
                                    .text_size(rems(text_body))
                                    .text_color(muted)
                                    .child(spec.description),
                            )
                    })),
                )
                .child(
                    v_flex()
                        .pt_3()
                        .border_t_1()
                        .border_color(border)
                        .gap_1()
                        .text_size(rems(text_body))
                        .text_color(muted)
                        .child("Resources: `doclip://snapshot` (live Library JSON) · `doclip://history` (audit log) · `doclip://settings` (prefs & display profile) · `doclip://stats` (disk & compression stats)"),
                ),
        )
}
