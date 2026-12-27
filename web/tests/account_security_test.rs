//! Passwords, backup codes, two-factor codes and the wait after failures, through the store the
//! three apps share. Every password and secret here is made up.

use std::num::NonZeroU32;

use app::auth;
use app::store::{self, Refused};
use laravel::Application;
use laravel::db;
use laravel::testing::MakesConsoleRequests as _;

const NOW: u64 = 2_000_000_000;
const USER: &str = "maria_test";
const PASSWORD: &str = "Clips#Test2026";
const FIRST: &str = "FirstPass#2026";
const SECOND: &str = "SecondPass#2026";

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

/// The account that versions before 0.17 created in every new database.
async fn add_old_account() {
    let (iterations, salt, digest) = auth::hash_password(auth::OLD_PUBLIC_PASSWORD).expect("hash");
    let (salt, digest) = (auth::encode_hex(&salt), auth::encode_hex(&digest));
    let iterations = i64::from(iterations);
    db::query!(
        "INSERT INTO users (username, iterations, salt, digest, is_admin)
         VALUES ('alex', {iterations}, {salt}, {digest}, 1)"
    )
    .insert()
    .await
    .expect("old account");
}

fn refusal<T: std::fmt::Debug>(result: laravel::Result<T>) -> String {
    let error = result.expect_err("refused");
    error
        .downcast_ref::<Refused>()
        .unwrap_or_else(|| panic!("a failure instead of a refusal: {error}"))
        .0
        .clone()
}

fn waiting(seconds: u64) -> String {
    format!("Too many failed attempts. Wait {seconds} seconds and try again.")
}

async fn signs_in(username: &str, password: &str) -> bool {
    store::sign_in_with_password(username, password)
        .await
        .expect("sign in")
        .is_some()
}

/// Turns two-factor sign-in on for `username` and returns the secret.
async fn enable_totp(username: &str) -> String {
    let secret = auth::generate_totp_secret().expect("secret");
    let code = auth::totp_code_at(&secret, auth::unix_now()).expect("code");
    store::enable_user_totp(username, &secret, &code)
        .await
        .expect("enable 2FA");
    secret
}

