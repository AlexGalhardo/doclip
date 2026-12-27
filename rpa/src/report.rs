//! The result of a run, saved as JSON, Markdown, and HTML, plus sanitized GitHub issue drafts.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;

use crate::issues;

#[derive(Serialize, Clone, Default, Debug)]
pub struct CoverageSummary {
    pub seen_count: usize,
    pub used_count: usize,
    pub unused_controls: Vec<String>,
}

impl CoverageSummary {
    #[must_use]
    pub fn from_sets(seen: &BTreeSet<String>, used: &BTreeSet<String>) -> Self {
        let unused_controls: Vec<String> = seen.difference(used).cloned().collect();
        Self {
            seen_count: seen.len(),
            used_count: used.len(),
            unused_controls,
        }
    }
}

/// A remote platform that refused or timed out during a live download test,
/// reported apart from defects of DoClip itself.
#[derive(Serialize, Clone, Debug)]
pub struct SiteNotice {
    pub scenario_id: &'static str,
    pub site: String,
    pub reason: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct StepResult {
    pub name: String,
    pub error: Option<String>,
    pub millis: u128,
}

#[derive(Serialize, Clone, Debug)]
pub struct ScenarioResult {
    pub id: &'static str,
    pub title: &'static str,
    pub steps: Vec<StepResult>,
    /// File name of the picture taken when it failed, beside the report.
    pub screenshot: Option<String>,
    pub error: Option<String>,
}

impl ScenarioResult {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.error.is_none()
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Writes `report.json`, `report.md`, `report.html`, and `issues.json` in `dir`, returning `report.html`.
pub fn save(
    dir: &Path,
    results: &[ScenarioResult],
    coverage: &CoverageSummary,
    site_unavailable: &[SiteNotice],
) -> Result<PathBuf> {
    fs::write(
        dir.join("report.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "coverage": coverage,
            "site_unavailable": site_unavailable,
            "scenarios": results,
        }))?,
    )?;

    let drafts = issues::drafts_from(dir, results);
    issues::save_drafts(dir, &drafts)?;

    let passed = results.iter().filter(|r| r.passed()).count();
    let failed = results.len() - passed;

    let mut md = format!(
        "# DoClip Desktop — Human-Like RPA QA Report\n\n- **Scenarios:** {passed}/{} passed ({failed} failed)\n- **Controls exercised:** {} used / {} seen\n- **Sites unavailable:** {}\n- **Issue drafts prepared:** {}\n\n| Scenario | Status | Steps | Time |\n| --- | --- | ---: | ---: |\n",
        results.len(),
        coverage.used_count,
        coverage.seen_count,
        site_unavailable.len(),
        drafts.len(),
    );
    for result in results {
        let total_ms: u128 = result.steps.iter().map(|s| s.millis).sum();
        let status = if result.passed() { "PASS" } else { "FAIL" };
        let _ = writeln!(
            md,
            "| `{}` {} | **{status}** | {} | {total_ms} ms |",
            result.id,
            result.title.replace('|', "/"),
            result.steps.len(),
        );
    }

    if !site_unavailable.is_empty() {
        md.push_str("\n## Site unavailable (external, not a DoClip failure)\n\n");
        for notice in site_unavailable {
            let _ = writeln!(
                md,
                "- `{}` ({}): {}",
                notice.scenario_id,
                notice.site,
                issues::sanitize(&notice.reason)
            );
        }
    }

    if !coverage.unused_controls.is_empty() {
        md.push_str("\n## Seen controls never used\n\n");
        for control in &coverage.unused_controls {
            let _ = writeln!(md, "- `{control}`");
        }
    }

    if !drafts.is_empty() {
        md.push_str("\n## Failures (ready for GitHub Issues)\n\n");
        for draft in &drafts {
            let _ = writeln!(md, "### {}\n\n{}\n", draft.title, draft.body);
        }
    }
    fs::write(dir.join("report.md"), md)?;

