//! The MCP server as an outside program sees it: tool calls and the local HTTP transport.

use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use app::domain::{MediaAsset, VaultFolder};
use app::services::backend::DesktopBackend;
use app::services::mcp::{McpHttpServer, handle_jsonrpc_request, tool_specs};
use app::store::{self, NewAssetRecord};
use serde_json::{Value, json};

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

    let stream = get("/mcp");
    assert!(stream.starts_with("HTTP/1.1 405 "), "{stream}");
    assert!(stream.contains("\r\nAllow: POST\r\n"), "{stream}");

    let ping = post(&server, JSON, PING, Duration::ZERO);
    assert!(ping.starts_with("HTTP/1.1 200 "), "{ping}");
    assert!(ping.contains(r#""result":{}"#), "{ping}");
}

#[test]
fn http_transport_accepts_notifications_without_a_reply() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let server = start_server(boot(tmp.path()));
    let initialized = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let response = post(&server, JSON, initialized, Duration::ZERO);
    assert!(response.starts_with("HTTP/1.1 202 "), "{response}");
    assert!(response.contains("Content-Length: 0\r\n"), "{response}");
    assert!(response.ends_with("\r\n\r\n"), "{response}");
}

#[test]
fn http_transport_waits_for_a_body_sent_after_the_headers() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let server = start_server(boot(tmp.path()));
    let ping = post(&server, JSON, PING, Duration::from_millis(200));
    assert!(ping.starts_with("HTTP/1.1 200 "), "{ping}");
    assert!(ping.contains(r#""result":{}"#), "{ping}");
}

/// Calls a tool the way an agent does. `Err` holds the message of a refused call.
fn call(backend: &DesktopBackend, tool: &str, arguments: Value) -> Result<Value, String> {
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    });
    let result = handle_jsonrpc_request(backend, &request).expect("response")["result"].clone();
    let text = result["content"][0]["text"].as_str().expect("text");
    if result["isError"] == true {
        return Err(text.to_string());
    }
    Ok(serde_json::from_str(text).expect("tool payload is JSON"))
}

fn assert_refused(result: Result<Value, String>, argument: &str) {
    let message = result.expect_err("the call must be refused");
    assert!(message.contains(&format!("'{argument}'")), "{message}");
}

/// Registers a 30 s clip without needing FFmpeg: the file on disk is not a real video.
fn add_clip(backend: &DesktopBackend, vault: &VaultFolder, category_id: i64, title: &str) -> i64 {
    let file_name = format!("{title}.mp4");
    let path = Path::new(&vault.folder_path).join("video").join(&file_name);
    std::fs::write(&path, b"clip").expect("write clip");
    let record = NewAssetRecord {
        vault_id: vault.id,
        category_id: Some(category_id),
        title: title.to_string(),
        file_name,
        file_path: path.display().to_string(),
        format: "mp4".to_string(),
        platform: "local".to_string(),
        source_url: String::new(),
        duration_secs: 30.0,
        width: 1280,
        height: 720,
        size_bytes: 4,
        thumbnail_path: String::new(),
    };
    let db_path = backend.db_path();
    let application =
        app::app::configure_for_sqlite(&store::sqlite_url_for_path(db_path), db_path).create();
    tokio::runtime::Runtime::new()
        .expect("runtime")
        .block_on(async {
            application.boot().await.expect("boot app");
            application
                .scope(async || store::create_asset(&record).await)
                .await
                .expect("create asset")
        })
}

fn clip(backend: &DesktopBackend, asset_id: i64) -> MediaAsset {
    let snapshot = backend.load_snapshot().expect("snapshot");
    snapshot
        .assets
        .into_iter()
        .find(|asset| asset.id == asset_id)
        .expect("clip is still in the library")
}

struct Library {
    _dir: tempfile::TempDir,
    backend: DesktopBackend,
    source: VaultFolder,
    other: VaultFolder,
    category_id: i64,
    clip_id: i64,
}

