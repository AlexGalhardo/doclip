//! Loads DoClip's release history directly from official GitHub Releases (with an embedded
//! `CHANGELOG.md` fallback when offline or rate-limited) for Desktop, Web, and Android.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::domain::GITHUB_REPO;
use crate::media::system_tool;

/// Official GitHub Releases API endpoint returning published DoClip releases, newest first.
pub const GITHUB_RELEASES_API_URL: &str =
    "https://api.github.com/repos/AlexGalhardo/doclip/releases?per_page=50";

/// Embedded copy of the repository `CHANGELOG.md` used immediately and as offline fallback.
pub const RAW_CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// One released version entry displayed in the in-app Changelog screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangelogRelease {
    pub version: String,
    pub date: String,
    #[serde(default)]
    pub html_url: String,
    pub sections: Vec<ChangelogSection>,
}

/// One Keep-a-Changelog category (`Added`, `Changed`, `Fixed`, `Removed`, `Security`) inside a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangelogSection {
    pub heading: String,
    pub items: Vec<String>,
}

#[derive(Deserialize)]
struct GitHubReleaseItem {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: Option<String>,
}

/// Returns all embedded releases from `CHANGELOG.md`, newest first.
#[must_use]
pub fn all_releases() -> Vec<ChangelogRelease> {
    parse_changelog(RAW_CHANGELOG)
}

/// Fetches official releases directly from GitHub Releases API.
///
/// # Errors
/// Returns an error if `curl` cannot reach GitHub Releases or returns invalid JSON.
pub fn fetch_github_releases() -> Result<Vec<ChangelogRelease>, String> {
    let mut cmd = Command::new(system_tool("curl.exe", "curl"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: DoClip-Changelog",
            GITHUB_RELEASES_API_URL,
        ])
        .output()
        .map_err(|err| format!("Failed to reach GitHub Releases: {err}"))?;

    if !output.status.success() {
        return Err("Unable to fetch releases from GitHub.".into());
    }
    let body = String::from_utf8_lossy(&output.stdout);
    let parsed = parse_github_releases_json(&body)?;
    if parsed.is_empty() {
        return Err("GitHub Releases returned no published versions.".into());
    }
    Ok(parsed)
}

/// Fetches live official GitHub Releases and merges/falls back to embedded `CHANGELOG.md` if
/// offline. Returns `(releases, from_github)`.
#[must_use]
pub fn all_releases_live_or_embedded() -> (Vec<ChangelogRelease>, bool) {
    match fetch_github_releases() {
        Ok(releases) if !releases.is_empty() => (releases, true),
        _ => (all_releases(), false),
    }
}

/// Parses a GitHub `/repos/{owner}/{repo}/releases` JSON array into [`ChangelogRelease`] items.
///
/// # Errors
/// Returns an error if `json` is not a valid GitHub Releases JSON array.
pub fn parse_github_releases_json(json: &str) -> Result<Vec<ChangelogRelease>, String> {
    let items: Vec<GitHubReleaseItem> =
        serde_json::from_str(json).map_err(|err| format!("Invalid GitHub Releases JSON: {err}"))?;

    let mut out = Vec::new();
    for item in items {
        if item.draft {
            continue;
        }
        let version = item
            .tag_name
            .trim()
            .trim_start_matches(['v', 'V'])
            .to_string();
        if version.is_empty() {
            continue;
        }
        let date = item
            .published_at
            .as_deref()
            .or(item.created_at.as_deref())
            .and_then(|ts| ts.get(..10))
            .unwrap_or("")
            .to_string();
        let html_url = item
            .html_url
            .filter(|u| u.starts_with(&format!("https://github.com/{GITHUB_REPO}/")))
            .unwrap_or_else(|| {
                format!(
                    "https://github.com/{GITHUB_REPO}/releases/tag/{}",
                    item.tag_name.trim()
                )
            });
        let sections = parse_release_body(item.body.as_deref().unwrap_or(""));
        if sections.is_empty() {
            continue;
        }
        out.push(ChangelogRelease {
            version,
            date,
            html_url,
            sections,
        });
    }
    Ok(out)
}