#[tokio::test]
async fn a_new_database_has_no_account_and_the_first_one_created_is_the_administrator() {
    let tmp = tempfile::tempdir().expect("temp dir");
    empty_app(&tmp)
        .await
        .scope(async || {
            assert!(store::list_users().await?.is_empty());
            assert!(!signs_in("alex", auth::OLD_PUBLIC_PASSWORD).await);

            let created = store::register_user_account(USER, PASSWORD).await?;
            assert!(created.session.is_admin);
            let users = store::list_users().await?;
            assert_eq!(users.len(), 1);
            assert!(users[0].is_admin);
            let session = store::sign_in_with_password(" Maria_Test ", PASSWORD)
                .await?
                .expect("own account");
            assert!(session.is_admin && !session.default_password);
            assert!(!signs_in(USER, "not-the-password").await);
            assert!(!signs_in("nobody_here", PASSWORD).await);
            assert!(!signs_in(USER, "").await);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("first account");
}

#[tokio::test]
async fn an_account_from_before_keeps_working_and_is_told_apart() {
    let tmp = tempfile::tempdir().expect("temp dir");
    empty_app(&tmp)
        .await
        .scope(async || {
            add_old_account().await;
            let old = store::sign_in_with_password("alex", auth::OLD_PUBLIC_PASSWORD)
                .await?
                .expect("the old account");
            assert!(old.default_password);
            assert_eq!(old.session_version, 0);

            store::register_user_account(USER, PASSWORD).await?;
            assert!(
                signs_in("alex", auth::OLD_PUBLIC_PASSWORD).await,
                "another account does not lock the old one"
            );
            let codes = store::regenerate_backup_codes("alex", auth::OLD_PUBLIC_PASSWORD).await?;
            store::reset_password_with_backup_code("alex", &codes[0], FIRST).await?;
            assert!(signs_in("alex", FIRST).await);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("old account");
}

#[tokio::test]
async fn a_password_change_needs_the_current_one_and_a_strong_new_one_and_ends_sessions() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            let before = store::sign_in_with_password(USER, PASSWORD)
                .await?
                .expect("own account");

            let wrong = store::change_password(USER, "wrong-password", FIRST).await;
            assert_eq!(refusal(wrong), "Wrong current password.");
            let weak = store::change_password(USER, PASSWORD, "weakpass").await;
            assert!(refusal(weak).contains("uppercase"));
            let same = store::change_password(USER, PASSWORD, PASSWORD).await;
            assert!(refusal(same).contains("different"));
            assert!(store::is_session_current(&before).await?);

            let after = store::change_password(USER, PASSWORD, FIRST).await?;
            assert_eq!(after.session_version, 1);
            assert!(!after.default_password);
            assert!(!store::is_session_current(&before).await?);
            assert!(store::is_session_current(&after).await?);
            assert!(!signs_in(USER, PASSWORD).await);
            assert!(signs_in(USER, FIRST).await);

            // The history says it happened, without either password.
            let entries = store::list_history(20, None).await?;
            assert!(entries.iter().any(|e| e.action == "password_changed"));
            assert!(
                entries
                    .iter()
                    .all(|e| !format!("{e:?}").contains(FIRST) && !e.details.contains(PASSWORD))
            );
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("change");
}

#[tokio::test]
async fn new_backup_codes_replace_the_old_ones_and_each_recovers_once() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            let created = store::register_user_account("codes_user", FIRST).await?;
            let old = created.backup_codes;

            let wrong = store::regenerate_backup_codes("codes_user", "wrong-password").await;
            assert_eq!(refusal(wrong), "Wrong current password.");
            let new = store::regenerate_backup_codes("codes_user", FIRST).await?;
            assert_eq!(new.len(), 5);
            assert!(new.iter().all(|code| !old.contains(code)));
            let stored = db::query!(
                "SELECT COUNT(*) FROM user_backup_codes c
                  INNER JOIN users u ON u.id = c.user_id
                  WHERE u.username = 'codes_user'"
            )
            .scalar::<i64>()
            .await?;
            assert_eq!(stored, Some(5), "the old codes are gone");
            let stale = store::reset_password_with_backup_code("codes_user", &old[0], SECOND).await;
            assert_eq!(refusal(stale), "Invalid username or backup code.");
            let unknown =
                store::reset_password_with_backup_code("nobody_at_all", &new[0], SECOND).await;
            assert_eq!(refusal(unknown), "Invalid username or backup code.");

            let session =
                store::reset_password_with_backup_code("codes_user", &new[0], SECOND).await?;
            assert_eq!(session.session_version, 1);
            assert!(!store::is_session_current(&created.session).await?);
            assert!(store::is_session_current(&session).await?);
            let again = store::reset_password_with_backup_code("codes_user", &new[0], FIRST).await;
            assert_eq!(refusal(again), "Invalid username or backup code.");
            assert!(signs_in("codes_user", SECOND).await);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("codes");
}

#[tokio::test]
async fn a_code_of_either_kind_works_once_even_when_sent_twice_at_the_same_time() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            let created = store::register_user_account("totp_user", FIRST).await?;
            let secret = enable_totp("totp_user").await;
            let verify = async |code: &str, now: u64| {
                store::verify_user_totp_or_backup_at("totp_user", code, now).await
            };
            let code_at = |now| auth::totp_code_at(&secret, now).expect("code");

            assert!(verify(&code_at(NOW), NOW).await?);
            assert!(!verify(&code_at(NOW), NOW).await?, "replayed");
            assert!(!verify(&code_at(NOW), NOW + 30).await?, "replayed later");
            assert!(
                !verify(&code_at(NOW - 30), NOW).await?,
                "older than the last"
            );
            assert!(verify(&code_at(NOW + 30), NOW + 30).await?);

            let code = code_at(NOW + 90);
            let (one, two) = tokio::join!(verify(&code, NOW + 90), verify(&code, NOW + 90));
            assert_eq!(u8::from(one?) + u8::from(two?), 1, "one of the two passes");

            let backup = &created.backup_codes[0];
            let (one, two) = tokio::join!(verify(backup, NOW + 90), verify(backup, NOW + 90));
            assert_eq!(u8::from(one?) + u8::from(two?), 1, "one of the two passes");
            assert!(!verify(backup, NOW + 90).await?);

            // A clock that was far ahead must not leave the codes refused after it is fixed.
            assert!(verify(&code_at(NOW + 90_000), NOW + 90_000).await?);
            assert!(verify(&code_at(NOW + 300), NOW + 300).await?);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("codes work once");
}

#[tokio::test]
async fn two_recoveries_with_one_code_at_the_same_time_pass_once() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            let created = store::register_user_account("race_user", FIRST).await?;
            let code = &created.backup_codes[0];
            let (one, two) = tokio::join!(
                store::reset_password_with_backup_code("race_user", code, SECOND),
                store::reset_password_with_backup_code("race_user", code, "ThirdPass#2026"),
            );
            assert_ne!(one.is_ok(), two.is_ok(), "{one:?} {two:?}");
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("race");
}

