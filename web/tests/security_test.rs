use std::time::{SystemTime, UNIX_EPOCH};

use app::auth;
use app::store;
use laravel::Application;
use laravel::http::Method;
use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _, TestResponse};
use serde_json::{Value, json};

const SESSION_COOKIE: &str = "doclip_session";
const LAN_PEER: [u8; 4] = [192, 168, 0, 5];
const USER: &str = "test_owner";
const PASSWORD: &str = "Owner#Clips2026";

/// A new installation: the categories and playlists, and no account yet.
async fn empty_app(tmp: &tempfile::TempDir) -> Application {
    let db_path = tmp.path().join("doclip-test.sqlite");
    let vault_root = tmp.path().join("vaults");
    let db_url = store::sqlite_url_for_path(&db_path);
    let application = app::app::configure_for_sqlite(&db_url, &db_path).create();
    application.boot().await.expect("boot app");
    let migrate = application.command("migrate --force").await;
    assert_eq!(migrate.exit_code(), 0, "{}", migrate.error_output());
    application
        .scope(async || store::ensure_seeded(&vault_root).await)
        .await
        .expect("seed");
    application
}

/// An installation with one account, as after its first screen.
async fn seeded_app(tmp: &tempfile::TempDir) -> Application {
    let application = empty_app(tmp).await;
    application
        .scope(async || store::register_user_account(USER, PASSWORD).await)
        .await
        .expect("account");
    application
}

/// An installation from before 0.17, with the account that was created in every new database.
async fn old_app(tmp: &tempfile::TempDir) -> Application {
    let application = empty_app(tmp).await;
    let (iterations, salt, digest) = auth::hash_password(auth::OLD_PUBLIC_PASSWORD).expect("hash");
    let (salt, digest) = (auth::encode_hex(&salt), auth::encode_hex(&digest));
    let iterations = i64::from(iterations);
    application
        .scope(async || {
            laravel::db::query!(
                "INSERT INTO users (username, iterations, salt, digest, is_admin)
                 VALUES ('alex', {iterations}, {salt}, {digest}, 1)"
            )
            .insert()
            .await
        })
        .await
        .expect("old account");
    application
}

/// Signs in through the real form and returns the session cookie.
async fn cookie_of(application: &Application, username: &str, password: &str) -> String {
    let response = application
        .post("/login")
        .json(json!({ "username": username, "password": password }))
        .await;
    response.assert_redirect();
    response.cookie(SESSION_COOKIE).expect("session cookie")
}

async fn signed_in_cookie(application: &Application) -> String {
    cookie_of(application, USER, PASSWORD).await
}

/// The props of an Inertia page, as the browser receives them.
async fn login_props(application: &Application) -> Value {
    let response = application
        .get("/login")
        .header("x-inertia", "true")
        .header("x-inertia-version", app::BUILD_TAG)
        .await;
    response.assert_ok();
    response.json()["props"].clone()
}

fn live_code(secret: &str) -> String {
    code_in(secret, 0)
}

fn code_in(secret: &str, seconds: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs();
    auth::totp_code_at(secret, now + seconds).expect("totp code")
}

fn percent_decode(raw: &str) -> String {
    let mut parts = raw.split('%');
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let byte = u8::from_str_radix(&part[..2], 16).expect("percent escape");
        out.push(char::from(byte));
        out.push_str(&part[2..]);
    }
    out
}

fn xsrf_cookie(response: &TestResponse) -> String {
    let raw = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|cookie| cookie.strip_prefix("XSRF-TOKEN="))
        .and_then(|cookie| cookie.split(';').next())
        .expect("XSRF-TOKEN cookie");
    percent_decode(raw)
}

