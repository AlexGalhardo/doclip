//! Runs scenarios one after another in one session of the app, as a person would, and starts the app again after a
//! failure so that one broken screen does not fail the ones after it.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result, bail};
use serde_json::{Value, json};

use crate::driver::{Driver, InputMode, Press, Query, any, button, checkbox, field};
use crate::issues;
use crate::media_probe::{self, MediaInfo};
use crate::report::{self, CoverageSummary, ScenarioResult, SiteNotice, StepResult};
use crate::sandbox::{Binaries, PASSWORD, Sandbox, TestFixtures, USERNAME};
use crate::scenarios::{self, Scenario};
use crate::win32;

#[derive(Clone, Debug)]
pub struct Options {
    /// Ids of the scenarios to run; empty: all. First-run account creation always runs first.
    pub only: Vec<String>,
    pub mode: InputMode,
    /// Pause after each action.
    pub pace: Duration,
    /// Leave the app open when the run ends.
    pub keep_open: bool,
    /// Each run writes its report in a folder of its own below this one.
    pub logs: PathBuf,
    /// When true, automatically files deduplicated GitHub issues via `gh` CLI for any failing scenarios.
    pub open_issues: bool,
}

#[derive(Debug)]
pub enum Event {
    Scenario {
        index: usize,
        total: usize,
        title: &'static str,
    },
    Step(String),
    Result {
        title: &'static str,
        error: Option<String>,
    },
    Done {
        passed: usize,
        failed: usize,
        report: PathBuf,
    },
}

/// What a scenario has in hand.
pub struct Context<'a> {
    pub ui: Driver,
    pub sandbox: &'a mut Sandbox,
    pub fixtures: &'a TestFixtures,
    /// The account as it stands: a scenario may change the password via recovery.
    pub username: String,
    pub password: String,
    pub backup_codes: Vec<String>,
    pub scenario_id: &'static str,
    pub site_unavailable: Vec<SiteNotice>,
    steps: Vec<StepResult>,
    diagnostics_path: PathBuf,
    emit: &'a mut dyn FnMut(Event),
}

