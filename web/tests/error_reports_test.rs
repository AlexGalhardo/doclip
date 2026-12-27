use app::store;
use app::telemetry::{self, Credential, GitHubTransport, ReportTarget, Reporter};
use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _};
use serde_json::json;

const TOKEN: &str = "github_pat_11WEBTEST_secretvalue";

struct OfflineGitHub;

impl GitHubTransport for OfflineGitHub {
    fn call(&self, _: Credential<'_>, _: &str, _: &str, _: Option<&str>) -> Result<String, String> {
        Err("offline".into())
    }
}

#[tokio::test]
async fn the_token_needs_a_session_and_is_never_sent_back() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let db_path = tmp.path().join("doclip-test.sqlite");
    let vault_root = tmp.path().join("vaults");
    telemetry::install(Reporter::new(
        tmp.path().to_path_buf(),
        ReportTarget::Web,
        Box::new(OfflineGitHub),
    ));
    let db_url = store::sqlite_url_for_path(&db_path);
    let application = app::app::configure_for_sqlite(&db_url, &db_path).create();
    application.boot().await.expect("boot app");
    let migrate = application.command("migrate --force").await;
    assert_eq!(migrate.exit_code(), 0, "{}", migrate.error_output());
    application
        .scope(async || {
            store::ensure_seeded(&vault_root).await?;
            store::register_user_account("report_owner", "Report#Owner2026").await
        })
        .await
        .expect("seed and account");
    let session = json!({ "auth_user": { "username": "report_owner", "is_admin": true } });
    // The address printed at startup must work; other host names are refused (DNS rebinding).
    for (host, status) in [("127.0.0.1:8080", 200), ("192.168.0.5:8080", 400)] {
        application
            .get("/api/v1/prefs")
            .with_session(&session)
            .header("Host", host)
            .await
            .assert_status(status);
    }
    let token_file = tmp.path().join("telemetry_token");

    application
        .put("/telemetry/token")
        .json(json!({ "token": TOKEN }))
        .await
        .assert_status(401);
    application.get("/telemetry").await.assert_status(401);
    assert!(!token_file.exists());

    application
        .put("/telemetry/token")
        .with_session(&session)
        .json(json!({ "token": "not a token" }))
        .await
        .assert_unprocessable();
    application
        .put("/telemetry/token")
        .with_session(&session)
        .json(json!({ "token": TOKEN }))
        .await
        .assert_ok();
    assert!(token_file.exists());

    let status = application.get("/telemetry").with_session(&session).await;
    status.assert_ok();
    assert_eq!(status.json()["has_token"], true);
    for response in [
        status,
        application
            .get("/api/v1/prefs")
            .with_session(&session)
            .await,
        application
            .get("/api/v1/state")
            .with_session(&session)
            .await,
        application
            .get("/configuracoes")
            .with_session(&session)
            .await,
    ] {
        response.assert_dont_see("secretvalue");
    }

    let prefs = application
        .put("/api/v1/prefs")
        .with_session(&session)
        .json(json!({ "error_reports": false }))
        .await;
    prefs.assert_ok();
    assert_eq!(prefs.json()["prefs"]["error_reports"], false);

    application
        .delete("/telemetry/token")
        .with_session(&session)
        .await
        .assert_ok();
    assert!(!token_file.exists());
}