#[tokio::test]
async fn the_login_page_and_form_never_touch_stored_credentials() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let db_path = tmp.path().join("doclip-test.sqlite");
    application
        .scope(async || {
            store::mark_setup_completed().await?;
            store::save_saved_login(&db_path, "remembered_user", "S3cret!Remembered").await?;
            let mut prefs = store::load_prefs().await?;
            prefs.yt_dlp_cookies_file = "C:/private/cookies.txt".into();
            prefs.lang = "pt".into();
            store::save_prefs(&prefs).await
        })
        .await
        .expect("remember a login");

    let page = application.get("/login").await;
    page.assert_ok();
    for secret in ["remembered_user", "S3cret!Remembered", "cookies.txt"] {
        page.assert_dont_see(secret);
    }

    let props = login_props(&application).await;
    assert!(props.get("saved_username").is_none(), "{props}");
    assert!(props.get("saved_password").is_none(), "{props}");
    assert!(props["auth"].is_null());
    assert!(props["tools"]["ffmpeg"].is_null());
    assert_eq!(props["prefs"]["yt_dlp_cookies_file"], "");
    assert_eq!(props["prefs"]["lang"], "pt");

    for remember in [false, true] {
        application
            .post("/login")
            .json(json!({ "username": USER, "password": PASSWORD, "remember": remember }))
            .await
            .assert_redirect();
    }
    let saved = application
        .scope(async || Ok::<_, laravel::Error>(store::load_saved_login(&db_path).await))
        .await
        .expect("read saved login")
        .expect("the desktop's saved login survives web logins");
    assert_eq!(saved.username, "remembered_user");
    assert_eq!(saved.password, "S3cret!Remembered");
}

#[tokio::test]
async fn anonymous_requests_cannot_read_or_change_anything() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let vault_root = tmp.path().join("vaults");
    let vault = application
        .scope(async || store::create_vault("kept", None, "", &vault_root).await)
        .await
        .expect("vault");
    assert_eq!(vault.id, 1, "the routes below target it");
    let routes = [
        (Method::GET, "/api/v1/state"),
        (Method::GET, "/api/v1/history"),
        (Method::GET, "/api/v1/prefs"),
        (Method::PUT, "/api/v1/prefs"),
        (Method::GET, "/api/v1/auth/2fa"),
        (Method::POST, "/api/v1/auth/2fa/setup"),
        (Method::POST, "/api/v1/auth/2fa/enable"),
        (Method::POST, "/api/v1/auth/2fa/disable"),
        (Method::POST, "/api/v1/auth/password"),
        (Method::POST, "/api/v1/auth/backup-codes/regenerate"),
        (Method::GET, "/api/v1/updates/check?force=1"),
        (Method::POST, "/api/v1/tools/install-ytdlp"),
        (Method::POST, "/api/v1/vaults"),
        (Method::PUT, "/api/v1/vaults/1"),
        (Method::POST, "/api/v1/vaults/1/cover"),
        (Method::DELETE, "/api/v1/vaults/1/cover"),
        (Method::POST, "/api/v1/vaults/1/move-all"),
        (Method::DELETE, "/api/v1/vaults/1?delete_disk=1"),
        (Method::POST, "/api/v1/categories"),
        (Method::PUT, "/api/v1/categories/1"),
        (Method::POST, "/api/v1/categories/1/move-all"),
        (Method::DELETE, "/api/v1/categories/1"),
        (Method::POST, "/api/v1/assets/upload"),
        (Method::POST, "/api/v1/assets/compress"),
        (Method::GET, "/api/v1/assets/1/subtitles"),
        (Method::POST, "/api/v1/assets/1/move"),
        (Method::POST, "/api/v1/assets/1/extract-mp3"),
        (Method::PUT, "/api/v1/assets/1"),
        (Method::DELETE, "/api/v1/assets/1"),
        (Method::POST, "/api/v1/downloads"),
        (Method::POST, "/api/v1/downloads/probe"),
        (Method::POST, "/api/v1/downloads/start"),
        (Method::POST, "/api/v1/downloads/dl-1/cancel"),
        (Method::GET, "/api/v1/downloads/jobs/1"),
        (Method::POST, "/api/v1/edit-video"),
        (Method::POST, "/api/v1/edit-video/upload"),
        (Method::POST, "/api/v1/split-60s"),
        (Method::POST, "/api/v1/split-60s/upload"),
        (Method::GET, "/media/1"),
        (Method::GET, "/media/1/subtitles/clip.en.vtt"),
        (Method::GET, "/thumb/1"),
        (Method::GET, "/filmstrip/1/0"),
        (Method::GET, "/vault-cover/1"),
        (Method::GET, "/learn/images/frame_1.jpg"),
    ];
    for (method, uri) in routes {
        let response = application.request(method.clone(), uri).await;
        assert_eq!(response.status().as_u16(), 401, "{method} {uri}");
        assert!(response.json()["error"].is_string(), "{method} {uri}");
    }
    let vaults = application
        .scope(async || store::load_snapshot().await)
        .await
        .expect("snapshot")
        .vaults;
    assert_eq!(vaults.len(), 1);
    assert_eq!(vaults[0].name, "kept");
}

