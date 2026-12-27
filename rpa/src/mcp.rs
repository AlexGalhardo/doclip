//! Reads and verifies DoClip state from outside the screen through the app's own MCP server
//! (`doclip-desktop.exe --mcp --db <run>`) and local HTTP endpoint (`http://127.0.0.1:7337`).

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::os::windows::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use serde_json::{Value, json};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Calls a single MCP tool on `doclip-desktop.exe --mcp --db <db_path>` via JSON-RPC 2.0 over stdio
/// and returns the parsed JSON payload from `result.content[0].text`.
pub fn call_tool(app: &Path, db_path: &Path, tool: &str, arguments: Value) -> Result<Value> {
    let mut cmd = Command::new(app);
    for (name, _) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_uppercase();
        if upper.starts_with("DOCLIP_") || upper == "DATABASE_URL" {
            cmd.env_remove(&name);
        }
    }
    let mut child = cmd
        .arg("--mcp")
        .arg("--db")
        .arg(db_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .with_context(|| format!("failed to spawn MCP server {}", app.display()))?;

    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool,
            "arguments": arguments,
        }
    });
    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "{req}")?;
        stdin.flush()?;
    }

    let output = child.wait_with_output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let line = stdout
        .lines()
        .find(|l| l.trim_start().starts_with('{'))
        .with_context(|| {
            format!(
                "MCP tool `{tool}` produced no JSON-RPC line (status={}, stderr={})",
                output.status,
                stderr.trim()
            )
        })?;

    parse_tool_reply(tool, line)
}

/// Parses one JSON-RPC 2.0 `tools/call` response line into the tool's JSON payload.
pub fn parse_tool_reply(tool: &str, line: &str) -> Result<Value> {
    let reply: Value = serde_json::from_str(line)
        .with_context(|| format!("MCP tool `{tool}` returned invalid JSON-RPC: {line}"))?;
    if let Some(err) = reply.get("error") {
        bail!("MCP tool `{tool}` JSON-RPC error: {err}");
    }
    let result = reply
        .get("result")
        .with_context(|| format!("MCP tool `{tool}` missing result field: {line}"))?;
    let text = result
        .get("content")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|item| item.get("text"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if result
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        bail!("MCP tool `{tool}` returned error: {text}");
    }
    serde_json::from_str(text)
        .with_context(|| format!("MCP tool `{tool}` content was not JSON: {text}"))
}

/// Sends `GET /health` to the desktop app's local HTTP MCP server and returns the parsed JSON body.
pub fn http_health(port: u16) -> Result<Value> {
    let mut stream = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse()?,
        Duration::from_secs(3),
    )
    .with_context(|| format!("could not connect to MCP HTTP server on 127.0.0.1:{port}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let request =
        format!("GET /health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes())?;
    stream.flush()?;

    let mut raw = String::new();
    stream.read_to_string(&mut raw)?;
    parse_http_json_response(&raw)
}

/// Parses an HTTP/1.1 JSON response, asserting a `200` status code.
pub fn parse_http_json_response(raw: &str) -> Result<Value> {
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .context("malformed HTTP response from MCP server")?;
    let status_line = head.lines().next().unwrap_or("");
    if !status_line.contains(" 200 ") {
        bail!("MCP HTTP server returned {status_line}: {}", body.trim());
    }
    serde_json::from_str(body.trim())
        .with_context(|| format!("MCP HTTP body was not JSON: {}", body.trim()))
}

#[cfg(test)]
mod tests {
    use super::{parse_http_json_response, parse_tool_reply};

    #[test]
    fn parses_successful_and_failing_mcp_tool_replies() {
        let ok = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"count\":2}"}],"isError":false}}"#;
        let val = parse_tool_reply("list_vaults", ok).unwrap();
        assert_eq!(val["count"], 2);

        let err = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"Vault not found"}],"isError":true}}"#;
        assert!(parse_tool_reply("delete_vault", err).is_err());
    }

    #[test]
    fn parses_http_health_json() {
        let raw = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"status\":\"ok\",\"tools\":25}";
        let val = parse_http_json_response(raw).unwrap();
        assert_eq!(val["status"], "ok");
        assert_eq!(val["tools"], 25);

        let forbidden = "HTTP/1.1 403 Forbidden\r\n\r\n{\"error\":\"denied\"}";
        assert!(parse_http_json_response(forbidden).is_err());
    }
}