    let mut page = String::from(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>DoClip QA</title><style>body{font:15px system-ui;max-width:960px;margin:32px auto;padding:0 16px;background:#111318;color:#e6e6ea}section{border:1px solid #333;border-radius:8px;padding:12px 16px;margin:12px 0}.ok{color:#4cc38a}.bad{color:#ff6b6b}.warn{color:#f5b951}.meta{color:#9aa4b2;font-size:13px}img{max-width:100%;border:1px solid #444}li{margin:2px 0}code{background:#1b1f27;padding:1px 5px;border-radius:4px}</style>",
    );
    let _ = write!(
        page,
        "<h1>DoClip QA: {passed} of {} scenarios passed</h1><p class=\"meta\">Controls used: {} / {} seen · Sites unavailable: {} · Issue drafts: {}</p>",
        results.len(),
        coverage.used_count,
        coverage.seen_count,
        site_unavailable.len(),
        drafts.len(),
    );

    if !site_unavailable.is_empty() {
        page.push_str("<section><h2 class=\"warn\">Site unavailable (external)</h2><ul>");
        for notice in site_unavailable {
            let _ = write!(
                page,
                "<li><code>{}</code> ({}): {}</li>",
                escape(notice.scenario_id),
                escape(&notice.site),
                escape(&issues::sanitize(&notice.reason))
            );
        }
        page.push_str("</ul></section>");
    }

    for result in results {
        let (class, mark) = if result.passed() {
            ("ok", "PASS")
        } else {
            ("bad", "FAIL")
        };
        let _ = write!(
            page,
            "<section><h2><span class=\"{class}\">{mark}</span> {}</h2><ol>",
            escape(result.title)
        );

        for step in &result.steps {
            let class = if step.error.is_none() { "ok" } else { "bad" };
            let _ = write!(
                page,
                "<li class=\"{class}\">{} <small>({} ms)</small></li>",
                escape(&step.name),
                step.millis
            );
        }

        page.push_str("</ol>");

        if let Some(error) = &result.error {
            let _ = write!(page, "<p class=\"bad\">{}</p>", escape(error));
        }

        if let Some(picture) = &result.screenshot {
            let _ = write!(
                page,
                "<img src=\"{picture}\" alt=\"The window when the step failed\">"
            );
        }

        page.push_str("</section>");
    }

    if !coverage.unused_controls.is_empty() {
        page.push_str("<section><h2>Seen controls never used</h2><ul>");
        for control in &coverage.unused_controls {
            let _ = write!(page, "<li><code>{}</code></li>", escape(control));
        }
        page.push_str("</ul></section>");
    }

    let path = dir.join("report.html");
    fs::write(&path, page)?;

    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{CoverageSummary, ScenarioResult, SiteNotice, StepResult, save};

    #[test]
    fn coverage_lists_unused_controls_and_report_writes_all_files() {
        let seen = BTreeSet::from([
            "Button:Download".to_owned(),
            "Button:Send file".to_owned(),
            "Button:Unused".to_owned(),
        ]);
        let used = BTreeSet::from(["Button:Download".to_owned()]);
        let cov = CoverageSummary::from_sets(&seen, &used);
        assert_eq!(cov.seen_count, 3);
        assert_eq!(cov.used_count, 1);
        assert_eq!(
            cov.unused_controls,
            vec!["Button:Send file", "Button:Unused"]
        );

        let dir =
            std::env::temp_dir().join(format!("doclip-rpa-report-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let results = vec![ScenarioResult {
            id: "first-run",
            title: "Create account",
            steps: vec![StepResult {
                name: "Create".to_owned(),
                error: None,
                millis: 42,
            }],
            screenshot: None,
            error: None,
        }];
        let notices = vec![SiteNotice {
            scenario_id: "download",
            site: "TikTok".to_owned(),
            reason: "connection refused".to_owned(),
        }];
        let html = save(&dir, &results, &cov, &notices).unwrap();
        assert!(html.is_file());
        assert!(dir.join("report.json").is_file());
        assert!(dir.join("report.md").is_file());
        assert!(dir.join("issues.json").is_file());
        let md = std::fs::read_to_string(dir.join("report.md")).unwrap();
        assert!(md.contains("Sites unavailable:** 1"));
        assert!(md.contains("Button:Unused"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