#[tokio::test]
async fn the_session_cookie_opens_the_api_and_changes_need_the_same_origin_or_the_token() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;

    // The former Home address still opens the clip it names.
    application
        .get("/vault?vault_id=3&asset_id=7")
        .cookie(SESSION_COOKIE, &session)
        .await
        .assert_redirect_to("/biblioteca?vault_id=3&asset_id=7");

    let page = application
        .get("/biblioteca")
        .cookie(SESSION_COOKIE, &session)
        .await;
    page.assert_ok();
    let token = xsrf_cookie(&page);

    application
        .get("/api/v1/state")
        .cookie(SESSION_COOKIE, &session)
        .await
        .assert_ok();

    let forged = application
        .post("/api/v1/categories")
        .cookie(SESSION_COOKIE, &session)
        .header("sec-fetch-site", "cross-site")
        .json(json!({ "name": "forged" }))
        .await;
    assert_eq!(forged.status().as_u16(), 403);

    application
        .post("/api/v1/categories")
        .cookie(SESSION_COOKIE, &session)
        .header("sec-fetch-site", "cross-site")
        .header("x-xsrf-token", &token)
        .json(json!({ "name": "with token" }))
        .await
        .assert_created();

    let logout = application
        .post("/logout")
        .cookie(SESSION_COOKIE, &session)
        .await;
    logout.assert_redirect();
    application
        .get("/api/v1/state")
        .cookie(SESSION_COOKIE, &session)
        .await
        .assert_status(401);
}

#[tokio::test]
async fn two_factor_needs_the_password_and_an_enabled_secret_is_never_replaced() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;
    let post = |uri: &str, body: Value| {
        application
            .post(uri)
            .cookie(SESSION_COOKIE, &session)
            .json(body)
    };
    let enabled = async || {
        application
            .scope(async || store::is_totp_enabled(USER).await)
            .await
            .expect("totp status")
    };

    let attacker = auth::build_totp_setup(USER).expect("secret").secret_base32;
    let without_setup = post(
        "/api/v1/auth/2fa/enable",
        json!({ "password": PASSWORD, "secret_base32": attacker, "code": live_code(&attacker) }),
    )
    .await;
    without_setup.assert_unprocessable();
    assert!(!enabled().await);

    let setup = post("/api/v1/auth/2fa/setup", json!({})).await;
    setup.assert_ok();
    let secret = setup.json()["secret_base32"]
        .as_str()
        .expect("secret")
        .to_string();

    post(
        "/api/v1/auth/2fa/enable",
        json!({ "password": "wrong-password", "code": live_code(&secret) }),
    )
    .await
    .assert_unprocessable();
    post(
        "/api/v1/auth/2fa/enable",
        json!({ "code": live_code(&secret) }),
    )
    .await
    .assert_unprocessable();
    assert!(!enabled().await);

    post(
        "/api/v1/auth/2fa/enable",
        json!({ "password": PASSWORD, "code": live_code(&secret) }),
    )
    .await
    .assert_ok();
    assert!(enabled().await);

    post("/api/v1/auth/2fa/setup", json!({}))
        .await
        .assert_unprocessable();
    post(
        "/api/v1/auth/2fa/enable",
        json!({ "password": PASSWORD, "code": live_code(&secret) }),
    )
    .await
    .assert_unprocessable();
    let overwrite = application
        .scope(async || store::enable_user_totp(USER, &attacker, &live_code(&attacker)).await)
        .await;
    assert!(overwrite.is_err(), "desktop and Android share this guard");
    let original_still_works = application
        .scope(async || store::verify_user_totp_or_backup(USER, &code_in(&secret, 30)).await)
        .await
        .expect("verify");
    assert!(original_still_works);

    post(
        "/api/v1/auth/2fa/disable",
        json!({ "credential": "wrong-password" }),
    )
    .await
    .assert_unprocessable();
    assert!(enabled().await);
    post(
        "/api/v1/auth/2fa/disable",
        json!({ "credential": PASSWORD }),
    )
    .await
    .assert_ok();
    assert!(!enabled().await);
}

