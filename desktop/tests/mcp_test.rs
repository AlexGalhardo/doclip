//! The MCP server as an outside program sees it: tool calls and the local HTTP transport.

use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use app::services::backend::DesktopBackend;
use app::services::mcp::McpHttpServer;

fn boot(dir: &Path) -> DesktopBackend {
    DesktopBackend::boot(dir.join("mcp-test.sqlite")).expect("boot backend")
}

fn start_server(backend: DesktopBackend) -> McpHttpServer {
    let port = TcpListener::bind(("127.0.0.1", 0))
        .and_then(|probe| probe.local_addr())
        .expect("free port")
        .port();
    McpHttpServer::start(backend, port).expect("start MCP HTTP server")
}

/// Sends `head`, then `body` after `body_delay`, and returns the whole raw response.
fn exchange(server: &McpHttpServer, head: &str, body: &str, body_delay: Duration) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", server.port())).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .expect("read timeout");
    stream.write_all(head.as_bytes()).expect("send head");
    if !body_delay.is_zero() {
        std::thread::sleep(body_delay);
    }
    stream.write_all(body.as_bytes()).expect("send body");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    response
}

fn post(server: &McpHttpServer, headers: &str, body: &str, body_delay: Duration) -> String {
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: {}\r\n{headers}\r\n",
        server.port(),
        body.len()
    );
    exchange(server, &head, body, body_delay)
}

const JSON: &str = "Content-Type: application/json\r\n";
const PING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;

#[test]
fn http_transport_answers_local_programs() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let server = start_server(boot(tmp.path()));
    let get = |path: &str| {
        let head = format!(
            "GET {path} HTTP/1.1\r\nHost: localhost:{}\r\n\r\n",
            server.port()
        );
        exchange(&server, &head, "", Duration::ZERO)
    };

    let health = get("/health");
    assert!(health.starts_with("HTTP/1.1 200 "), "{health}");
    assert!(health.contains(r#""server":"doclip-mcp""#), "{health}");

    let unknown = get("/nothing");
    assert!(unknown.starts_with("HTTP/1.1 404 "), "{unknown}");

    let ping = post(&server, JSON, PING, Duration::ZERO);
    assert!(ping.starts_with("HTTP/1.1 200 "), "{ping}");
    assert!(ping.contains(r#""result":{}"#), "{ping}");
}

#[test]
fn http_transport_waits_for_a_body_sent_after_the_headers() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let server = start_server(boot(tmp.path()));
    let ping = post(&server, JSON, PING, Duration::from_millis(200));
    assert!(ping.starts_with("HTTP/1.1 200 "), "{ping}");
    assert!(ping.contains(r#""result":{}"#), "{ping}");
}