#[tokio::test]
async fn failures_in_a_row_make_known_and_unknown_names_wait_and_success_starts_over() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            // The unknown name gets the same answers, so a wait does not tell which names exist.
            for name in [USER, "no_such_name"] {
                let try_at = async |password: &str, now: u64| {
                    store::sign_in_with_password_at(name, password, now).await
                };
                let mut now = NOW;
                for _ in 0..5 {
                    assert!(try_at("wrong-password", now).await?.is_none());
                }
                for wait in [5, 10, 20, 40, 60, 60] {
                    assert_eq!(refusal(try_at(PASSWORD, now).await), waiting(wait));
                    assert_eq!(
                        refusal(try_at("wrong-password", now + wait - 1).await),
                        waiting(1)
                    );
                    now += wait;
                    assert!(try_at("wrong-password", now).await?.is_none());
                }
                now += 60;
                let right = try_at(PASSWORD, now).await?;
                assert_eq!(right.is_some(), name == USER);
                if name == USER {
                    for _ in 0..5 {
                        assert!(try_at("wrong-password", now).await?.is_none());
                    }
                }
            }
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("waits");
}

#[tokio::test]
async fn guesses_sent_together_are_not_all_looked_at() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            let guess = || store::sign_in_with_password_at(USER, "wrong-password", NOW);
            let results = tokio::join!(
                guess(),
                guess(),
                guess(),
                guess(),
                guess(),
                guess(),
                guess(),
                guess()
            );
            let results = [
                results.0, results.1, results.2, results.3, results.4, results.5, results.6,
                results.7,
            ];
            let looked_at = results.iter().filter(|result| result.is_ok()).count();
            assert_eq!(looked_at, 5, "{results:?}");
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("parallel guesses");
}

#[tokio::test]
async fn knowing_the_password_does_not_give_unlimited_two_factor_guesses() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            store::register_user_account("guess_user", FIRST).await?;
            enable_totp("guess_user").await;
            let password =
                async |now| store::sign_in_with_password_at("guess_user", FIRST, now).await;
            let code = async |now| {
                store::verify_user_totp_or_backup_at("guess_user", "not-a-code", now).await
            };
            for _ in 0..5 {
                assert!(password(NOW).await?.is_some());
                assert!(!code(NOW).await?);
            }
            assert_eq!(refusal(password(NOW).await), waiting(5));
            assert_eq!(refusal(code(NOW).await), waiting(5));
            assert!(password(NOW + 5).await?.is_some(), "the wait is over");
            assert!(!code(NOW + 5).await?);
            assert_eq!(refusal(code(NOW + 5).await), waiting(10));
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("2FA guesses");
}