#[tokio::test]
async fn network_peers_cannot_create_accounts_or_use_the_old_public_password() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = old_app(&tmp).await;
    let account = json!({ "username": "intruder", "password": "ClipVault#99" });

    application
        .post("/register")
        .with_ip(LAN_PEER)
        .json(account.clone())
        .await
        .assert_status(403);
    let users = application
        .scope(async || store::list_users().await)
        .await
        .expect("users");
    assert_eq!(users.len(), 1, "no account was created");

    let default_login = application
        .post("/login")
        .with_ip(LAN_PEER)
        .json(json!({ "username": "alex", "password": auth::OLD_PUBLIC_PASSWORD }))
        .await;
    default_login.assert_unprocessable();
    let cookie = default_login.cookie(SESSION_COOKIE).expect("cookie");
    application
        .get("/api/v1/state")
        .cookie(SESSION_COOKIE, cookie)
        .await
        .assert_status(401);

    application
        .post("/register")
        .json(account.clone())
        .await
        .assert_created();
    application
        .post("/login")
        .with_ip(LAN_PEER)
        .json(account)
        .await
        .assert_redirect();
}

/// Adds a preference whose value cannot be read as text.
async fn break_prefs(application: &Application) {
    application
        .scope(async || {
            laravel::db::query!("INSERT INTO app_prefs (key, value) VALUES ('broken', x'ff')")
                .insert()
                .await
        })
        .await
        .expect("break the preferences");
}

#[tokio::test]
async fn preferences_that_cannot_be_read_are_not_replaced_by_the_defaults() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;
    let change = async |body: Value| {
        application
            .put("/api/v1/prefs")
            .cookie(SESSION_COOKIE, &session)
            .header("sec-fetch-site", "same-origin")
            .json(body)
            .await
    };
    change(json!({ "accent": "blue", "lang": "pt" }))
        .await
        .assert_ok();
    break_prefs(&application).await;

    let refused = change(json!({ "theme": "light" })).await;
    assert_eq!(refused.status().as_u16(), 500);

    let prefs = application
        .scope(async || {
            laravel::db::query!("DELETE FROM app_prefs WHERE key = 'broken'")
                .delete()
                .await?;
            store::load_prefs().await
        })
        .await
        .expect("prefs");
    assert_eq!(prefs.accent.code(), "blue");
    assert_eq!(prefs.lang, "pt");
    assert_eq!(prefs.theme, "dark");
}

#[tokio::test]
async fn accounts_that_cannot_be_read_are_an_error_and_not_a_first_run() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let login = async || {
        application
            .post("/login")
            .json(json!({ "username": USER, "password": PASSWORD }))
            .await
    };

    application
        .scope(async || {
            laravel::db::query!("ALTER TABLE user_totp RENAME TO user_totp_gone")
                .statement()
                .await
        })
        .await
        .expect("hide the second factors");
    let unknown_second_factor = login().await;
    assert_eq!(unknown_second_factor.status().as_u16(), 500);

    application
        .scope(async || {
            laravel::db::query!("ALTER TABLE users RENAME TO users_gone")
                .statement()
                .await
        })
        .await
        .expect("hide the accounts");
    assert_eq!(application.get("/login").await.status().as_u16(), 500);
    assert_eq!(login().await.status().as_u16(), 500);
}

