//! First-run account creation, sign-in, backup-code recovery, and offline TOTP 2FA.

use std::time::Duration;

use anyhow::{Result, bail};
use serde_json::json;

use super::{FIRST_RUN, Scenario};
use crate::driver::{any, button, field};
use crate::runner::Context;
use crate::totp;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        id: FIRST_RUN,
        screen: "First run",
        title: "First run: create account, check password rules, copy 5 codes and enter",
        run: first_run,
    },
    Scenario {
        id: "sign-in",
        screen: "Sign in",
        title: "Sign in: wrong password, 5-failure wait, remember, theme toggle and sign out",
        run: sign_in,
    },
    Scenario {
        id: "recovery",
        screen: "Recovery",
        title: "Recovery: reset password with a backup code and refuse reusing the same code",
        run: recovery,
    },
    Scenario {
        id: "two-factor",
        screen: "Two-factor",
        title: "Two-factor: enable TOTP with real code, sign in with TOTP, then disable",
        run: two_factor,
    },
];

fn sign_out(c: &mut Context) -> Result<()> {
    c.click(&button("Logout").in_sidebar())?;
    c.see(&button("Sign in"))
}

fn first_run(c: &mut Context) -> Result<()> {
    let (username, password) = (c.username.clone(), c.password.clone());

    c.step("See Create your account form controls", |c| {
        c.see(&button("Create account"))?;
        c.see(&field("Username"))?;
        c.see(&field("Password"))
    })?;

    c.step("Create the first account and receive 5 backup codes", |c| {
        c.fill("Username", &username)?;
        c.fill("Password", &password)?;
        if c.ui.has_enabled(&button("Show password")) {
            c.click(&button("Show password"))?;
            if c.ui.has_enabled(&button("Hide password")) {
                c.click(&button("Hide password"))?;
            }
        }
        c.click(&button("Create account"))?;
        c.see(&button("Copy the codes"))
    })?;

    c.step("Copy the 5 backup codes to clipboard", |c| {
        c.click(&button("Copy the codes"))?;
        c.ui.pause(Duration::from_secs(1))?;
        c.backup_codes = c
            .clipboard()?
            .split_whitespace()
            .filter(|word| word.len() == 9 && word.matches('-').count() == 1)
            .map(str::to_owned)
            .collect();

        if c.backup_codes.len() != 5 {
            bail!(
                "expected 5 XXXX-XXXX backup codes on clipboard, found {}",
                c.backup_codes.len()
            );
        }

        Ok(())
    })?;

    c.step(
        "Enter DoClip and verify settings via MCP (no alex account)",
        |c| {
            c.click(&button("Enter DoClip"))?;
            c.signed_in()?;
            let settings = c.mcp("get_settings", json!({}))?;
            if settings["prefs"]["setup_completed"] != json!(true) {
                bail!("get_settings did not mark setup_completed=true: {settings}");
            }
            // Verify no default `alex` account can sign in.
            sign_out(c)?;
            c.ui.replace(&field("Username"), 40, "alex")?;
            c.ui.replace(&field("Password"), 64, "alex123")?;
            c.click(&button("Sign in"))?;
            c.ui.pause(Duration::from_secs(2))?;
            if c.ui.has(&any("Library").in_sidebar()) {
                bail!("fresh database allowed signing in with default alex/alex123 account");
            }
            c.sign_in()
        },
    )
}

fn sign_in(c: &mut Context) -> Result<()> {
    c.step(
        "Sign out from the sidebar and toggle theme on Sign in",
        |c| {
            sign_out(c)?;
            if c.ui.has(&button("Light theme")) {
                c.click(&button("Light theme"))?;
                c.see(&button("Dark theme"))?;
                c.click(&button("Dark theme"))?;
                c.see(&button("Light theme"))?;
            } else {
                c.click(&button("Dark theme"))?;
                c.see(&button("Light theme"))?;
                c.click(&button("Light theme"))?;
                c.see(&button("Dark theme"))?;
            }
            Ok(())
        },
    )?;

    c.step(
        "Refuse wrong passwords and check behavior after 5 failures",
        |c| {
            let username = c.username.clone();
            c.ui.replace(&field("Username"), 40, &username)?;
            for attempt in 1..=5 {
                c.ui.replace(&field("Password"), 64, &format!("Wrong-Pass-{attempt}!"))?;
                c.click(&button("Sign in"))?;
                c.ui.pause(Duration::from_millis(900))?;
                if c.ui.has(&any("Library").in_sidebar()) {
                    bail!("wrong password #{attempt} opened the app");
                }
            }
            c.see(&button("Sign in"))
        },
    )?;

    c.step(
        "Check remember login and sign in with the right password",
        |c| {
            let (username, password) = (c.username.clone(), c.password.clone());
            c.ui.replace(&field("Username"), 40, &username)?;
            c.ui.replace(&field("Password"), 64, &password)?;
            c.tick("Remember username & password")?;
            c.click(&button("Sign in"))?;
            c.signed_in()
        },
    )?;

    c.step("Sign out and confirm remembered sign-in works", |c| {
        sign_out(c)?;
        c.click(&button("Sign in"))?;
        c.signed_in()
    })
}