/// Parses the markdown body of a single GitHub Release into categorized sections.
#[must_use]
pub fn parse_release_body(body: &str) -> Vec<ChangelogSection> {
    let mut sections: Vec<ChangelogSection> = Vec::new();
    let mut current: Option<ChangelogSection> = None;
    let mut loose_items: Vec<String> = Vec::new();

    for raw_line in body.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        // Skip "Full Changelog: https://..." or download/checksum trailers.
        if line.starts_with("**Full Changelog**")
            || line.starts_with("Full Changelog:")
            || line.starts_with("<!--")
        {
            continue;
        }
        if let Some(heading) = line
            .strip_prefix("### ")
            .or_else(|| line.strip_prefix("## "))
        {
            if let Some(sec) = current.take()
                && !sec.items.is_empty()
            {
                sections.push(sec);
            }
            let h = heading.trim();
            if !h.is_empty() && !h.eq_ignore_ascii_case("what's changed") {
                current = Some(ChangelogSection {
                    heading: h.to_string(),
                    items: Vec::new(),
                });
            }
            continue;
        }
        if let Some(item_raw) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let cleaned = clean_markdown_item(item_raw);
            if cleaned.is_empty() {
                continue;
            }
            if let Some(sec) = current.as_mut() {
                sec.items.push(cleaned);
            } else {
                loose_items.push(cleaned);
            }
        }
    }

    if let Some(sec) = current.take()
        && !sec.items.is_empty()
    {
        sections.push(sec);
    }
    if sections.is_empty() && !loose_items.is_empty() {
        sections.push(ChangelogSection {
            heading: "Changed".into(),
            items: loose_items,
        });
    }
    sections
}

/// Parses a Keep-a-Changelog markdown document into structured releases (skipping empty sections
/// and empty `Unreleased` blocks).
#[must_use]
pub fn parse_changelog(markdown: &str) -> Vec<ChangelogRelease> {
    let mut releases: Vec<ChangelogRelease> = Vec::new();
    let mut current_release: Option<ChangelogRelease> = None;
    let mut current_section: Option<ChangelogSection> = None;

    let flush_section = |rel: &mut Option<ChangelogRelease>, sec: &mut Option<ChangelogSection>| {
        if let (Some(release), Some(section)) = (rel.as_mut(), sec.take())
            && !section.items.is_empty()
        {
            release.sections.push(section);
        }
    };

    let flush_release = |out: &mut Vec<ChangelogRelease>,
                         rel: &mut Option<ChangelogRelease>,
                         sec: &mut Option<ChangelogSection>| {
        flush_section(rel, sec);
        if let Some(release) = rel.take()
            && !release.sections.is_empty()
        {
            out.push(release);
        }
    };

    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix("## ") {
            flush_release(&mut releases, &mut current_release, &mut current_section);
            if let Some((version, date)) = parse_release_header(rest) {
                if version.eq_ignore_ascii_case("unreleased") {
                    continue;
                }
                let html_url = format!("https://github.com/{GITHUB_REPO}/releases/tag/v{version}");
                current_release = Some(ChangelogRelease {
                    version,
                    date,
                    html_url,
                    sections: Vec::new(),
                });
            }
            continue;
        }

        if let Some(heading) = line.strip_prefix("### ") {
            flush_section(&mut current_release, &mut current_section);
            if current_release.is_some() {
                current_section = Some(ChangelogSection {
                    heading: heading.trim().to_string(),
                    items: Vec::new(),
                });
            }
            continue;
        }

        if let Some(item_raw) = line.strip_prefix("- ")
            && let Some(section) = current_section.as_mut()
        {
            let cleaned = clean_markdown_item(item_raw);
            if !cleaned.is_empty() {
                section.items.push(cleaned);
            }
        }
    }

    flush_release(&mut releases, &mut current_release, &mut current_section);
    releases
}

fn parse_release_header(rest: &str) -> Option<(String, String)> {
    let trimmed = rest.trim();
    let after_open = trimmed.strip_prefix('[')?;
    let close = after_open.find(']')?;
    let version = after_open[..close].trim().to_string();
    if version.is_empty() {
        return None;
    }
    let tail = after_open[close + 1..].trim();
    let date = tail
        .strip_prefix('-')
        .or_else(|| tail.strip_prefix('–'))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    Some((version, date))
}