#[tokio::test]
async fn the_font_and_its_licence_are_served_before_signing_in() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    for (name, content_type) in [
        ("inter-400.woff2", "font/woff2"),
        ("inter-600.woff2", "font/woff2"),
        ("inter-700.woff2", "font/woff2"),
        ("Inter-OFL.txt", "text/plain; charset=utf-8"),
    ] {
        application
            .get(format!("/fonts/{name}"))
            .await
            .assert_ok()
            .assert_header("content-type", content_type);
    }
    application
        .get("/fonts/..%2Flogo.png")
        .await
        .assert_status(404);
}

#[tokio::test]
async fn the_learn_screen_comes_in_the_saved_language_with_its_pictures() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    application
        .scope(async || {
            let mut prefs = store::load_prefs().await?;
            prefs.lang = "pt".into();
            store::save_prefs(&prefs).await
        })
        .await
        .expect("language");
    let session = signed_in_cookie(&application).await;

    let page = application
        .get("/learn")
        .cookie(SESSION_COOKIE, &session)
        .header("x-inertia", "true")
        .header("x-inertia-version", app::BUILD_TAG)
        .await;
    page.assert_ok();
    let page = page.json();
    assert_eq!(page["component"], "Learn");
    assert_eq!(
        page["props"]["content"]["basics"]["heading"],
        "Um arquivo é como uma caixa"
    );

    for name in [
        "frame_1", "frame_2", "frame_3", "copy_1", "copy_3", "copy_10",
    ] {
        application
            .get(format!("/learn/images/{name}.jpg"))
            .cookie(SESSION_COOKIE, &session)
            .await
            .assert_ok()
            .assert_header("content-type", "image/jpeg");
    }
    application
        .get("/learn/images/other.jpg")
        .cookie(SESSION_COOKIE, &session)
        .await
        .assert_status(404);
}

const NEW_PASSWORD: &str = "NewClips#2026";

/// Posts from the app's own page, as the browser does.
async fn post_as(application: &Application, cookie: &str, uri: &str, body: Value) -> TestResponse {
    application
        .post(uri)
        .cookie(SESSION_COOKIE, cookie)
        .header("sec-fetch-site", "same-origin")
        .json(body)
        .await
}

#[tokio::test]
async fn a_password_change_ends_every_other_session_and_keeps_its_own() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let other = signed_in_cookie(&application).await;
    let mine = signed_in_cookie(&application).await;
    let status = async |cookie: &str, uri: &str| {
        application
            .get(uri)
            .cookie(SESSION_COOKIE, cookie)
            .await
            .status()
            .as_u16()
    };
    assert_eq!(status(&other, "/api/v1/state").await, 200);

    let changed = post_as(
        &application,
        &mine,
        "/api/v1/auth/password",
        json!({ "current_password": PASSWORD, "new_password": NEW_PASSWORD }),
    )
    .await;
    changed.assert_ok();
    changed.assert_dont_see(NEW_PASSWORD);
    let renewed = changed.cookie(SESSION_COOKIE).expect("a new session ID");
    assert_ne!(renewed, mine);
    assert_eq!(status(&renewed, "/api/v1/state").await, 200);

    for uri in ["/api/v1/state", "/media/1", "/thumb/1", "/telemetry"] {
        assert_eq!(status(&other, uri).await, 401, "{uri}");
    }
    let token = application
        .put("/telemetry/token")
        .cookie(SESSION_COOKIE, &other)
        .header("sec-fetch-site", "same-origin")
        .json(json!({ "token": "made-up" }))
        .await;
    assert_eq!(token.status().as_u16(), 401);
    for page in ["/", "/biblioteca", "/historico", "/configuracoes", "/learn"] {
        application
            .get(page)
            .cookie(SESSION_COOKIE, &other)
            .await
            .assert_redirect_to("/login");
    }
    application
        .get("/login")
        .cookie(SESSION_COOKIE, &other)
        .await
        .assert_ok();
    post_as(
        &application,
        &other,
        "/api/v1/auth/backup-codes/regenerate",
        json!({ "password": NEW_PASSWORD }),
    )
    .await
    .assert_status(401);
}