fn library() -> Library {
    let dir = tempfile::tempdir().expect("temp dir");
    let backend = boot(dir.path());
    let source = backend
        .create_vault("mcp_source", None, "")
        .expect("create source playlist");
    let other = backend
        .create_vault("mcp_other", None, "")
        .expect("create other playlist");
    let category_id = backend
        .create_category("mcp kept")
        .expect("create category")
        .id;
    let clip_id = add_clip(&backend, &source, category_id, "mcp_clip");
    Library {
        _dir: dir,
        backend,
        source,
        other,
        category_id,
        clip_id,
    }
}

#[test]
fn an_optional_id_of_the_wrong_type_refuses_the_call_and_changes_nothing() {
    let lib = library();
    let backend = &lib.backend;
    let other = lib.other.id.to_string();

    assert_refused(
        call(
            backend,
            "delete_vault",
            json!({ "vault_id": lib.source.id, "transfer_to_vault_id": other }),
        ),
        "transfer_to_vault_id",
    );
    assert_refused(
        call(backend, "compress_media", json!({ "vault_id": other })),
        "vault_id",
    );
    assert_refused(
        call(
            backend,
            "move_all_assets_between_categories",
            json!({ "source_category_id": lib.category_id, "target_category_id": "1" }),
        ),
        "target_category_id",
    );
    assert_refused(
        call(
            backend,
            "delete_category",
            json!({ "category_id": lib.category_id, "transfer_to_category_id": true }),
        ),
        "transfer_to_category_id",
    );
    assert_refused(
        call(
            backend,
            "rename_or_move_asset",
            json!({ "asset_id": lib.clip_id, "new_name": "mcp_renamed", "category_id": "1" }),
        ),
        "category_id",
    );
    let not_an_object = call(backend, "compress_media", json!([lib.source.id]));
    assert!(not_an_object.is_err(), "{not_an_object:?}");

    let clip = clip(backend, lib.clip_id);
    assert_eq!(clip.title, "mcp_clip");
    assert_eq!(clip.vault_id, lib.source.id);
    assert_eq!(clip.category_id, Some(lib.category_id));
}

#[test]
fn a_misspelled_argument_refuses_the_call_and_changes_nothing() {
    let lib = library();
    let backend = &lib.backend;

    let compress = call(
        backend,
        "compress_media",
        json!({ "vaultId": lib.source.id }),
    );
    let message = compress.expect_err("the call must be refused");
    assert!(message.contains("'vaultId'"), "{message}");
    assert!(message.contains("'vault_id'"), "{message}");

    assert_refused(
        call(
            backend,
            "delete_vault",
            json!({ "vault_id": lib.source.id, "transfer_to": lib.other.id }),
        ),
        "transfer_to",
    );
    assert_refused(call(backend, "list_vaults", json!({ "limit": 1 })), "limit");
    assert_eq!(clip(backend, lib.clip_id).vault_id, lib.source.id);
}

#[test]
fn every_tool_accepts_all_the_arguments_of_its_own_schema() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let backend = boot(tmp.path());
    for tool in tool_specs() {
        let properties = tool.schema["properties"].as_object().expect("properties");
        // A list is the wrong type for all of them, so nothing runs: the refusal must be about the
        // type and never about the name.
        let arguments: Value = properties
            .keys()
            .map(|name| (name.clone(), json!([])))
            .collect::<serde_json::Map<_, _>>()
            .into();
        match call(&backend, tool.name, arguments) {
            Ok(_) => assert!(properties.is_empty(), "{} ignored a wrong type", tool.name),
            Err(message) => assert!(message.contains("must be"), "{}: {message}", tool.name),
        }
    }
}

#[test]
fn whole_numbers_sent_as_floats_are_integers_and_null_is_not_given() {
    let lib = library();
    let count = |vault_id: Value| {
        call(&lib.backend, "list_assets", json!({ "vault_id": vault_id }))
            .map(|found| found["count"].clone())
    };
    let as_float = |id: i64| serde_json::from_str(&format!("{id}.0")).expect("float");

    assert_eq!(count(as_float(lib.source.id)), Ok(json!(1)));
    assert_eq!(count(as_float(lib.other.id)), Ok(json!(0)));
    assert_eq!(count(Value::Null), Ok(json!(1)));
    assert!(count(json!(1.5)).is_err());
}