impl Context<'_> {
    /// One thing a person does or checks. It appears in the report with its result.
    pub fn step(&mut self, name: &str, action: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        (self.emit)(Event::Step(name.to_owned()));
        let started = Instant::now();
        let mut result = action(self);

        if result.is_ok() && !self.sandbox.app_alive() {
            result = Err(anyhow::anyhow!("DoClip closed by itself"));
        }

        let millis = started.elapsed().as_millis();
        let error = result.as_ref().err().map(|e| format!("{e:#}"));
        self.write_diagnostic(name, millis, error.as_deref());
        self.steps.push(StepResult {
            name: name.to_owned(),
            error,
            millis,
        });

        result.with_context(|| name.to_owned())
    }

    fn write_diagnostic(&self, step: &str, millis: u128, error: Option<&str>) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let line = json!({
            "ts": ts,
            "scenario": self.scenario_id,
            "step": step,
            "millis": millis,
            "status": if error.is_none() { "pass" } else { "fail" },
            "error": error.map(issues::sanitize),
        });
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.diagnostics_path)
        {
            let _ = writeln!(file, "{line}");
        }
    }

    /// Records a remote site refusal/timeout apart from DoClip defects.
    pub fn record_site_unavailable(&mut self, site: impl Into<String>, reason: impl Into<String>) {
        self.site_unavailable.push(SiteNotice {
            scenario_id: self.scenario_id,
            site: site.into(),
            reason: reason.into(),
        });
    }

    /// Clicks an entry of the sidebar (works with or without `Role::Button` on sidebar rows).
    pub fn nav(&mut self, label: &str) -> Result<()> {
        self.ui.click(&any(label).in_sidebar())?;
        let settle = if self.ui.mode() == InputMode::Background {
            Duration::from_millis(200)
        } else {
            Duration::from_millis(500)
        };
        self.ui.pause(settle)
    }

    pub fn click(&mut self, query: &Query) -> Result<()> {
        self.ui.click(query)
    }

    /// Clicks a row item (e.g. a playlist) and then clicks an action button on that exact row's vertical band.
    pub fn click_row_action(&mut self, row: &Query, action: &Query) -> Result<()> {
        self.ui.click(row)?;
        let node = self.ui.wait(row)?;
        let scoped = action.clone().in_rows(node.rect[1] - 8, node.rect[3] + 8);
        self.ui.click(&scoped)
    }

    pub fn fill(&mut self, label: &str, text: &str) -> Result<()> {
        self.ui.fill(&field(label), text)
    }

    pub fn see(&mut self, query: &Query) -> Result<()> {
        self.ui.wait(query).map(|_| ())
    }

    pub fn press(&mut self, key: Press) -> Result<()> {
        self.ui.press(key)?;
        let settle = if self.ui.mode() == InputMode::Background {
            Duration::from_millis(150)
        } else {
            Duration::from_millis(400)
        };
        self.ui.pause(settle)
    }

    pub fn tick(&mut self, label: &str) -> Result<()> {
        self.ui.click(&checkbox(label))
    }

    /// Calls a DoClip MCP tool directly against the sandbox SQLite database.
    pub fn mcp(&self, tool: &str, args: Value) -> Result<Value> {
        self.sandbox.mcp(tool, args)
    }

    /// Polls an MCP tool until `predicate` accepts the response or 30 seconds pass.
    pub fn mcp_until(
        &mut self,
        tool: &str,
        args: Value,
        what: &str,
        predicate: impl Fn(&Value) -> bool,
    ) -> Result<Value> {
        self.mcp_until_within(tool, args, what, Duration::from_secs(30), predicate)
    }

    /// Polls an MCP tool until `predicate` accepts the response or `limit` elapses.
    pub fn mcp_until_within(
        &mut self,
        tool: &str,
        args: Value,
        what: &str,
        limit: Duration,
        predicate: impl Fn(&Value) -> bool,
    ) -> Result<Value> {
        let end = Instant::now() + limit;

        loop {
            let reply = self.sandbox.mcp(tool, args.clone())?;
            if predicate(&reply) {
                return Ok(reply);
            }
            if Instant::now() >= end {
                let preview: String = reply.to_string().chars().take(400).collect();
                bail!("MCP `{tool}` {what}; last reply: {preview}");
            }
            self.ui.pause(Duration::from_millis(200))?;
        }
    }

    /// Probes a media file on disk using `ffprobe`.
    pub fn probe(&self, path: &Path) -> Result<MediaInfo> {
        media_probe::probe(path)
    }

    /// The text on the Windows clipboard.
    pub fn clipboard(&self) -> Result<String> {
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Signs in from the DoClip sign-in screen (or completes first-run setup if no account exists yet).
    pub fn sign_in(&mut self) -> Result<()> {
        let (username, password) = (self.username.clone(), self.password.clone());
        self.ui.replace(&field("Username"), 40, &username)?;
        self.ui.replace(&field("Password"), 64, &password)?;
        if self.ui.has(&button("Create account")) && !self.ui.has(&button("Sign in")) {
            self.ui.click(&button("Create account"))?;
            self.see(&button("Enter DoClip"))?;
            self.ui.click(&button("Enter DoClip"))?;
        } else {
            self.ui.click(&button("Sign in"))?;
        }
        self.signed_in()
    }

    /// Waits for the authenticated DoClip sidebar to appear.
    pub fn signed_in(&mut self) -> Result<()> {
        self.see(&any("Library").in_sidebar())?;
        let settle = if self.ui.mode() == InputMode::Background {
            Duration::from_millis(350)
        } else {
            Duration::from_secs(1)
        };
        self.ui.pause(settle)
    }
}

fn open(sandbox: &mut Sandbox, options: &Options, stop: &Arc<AtomicBool>) -> Result<Driver> {
    let window = sandbox.open_app(&[])?;

    Driver::new(window, options.mode, options.pace, Arc::clone(stop))
}

/// The scenarios a run goes through: first-run account creation always runs first.
#[must_use]
pub fn selection(only: &[String]) -> Vec<Scenario> {
    scenarios::all()
        .into_iter()
        .filter(|s| {
            only.is_empty() || s.id == scenarios::FIRST_RUN || only.iter().any(|id| id == s.id)
        })
        .collect()
}