#[tokio::test]
async fn the_new_account_routes_refuse_other_sites_and_wrong_passwords() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;
    for (uri, body) in [
        (
            "/api/v1/auth/password",
            json!({ "current_password": PASSWORD, "new_password": NEW_PASSWORD }),
        ),
        (
            "/api/v1/auth/backup-codes/regenerate",
            json!({ "password": PASSWORD }),
        ),
    ] {
        let forged = application
            .post(uri)
            .cookie(SESSION_COOKIE, &session)
            .header("sec-fetch-site", "cross-site")
            .json(body)
            .await;
        assert_eq!(forged.status().as_u16(), 403, "{uri}");
    }

    let codes_url = "/api/v1/auth/backup-codes/regenerate";
    let wrong = json!({ "password": "wrong-password" });
    let refused = post_as(&application, &session, codes_url, wrong.clone()).await;
    refused.assert_unprocessable();
    assert_eq!(refused.json()["error"], "Wrong current password.");
    for _ in 0..4 {
        post_as(&application, &session, codes_url, wrong.clone())
            .await
            .assert_unprocessable();
    }
    let slowed = post_as(&application, &session, codes_url, wrong).await;
    assert!(
        slowed.json()["error"]
            .as_str()
            .expect("message")
            .starts_with("Too many failed attempts.")
    );
}

#[tokio::test]
async fn the_account_from_before_signs_in_here_and_is_told_to_change_its_password() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = old_app(&tmp).await;
    let default_password = async |cookie: &str| {
        let page = application
            .get("/biblioteca")
            .cookie(SESSION_COOKIE, cookie)
            .header("x-inertia", "true")
            .header("x-inertia-version", app::BUILD_TAG)
            .await;
        page.assert_ok();
        page.json()["props"]["auth"]["default_password"].clone()
    };
    let session = cookie_of(&application, "alex", auth::OLD_PUBLIC_PASSWORD).await;
    assert_eq!(default_password(&session).await, true);

    let codes = post_as(
        &application,
        &session,
        "/api/v1/auth/backup-codes/regenerate",
        json!({ "password": auth::OLD_PUBLIC_PASSWORD }),
    )
    .await;
    codes.assert_ok();
    assert_eq!(
        codes.json()["backup_codes"].as_array().map(Vec::len),
        Some(5)
    );

    let changed = post_as(
        &application,
        &session,
        "/api/v1/auth/password",
        json!({ "current_password": auth::OLD_PUBLIC_PASSWORD, "new_password": NEW_PASSWORD }),
    )
    .await;
    changed.assert_ok();
    let renewed = changed.cookie(SESSION_COOKIE).expect("cookie");
    assert_eq!(default_password(&renewed).await, false);
}

#[tokio::test]
async fn refused_registrations_and_recoveries_are_answers_and_not_server_errors() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    for account in [
        json!({ "username": USER, "password": NEW_PASSWORD }),
        json!({ "username": "ab", "password": NEW_PASSWORD }),
        json!({ "username": "someone", "password": "weak" }),
    ] {
        application
            .post("/register")
            .json(account)
            .await
            .assert_unprocessable();
    }
    let recovery = application
        .post("/recover-password")
        .json(json!({ "username": USER, "backup_code": "AAAA-BBBB", "new_password": NEW_PASSWORD }))
        .await;
    recovery.assert_unprocessable();
    assert_eq!(recovery.json()["error"], "Invalid username or backup code.");
}

#[tokio::test]
async fn a_failing_database_is_not_quoted_to_the_page() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;
    application
        .scope(async || {
            laravel::db::query!("ALTER TABLE user_backup_codes RENAME TO user_backup_codes_gone")
                .statement()
                .await
        })
        .await
        .expect("hide the codes");

    let failed = post_as(
        &application,
        &session,
        "/api/v1/auth/backup-codes/regenerate",
        json!({ "password": PASSWORD }),
    )
    .await;
    assert_eq!(failed.status().as_u16(), 500);
    assert_eq!(
        failed.json()["error"],
        "The account could not be updated. Try again."
    );
    let registration = application
        .post("/register")
        .json(json!({ "username": "someone", "password": NEW_PASSWORD }))
        .await;
    assert_eq!(registration.status().as_u16(), 500);
    registration.assert_dont_see("user_backup_codes");
}