#[tokio::test]
async fn a_right_password_does_not_clear_the_wait_of_a_wrong_code_sent_with_it() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            store::register_user_account("both_user", FIRST).await?;
            enable_totp("both_user").await;
            let code = || store::verify_user_totp_or_backup_at("both_user", "not-a-code", NOW);
            for _ in 0..3 {
                assert!(!code().await?);
            }
            // `join!` does not decide which attempt is counted first, so the code is only sent
            // once the password's is recorded, while its hash is still being checked.
            let code_after_the_password_is_counted = async {
                for _ in 0..1_000 {
                    let counted = db::query!(
                        "SELECT s.failed_attempts FROM user_security s
                          INNER JOIN users u ON u.id = s.user_id
                          WHERE u.username = 'both_user'"
                    )
                    .scalar::<i64>()
                    .await?;
                    if counted == Some(4) {
                        break;
                    }
                    tokio::task::yield_now().await;
                }
                code().await
            };
            let (password, wrong) = tokio::join!(
                store::sign_in_with_password_at("both_user", FIRST, NOW),
                code_after_the_password_is_counted
            );
            assert!(password?.is_some());
            assert!(!wrong?);
            assert_eq!(refusal(code().await), waiting(5));
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("wait kept");
}

#[tokio::test]
async fn the_code_that_turns_two_factor_on_does_not_sign_in() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            store::register_user_account("once_user", FIRST).await?;
            let secret = auth::generate_totp_secret().expect("secret");
            let now = auth::unix_now();
            let code = auth::totp_code_at(&secret, now).expect("code");
            store::enable_user_totp("once_user", &secret, &code).await?;
            assert!(!store::verify_user_totp_or_backup_at("once_user", &code, now).await?);
            let next = auth::totp_code_at(&secret, now + 30).expect("code");
            assert!(store::verify_user_totp_or_backup_at("once_user", &next, now + 30).await?);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("used code");
}

#[tokio::test]
async fn an_older_hash_is_replaced_at_sign_in_without_ending_sessions() {
    let tmp = tempfile::tempdir().expect("temp dir");
    seeded_app(&tmp)
        .await
        .scope(async || {
            let salt = [7u8; 16];
            let mut digest = [0u8; 32];
            ring::pbkdf2::derive(
                ring::pbkdf2::PBKDF2_HMAC_SHA256,
                NonZeroU32::new(100_000).expect("not zero"),
                &salt,
                PASSWORD.as_bytes(),
                &mut digest,
            );
            let (salt, digest) = (auth::encode_hex(&salt), auth::encode_hex(&digest));
            db::query!("UPDATE users SET iterations = 100000, salt = {salt}, digest = {digest}")
                .update()
                .await?;
            let iterations = async || {
                db::query!("SELECT iterations FROM users")
                    .scalar::<i64>()
                    .await
            };

            assert!(!signs_in(USER, "wrong-password").await);
            assert_eq!(iterations().await?, Some(100_000));
            let session = store::sign_in_with_password(USER, PASSWORD)
                .await?
                .expect("own account");
            let upgraded = i64::from(auth::USER_PASSWORD_ITERATIONS);
            assert_eq!(iterations().await?, Some(upgraded));
            assert!(store::is_session_current(&session).await?);
            assert!(signs_in(USER, PASSWORD).await);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("upgrade");
}

#[tokio::test]
async fn a_database_from_before_the_security_table_opens_with_its_users() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let application = empty_app(&tmp).await;
    application.scope(async || add_old_account().await).await;
    // Back to the state of the seventh migration.
    application
        .scope(async || {
            db::query!("DROP TABLE user_security").statement().await?;
            db::query!("DELETE FROM migrations WHERE migration LIKE '%add_user_security'")
                .delete()
                .await
        })
        .await
        .expect("previous schema");
    let migrate = application.command("migrate --force").await;
    assert_eq!(migrate.exit_code(), 0, "{}", migrate.error_output());
    application
        .scope(async || {
            let session = store::sign_in_with_password("alex", auth::OLD_PUBLIC_PASSWORD)
                .await?
                .expect("alex");
            // A session saved before the change carries no counter and stays valid.
            let old: app::domain::AuthSession =
                serde_json::from_str(r#"{"username":"alex","is_admin":true}"#).expect("session");
            assert!(store::is_session_current(&old).await?);
            assert!(store::is_session_current(&session).await?);
            Ok::<_, laravel::Error>(())
        })
        .await
        .expect("upgraded database");
}