#[test]
fn renaming_a_clip_keeps_its_category_unless_asked_to_clear_it() {
    let lib = library();
    let rename = |arguments: Value| {
        call(&lib.backend, "rename_or_move_asset", arguments).expect("rename");
        clip(&lib.backend, lib.clip_id)
    };

    let renamed = rename(json!({ "asset_id": lib.clip_id, "new_name": "mcp_renamed" }));
    assert_eq!(renamed.title, "mcp_renamed");
    assert_eq!(renamed.category_id, Some(lib.category_id));

    let moved = rename(json!({
        "asset_id": lib.clip_id,
        "new_name": "mcp_renamed",
        "vault_id": lib.other.id
    }));
    assert_eq!(moved.vault_id, lib.other.id);
    assert_eq!(moved.category_id, Some(lib.category_id));

    let cleared = rename(json!({
        "asset_id": lib.clip_id,
        "new_name": "mcp_renamed",
        "category_id": null
    }));
    assert_eq!(cleared.category_id, None);
}

#[test]
fn deleting_a_playlist_from_disk_needs_confirmation() {
    let lib = library();
    let folder = Path::new(&lib.source.folder_path);
    let delete = |confirm: Value| {
        call(
            &lib.backend,
            "delete_vault",
            json!({ "vault_id": lib.source.id, "remove_disk_files": true, "confirm": confirm }),
        )
    };

    for refused in [Value::Null, json!(false), json!("true")] {
        assert!(
            delete(refused)
                .expect_err("not confirmed")
                .contains("confirm")
        );
        assert!(folder.is_dir());
        assert_eq!(clip(&lib.backend, lib.clip_id).vault_id, lib.source.id);
    }
    delete(json!(true)).expect("confirmed deletion");
    assert!(!folder.exists());
}

#[test]
fn http_transport_refuses_web_pages() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let server = start_server(boot(tmp.path()));
    let port = server.port();
    let request = |line: &str, headers: &str| {
        let head = format!(
            "{line} HTTP/1.1\r\nContent-Length: {}\r\n{headers}\r\n",
            PING.len()
        );
        let response = exchange(&server, &head, PING, Duration::ZERO);
        assert!(
            !response.to_ascii_lowercase().contains("access-control-"),
            "{response}"
        );
        response
    };
    let expect = |status: u16, line: &str, headers: &str| {
        let response = request(line, headers);
        assert!(
            response.starts_with(&format!("HTTP/1.1 {status} ")),
            "{line} {headers:?}: {response}"
        );
    };
    let local = format!("Host: 127.0.0.1:{port}\r\n");

    for origin in ["https://example.com", "null", "http://127.0.0.1"] {
        expect(
            403,
            "POST /mcp",
            &format!("{local}{JSON}Origin: {origin}\r\n"),
        );
    }
    expect(
        403,
        "OPTIONS /mcp",
        &format!("{local}Origin: https://example.com\r\n"),
    );
    expect(405, "OPTIONS /mcp", &local);

    for host in [
        format!("example.com:{port}"),
        "127.0.0.1".to_string(),
        "127.0.0.1:1".to_string(),
    ] {
        expect(403, "POST /mcp", &format!("Host: {host}\r\n{JSON}"));
        expect(403, "GET /health", &format!("Host: {host}\r\n"));
    }
    expect(403, "POST /mcp", JSON);
    for host in ["localhost", "[::1]"] {
        expect(200, "POST /mcp", &format!("Host: {host}:{port}\r\n{JSON}"));
    }

    expect(415, "POST /mcp", &local);
    expect(
        415,
        "POST /mcp",
        &format!("{local}Content-Type: text/plain\r\n"),
    );
    expect(
        200,
        "POST /mcp",
        &format!("{local}content-type: Application/JSON; charset=utf-8\r\n"),
    );
}

#[test]
fn http_transport_limits_the_headers() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let server = start_server(boot(tmp.path()));
    let long = format!("{JSON}X-Long: {}\r\n", "a".repeat(32 * 1024));
    let many = format!("{JSON}{}", "X-Many: 1\r\n".repeat(200));
    for headers in [long, many] {
        let response = post(&server, &headers, PING, Duration::ZERO);
        assert!(response.starts_with("HTTP/1.1 431 "), "{response}");
    }
}