#[tokio::test]
async fn the_sign_in_form_waits_after_failures_and_the_network_cannot_clear_them() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = old_app(&tmp).await;
    let login = async |password: &str| {
        application
            .post("/login")
            .header("x-inertia", "true")
            .header("x-inertia-version", app::BUILD_TAG)
            .json(json!({ "username": "alex", "password": password }))
            .await
    };
    for _ in 0..5 {
        let refused = login("wrong-password").await;
        refused.assert_unprocessable();
        assert_eq!(
            refused.json()["props"]["error"],
            "Invalid username or password."
        );
    }
    application
        .post("/login")
        .with_ip(LAN_PEER)
        .json(json!({ "username": "alex", "password": auth::OLD_PUBLIC_PASSWORD }))
        .await
        .assert_unprocessable();
    let slowed = login(auth::OLD_PUBLIC_PASSWORD).await;
    slowed.assert_unprocessable();
    assert!(
        slowed.json()["props"]["error"]
            .as_str()
            .expect("message")
            .starts_with("Too many failed attempts.")
    );
}

#[tokio::test]
async fn a_new_installation_asks_to_create_the_first_account_and_then_to_sign_in() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = empty_app(&tmp).await;
    assert_eq!(login_props(&application).await["first_setup"], true);
    let refused = application
        .post("/login")
        .header("x-inertia", "true")
        .header("x-inertia-version", app::BUILD_TAG)
        .json(json!({ "username": "alex", "password": auth::OLD_PUBLIC_PASSWORD }))
        .await;
    refused.assert_unprocessable();
    assert_eq!(
        refused.json()["props"]["error"],
        "Invalid username or password."
    );

    let created = application
        .post("/register")
        .json(json!({ "username": USER, "password": PASSWORD }))
        .await;
    created.assert_created();
    assert_eq!(created.json()["session"]["is_admin"], true);
    let session = created.cookie(SESSION_COOKIE).expect("signed in at once");
    application
        .get("/biblioteca")
        .cookie(SESSION_COOKIE, session)
        .await
        .assert_ok();
    assert_eq!(login_props(&application).await["first_setup"], false);
}

/// Before, an account nobody had used yet opened on account creation.
#[tokio::test]
async fn an_installation_with_an_account_opens_on_sign_in_even_if_it_was_never_used() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = old_app(&tmp).await;
    assert_eq!(login_props(&application).await["first_setup"], false);
}

#[tokio::test]
async fn a_session_of_an_account_that_does_not_exist_is_refused() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = empty_app(&tmp).await;
    for name in ["alex", "local"] {
        let forged = json!({ "auth_user": { "username": name, "is_admin": true } });
        application
            .get("/api/v1/state")
            .with_session(&forged)
            .await
            .assert_status(401);
        application
            .get("/biblioteca")
            .with_session(&forged)
            .await
            .assert_redirect_to("/login");
    }
}

#[tokio::test]
async fn download_cancel_route_enforces_auth_and_csrf_and_cancels_active_jobs() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;

    let (job_id, cancel_flag) = app::http::jobs::start_download();
    let uri = format!("/api/v1/downloads/{job_id}/cancel");

    // Anonymous requests must be refused with 401 without flipping the flag.
    application.post(&uri).await.assert_status(401);
    assert!(!cancel_flag.load(std::sync::atomic::Ordering::Relaxed));

    // Cross-site requests without a CSRF token must be refused with 403.
    let forged = application
        .post(&uri)
        .cookie(SESSION_COOKIE, &session)
        .header("sec-fetch-site", "cross-site")
        .await;
    assert_eq!(forged.status().as_u16(), 403);
    assert!(!cancel_flag.load(std::sync::atomic::Ordering::Relaxed));

    // Authenticated same-origin request cancels the job cleanly.
    let ok = application
        .post(&uri)
        .cookie(SESSION_COOKIE, &session)
        .header("sec-fetch-site", "same-origin")
        .await;
    ok.assert_ok();
    assert_eq!(ok.json()["cancelled"], true);
    assert!(cancel_flag.load(std::sync::atomic::Ordering::Relaxed));
    assert!(app::http::jobs::is_cancelled(&job_id));

    // Unknown job IDs return 404.
    application
        .post("/api/v1/downloads/dl-does-not-exist/cancel")
        .cookie(SESSION_COOKIE, &session)
        .header("sec-fetch-site", "same-origin")
        .await
        .assert_status(404);
}