/// Converts a markdown changelog bullet into clean plain text by removing trailing commit links
/// (`([abc1234](https://...))`), markdown link wrappers, bold markers, and backticks.
#[must_use]
pub fn clean_markdown_item(raw: &str) -> String {
    let mut text = strip_trailing_commit_links(raw.trim());
    text = unwrap_markdown_links(&text);
    text = text.replace("**", "").replace('`', "");
    text.trim().to_string()
}

fn strip_trailing_commit_links(input: &str) -> String {
    let mut s = input.trim_end();
    loop {
        if !s.ends_with(')') {
            break;
        }
        let Some(open_paren) = s.rfind(" ([") else {
            break;
        };
        let tail = &s[open_paren..];
        if tail.contains("](http://") || tail.contains("](https://") {
            s = s[..open_paren].trim_end();
            continue;
        }
        break;
    }
    s.to_string()
}

fn unwrap_markdown_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(mid) = after_open.find("](") {
            let label = &after_open[..mid];
            let after_mid = &after_open[mid + 2..];
            if let Some(close) = after_mid.find(')') {
                let target = &after_mid[..close];
                if target.starts_with("http://") || target.starts_with("https://") {
                    out.push_str(label);
                    rest = &after_mid[close + 1..];
                    continue;
                }
            }
        }
        out.push('[');
        rest = after_open;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeds_and_parses_real_repository_changelog() {
        let releases = all_releases();
        assert!(!releases.is_empty(), "CHANGELOG.md must have releases");
        assert!(releases.len() >= 10, "expected full release history");
        assert!(
            !releases[0].version.eq_ignore_ascii_case("unreleased"),
            "empty Unreleased must be skipped"
        );
        for rel in &releases {
            assert!(!rel.version.is_empty());
            assert!(rel.html_url.starts_with("https://github.com/"));
            assert!(!rel.sections.is_empty());
            for sec in &rel.sections {
                for item in &sec.items {
                    assert!(!item.contains("](https://"), "raw link leaked: {item}");
                    assert!(!item.contains("**"), "raw bold leaked: {item}");
                }
            }
        }
    }

    #[test]
    fn parses_official_github_releases_json_payload() {
        let json = r####"[
            {
                "tag_name": "v0.17.0",
                "draft": false,
                "published_at": "2026-12-27T12:00:00Z",
                "html_url": "https://github.com/AlexGalhardo/doclip/releases/tag/v0.17.0",
                "body": "### Added\n\n- **media:** Cancel active downloads ([abc1234](https://github.com/AlexGalhardo/doclip/commit/abc1234))\n\n### Fixed\n\n- **ui:** Fixed sidebar accessibility\n\n**Full Changelog**: https://github.com/AlexGalhardo/doclip/compare/v0.16.0...v0.17.0"
            },
            {
                "tag_name": "v0.18.0-draft",
                "draft": true,
                "published_at": null,
                "body": "### Added\n- Draft item"
            }
        ]"####;
        let parsed = parse_github_releases_json(json).expect("valid releases json");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].version, "0.17.0");
        assert_eq!(parsed[0].date, "2026-12-27");
        assert_eq!(
            parsed[0].html_url,
            "https://github.com/AlexGalhardo/doclip/releases/tag/v0.17.0"
        );
        assert_eq!(parsed[0].sections.len(), 2);
        assert_eq!(parsed[0].sections[0].heading, "Added");
        assert_eq!(
            parsed[0].sections[0].items,
            ["media: Cancel active downloads"]
        );
        assert_eq!(parsed[0].sections[1].heading, "Fixed");
    }

    #[test]
    fn cleans_commit_links_and_markdown_syntax() {
        let raw = "**update:** Update in the app (`doclip-desktop.exe`) ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889))";
        assert_eq!(
            clean_markdown_item(raw),
            "update: Update in the app (doclip-desktop.exe)"
        );
    }
}