pub fn run(
    binaries: Binaries,
    options: &Options,
    stop: &Arc<AtomicBool>,
    emit: &mut dyn FnMut(Event),
) -> Result<PathBuf> {
    let chosen = selection(&options.only);
    let mut sandbox = Sandbox::start(binaries)?;
    let fixtures = sandbox.fixtures()?;
    let dir = options.logs.join(
        sandbox
            .dir
            .file_name()
            .context("the sandbox folder has no name")?,
    );
    fs::create_dir_all(&dir)?;
    let diagnostics_path = dir.join("diagnostics.jsonl");

    let mut results = Vec::new();
    let mut seen_all = BTreeSet::new();
    let mut used_all = BTreeSet::new();
    let mut notices_all = Vec::new();
    let (mut username, mut password, mut codes) =
        (USERNAME.to_owned(), PASSWORD.to_owned(), Vec::new());
    let mut running: Option<Driver> = None;

    for (index, scenario) in chosen.iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            break;
        }

        emit(Event::Scenario {
            index: index + 1,
            total: chosen.len(),
            title: scenario.title,
        });
        let fresh = running.is_none();
        let ui = match running.take() {
            Some(ui) => ui,
            None => open(&mut sandbox, options, stop)?,
        };
        let mut context = Context {
            ui,
            sandbox: &mut sandbox,
            fixtures: &fixtures,
            username: username.clone(),
            password: password.clone(),
            backup_codes: codes.clone(),
            scenario_id: scenario.id,
            site_unavailable: Vec::new(),
            steps: Vec::new(),
            diagnostics_path: diagnostics_path.clone(),
            emit: &mut *emit,
        };
        let mut outcome = Ok(());

        if fresh && scenario.id != scenarios::FIRST_RUN {
            outcome = context.step("Sign in again", Context::sign_in);
        }

        let outcome = outcome.and_then(|()| (scenario.run)(&mut context));
        let error = outcome.err().map(|e| format!("{e:#}"));
        let mut screenshot = None;

        if error.is_some() {
            let name = format!("{}.bmp", scenario.id);

            if win32::screenshot(context.ui.window(), &dir.join(&name)).is_ok() {
                screenshot = Some(name);
            }
        }

        let (seen, used) = context.ui.coverage();
        seen_all.extend(seen);
        used_all.extend(used);
        notices_all.extend(std::mem::take(&mut context.site_unavailable));

        let steps = std::mem::take(&mut context.steps);

        // Always keep credentials that already took effect in the database (e.g. backup codes or
        // a recovered password); only reuse the window handle when the scenario succeeded.
        (username, password, codes) = (
            context.username.clone(),
            context.password.clone(),
            context.backup_codes.clone(),
        );
        if error.is_none() {
            running = Some(context.ui);
        }

        sandbox.copy_logs_to(&dir);
        let coverage = CoverageSummary::from_sets(&seen_all, &used_all);

        emit(Event::Result {
            title: scenario.title,
            error: error.clone(),
        });
        results.push(ScenarioResult {
            id: scenario.id,
            title: scenario.title,
            steps,
            screenshot,
            error,
        });
        report::save(&dir, &results, &coverage, &notices_all)?;
    }

    sandbox.copy_logs_to(&dir);
    let coverage = CoverageSummary::from_sets(&seen_all, &used_all);
    let page = report::save(&dir, &results, &coverage, &notices_all)?;
    if options.open_issues {
        let drafts = issues::drafts_from(&dir, &results);
        if !drafts.is_empty() {
            let outcomes = issues::file_drafts(&drafts)?;
            for line in outcomes {
                eprintln!("GitHub issue: {line}");
            }
        }
    }
    let passed = results.iter().filter(|r| r.passed()).count();

    if options.keep_open {
        sandbox.keep_app();
    }

    emit(Event::Done {
        passed,
        failed: results.len() - passed,
        report: page.clone(),
    });

    Ok(page)
}