fn recovery(c: &mut Context) -> Result<()> {
    let used_code = c.backup_codes.first().cloned().unwrap_or_default();

    c.step(
        "Open Forgot the password and recover with backup code #1",
        |c| {
            if used_code.is_empty() {
                bail!("no backup codes captured in first-run");
            }
            sign_out(c)?;
            c.click(&button("Forgot the password"))?;
            c.see(&button("Recover account"))?;

            let username = c.username.clone();
            let new_password = "Recovered-Pass-2!";
            c.ui.replace(&field("Username"), 40, &username)?;
            c.fill("XXXX-XXXX", &used_code)?;
            c.ui.replace(&field("Password"), 64, new_password)?;
            c.click(&button("Recover account"))?;
            c.signed_in()?;
            c.password = new_password.to_owned();
            Ok(())
        },
    )?;

    c.step(
        "Refuse reusing the spent backup code and accept only the new password",
        |c| {
            sign_out(c)?;
            c.click(&button("Forgot the password"))?;
            c.see(&button("Recover account"))?;

            let username = c.username.clone();
            c.ui.replace(&field("Username"), 40, &username)?;
            c.fill("XXXX-XXXX", &used_code)?;
            c.ui.replace(&field("Password"), 64, "Should-Fail-3!")?;
            c.click(&button("Recover account"))?;
            c.ui.pause(Duration::from_secs(2))?;
            if c.ui.has(&any("Library").in_sidebar()) {
                bail!("a previously used backup code was accepted a second time");
            }

            c.click(&button("Back to sign in"))?;
            c.see(&button("Sign in"))?;
            // Confirm old password fails and new password succeeds.
            c.ui.replace(&field("Username"), 40, &username)?;
            c.ui.replace(&field("Password"), 64, crate::sandbox::PASSWORD)?;
            c.click(&button("Sign in"))?;
            c.ui.pause(Duration::from_secs(2))?;
            if c.ui.has(&any("Library").in_sidebar()) {
                bail!("old password still worked after recovery");
            }
            c.sign_in()
        },
    )
}

fn two_factor(c: &mut Context) -> Result<()> {
    let mut secret = String::new();
    let mut enabled_step: i64 = 0;

    c.step(
        "Enable offline TOTP 2FA in Settings with a real code",
        |c| {
            c.nav("Settings")?;
            c.click(&any("Account and security"))?;
            c.click(&button("Turn on"))?;
            c.see(&button("Copy the key"))?;
            c.click(&button("Copy the key"))?;
            c.ui.pause(Duration::from_secs(1))?;
            secret = c.clipboard()?.trim().to_owned();
            if secret.len() < 16 {
                bail!("expected Base32 TOTP secret on clipboard, got {secret:?}");
            }
            enabled_step = totp::current_step()?;
            let code = totp::code_at_step(&secret, enabled_step)?;
            c.fill("123456", &code)?;
            c.click(&button("Verify & Enable 2FA"))?;
            c.see(&button("Turn off"))
        },
    )?;

    c.step(
        "Sign out and verify Two-Factor sign-in with real TOTP code",
        |c| {
            sign_out(c)?;
            let (username, password) = (c.username.clone(), c.password.clone());
            c.ui.replace(&field("Username"), 40, &username)?;
            c.ui.replace(&field("Password"), 64, &password)?;
            c.click(&button("Sign in"))?;
            c.see(&button("Verify & Sign In"))?;

            // Replay protection rejects reusing `enabled_step`; pick the next valid step within ±1.
            let login_step = totp::current_step()?.max(enabled_step + 1);
            let login_code = totp::code_at_step(&secret, login_step)?;
            c.fill("123456", &login_code)?;
            c.click(&button("Verify & Sign In"))?;
            c.signed_in()
        },
    )?;

    c.step("Disable 2FA in Settings with current password", |c| {
        let password = c.password.clone();
        c.nav("Settings")?;
        c.click(&any("Account and security"))?;
        c.see(&button("Turn off"))?;
        c.fill("Password or 6-digit code", &password)?;
        c.click(&button("Turn off"))?;
        c.see(&button("Turn on"))
    })
}