#[tokio::test]
async fn subtitle_route_serves_owned_companion_files_and_blocks_path_traversal() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = seeded_app(&tmp).await;
    let session = signed_in_cookie(&application).await;
    let vault_root = tmp.path().join("vaults");

    let asset_id = application
        .scope(async || {
            let vault = store::create_vault("subs_vault", None, "", &vault_root).await?;
            let video_dir = std::path::Path::new(&vault.folder_path).join("video");
            std::fs::create_dir_all(&video_dir).expect("video dir");
            let clip_path = video_dir.join("clip_sub.mp4");
            let owned_vtt = video_dir.join("clip_sub.en.vtt");
            let sibling_vtt = video_dir.join("other_clip.en.vtt");
            let outside_secret = std::path::Path::new(&vault.folder_path).join("secret.vtt");
            std::fs::write(&clip_path, b"video-bytes").expect("clip");
            std::fs::write(&owned_vtt, b"WEBVTT\n\n00:00.000 --> 00:01.000\nHello\n")
                .expect("owned sub");
            std::fs::write(&sibling_vtt, b"WEBVTT\n\n00:00.000 --> 00:01.000\nOther\n")
                .expect("sibling sub");
            std::fs::write(&outside_secret, b"WEBVTT\n\nSecret\n").expect("outside sub");

            store::create_asset(&store::NewAssetRecord {
                vault_id: vault.id,
                category_id: None,
                title: "clip_sub".into(),
                file_name: "clip_sub.mp4".into(),
                file_path: clip_path.to_string_lossy().into_owned(),
                format: "mp4".into(),
                platform: "youtube".into(),
                source_url: String::new(),
                duration_secs: 10.0,
                width: 1280,
                height: 720,
                size_bytes: 11,
                thumbnail_path: String::new(),
            })
            .await
        })
        .await
        .expect("seed asset with companion subtitle");

    // Listing endpoint exposes only companion subtitles and omits local paths.
    let list_resp = application
        .get(format!("/api/v1/assets/{asset_id}/subtitles"))
        .cookie(SESSION_COOKIE, &session)
        .await;
    list_resp.assert_ok();
    let subs = list_resp.json()["subtitles"]
        .as_array()
        .expect("subtitles array")
        .clone();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0]["file_name"], "clip_sub.en.vtt");
    assert_eq!(subs[0]["lang"], "en");
    assert_eq!(subs[0]["format"], "vtt");
    assert!(subs[0].get("file_path").is_none());

    // Valid companion subtitle is served inline with the right MIME type.
    let ok = application
        .get(format!("/media/{asset_id}/subtitles/clip_sub.en.vtt"))
        .cookie(SESSION_COOKIE, &session)
        .await;
    ok.assert_ok()
        .assert_header("content-type", "text/vtt; charset=utf-8")
        .assert_header(
            "content-disposition",
            "inline; filename=\"clip_sub.en.vtt\"",
        );

    // Unowned sibling subtitles and every path-traversal pattern must return 404.
    for bad in [
        "other_clip.en.vtt",
        "..%2Fsecret.vtt",
        "..%5Csecret.vtt",
        "..%2F..%2Fdoclip-test.sqlite",
        "secret.vtt",
    ] {
        application
            .get(format!("/media/{asset_id}/subtitles/{bad}"))
            .cookie(SESSION_COOKIE, &session)
            .await
            .assert_status(404);
    }
}
