#!/usr/bin/env python3
"""DoClip changelog: Keep a Changelog sections with one line per commit, each linked.

    changelog.py draft [RANGE]     lines for the Conventional Commits in RANGE
    changelog.py notes VERSION     body of one version, used as the GitHub release notes
    changelog.py check [VERSION]   format of that body and that its commits exist

VERSION defaults to the one in desktop/Cargo.toml, RANGE to everything since the last tag.
The format is described in .agents/rules/changelog.md.
"""

import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"
COMMIT_URL = "https://github.com/AlexGalhardo/doclip/commit/"
SECTIONS = ("Added", "Changed", "Removed", "Fixed", "Security")

SUBJECT = re.compile(
    r"^(?P<type>[a-z]+)(?:\((?P<scope>[^)]*)\))?(?P<breaking>!)?: (?P<text>.+)$"
)
BULLET = re.compile(
    r"^- (?:\*\*[^*]+:\*\* )?\S.* "
    r"\(\[(?P<short>[0-9a-f]{7})\]\("
    + re.escape(COMMIT_URL)
    + r"(?P<full>[0-9a-f]{40})\)\)$"
)


@dataclass(frozen=True)
class Commit:
    sha: str
    subject: str
    body: str = ""


def section_of(commit: Commit) -> str | None:
    """Section a commit belongs to, or None when it is left out of the notes."""
    match = SUBJECT.match(commit.subject)
    if match is None:
        return None
    kind, scope = match["type"], match["scope"] or ""
    if kind == "chore" and scope == "release":
        return None

    def footer(name: str) -> bool:
        return re.search(rf"^{name}:", commit.body, re.MULTILINE) is not None

    if "security" in scope.split(",") or footer("Security"):
        return "Security"
    if match["breaking"] or footer("BREAKING CHANGE") or footer("Changed"):
        return "Changed"
    if kind == "revert" or footer("Removed"):
        return "Removed"
    return {"feat": "Added", "fix": "Fixed"}.get(kind)


def bullet(commit: Commit) -> str:
    match = SUBJECT.match(commit.subject)
    if match is None:
        raise ValueError(f"Not a Conventional Commit: {commit.subject}")
    scope = f"**{match['scope']}:** " if match["scope"] else ""
    text = match["text"]
    text = (text[0].upper() + text[1:]).replace("<", "\\<")
    return f"- {scope}{text} ([{commit.sha[:7]}]({COMMIT_URL}{commit.sha}))"


def render(commits: list[Commit]) -> str:
    grouped: dict[str, list[str]] = {name: [] for name in SECTIONS}
    for commit in commits:
        section = section_of(commit)
        if section is not None:
            grouped[section].append(bullet(commit))
    blocks = [
        f"### {name}\n\n" + "\n".join(lines) for name, lines in grouped.items() if lines
    ]
    return "\n\n".join(blocks)


def notes(text: str, version: str) -> str | None:
    """Body of one version, without its heading or the link references at the end."""
    match = re.search(
        rf"^## \[{re.escape(version)}\][^\n]*\n(?P<body>.*?)(?=^## \[|^\[[^\]\n]+\]: |\Z)",
        text,
        re.MULTILINE | re.DOTALL,
    )
    return match["body"].strip() if match else None


def format_errors(body: str) -> list[str]:
    errors: list[str] = []
    seen: list[str] = []
    bullets_in_section = 0
    for line in body.splitlines():
        if not line.strip():
            continue
        if line.startswith("### "):
            name = line[4:].strip()
            if name not in SECTIONS:
                errors.append(f"unknown section: {name}")
            elif seen and SECTIONS.index(name) <= SECTIONS.index(seen[-1]):
                errors.append(f"section out of order or repeated: {name}")
            else:
                if seen and bullets_in_section == 0:
                    errors.append(f"empty section: {seen[-1]}")
                seen.append(name)
                bullets_in_section = 0
            continue
        match = BULLET.match(line)
        if match is None or not seen:
            errors.append(f"not a line with one commit link: {line}")
        elif not match["full"].startswith(match["short"]):
            errors.append(f"short hash does not match its link: {line}")
        else:
            bullets_in_section += 1
    if not seen:
        errors.append("no section found")
    elif bullets_in_section == 0:
        errors.append(f"empty section: {seen[-1]}")
    return errors


def git(*args: str) -> str:
    result = subprocess.run(
        ["git", "-C", str(ROOT), *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    return result.stdout


def commits_in(revision_range: str) -> list[Commit]:
    log = git(
        "log", "--reverse", "--no-merges", "--format=%H%x1f%s%x1f%b%x1e", revision_range
    )
    records = (record.strip("\n") for record in log.split("\x1e"))
    return [Commit(*record.split("\x1f", 2)) for record in records if record]


def missing_commits(body: str) -> list[str]:
    hashes = sorted(
        {m["full"] for line in body.splitlines() if (m := BULLET.match(line))}
    )
    missing = []
    for sha in hashes:
        found = subprocess.run(
            ["git", "-C", str(ROOT), "cat-file", "-e", f"{sha}^{{commit}}"],
            capture_output=True,
            check=False,
        )
        if found.returncode != 0:
            missing.append(
                f"commit not in this repository (was the PR squashed?): {sha}"
            )
    return missing


def current_version() -> str:
    manifest = (ROOT / "desktop" / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', manifest, re.MULTILINE)
    if match is None:
        raise SystemExit("desktop/Cargo.toml has no version")
    return match[1]


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", newline="\n")
    command, argument = (argv + ["", ""])[:2]

    if command == "draft":
        revision_range = (
            argument or f"{git('describe', '--tags', '--abbrev=0').strip()}..HEAD"
        )
        print(render(commits_in(revision_range)))
        return 0
    if command not in ("notes", "check"):
        print(__doc__, file=sys.stderr)
        return 2

    version = argument.removeprefix("v") or current_version()
    body = notes(CHANGELOG.read_text(encoding="utf-8"), version)
    if not body:
        print(f"CHANGELOG.md has no notes for {version}", file=sys.stderr)
        return 1
    if command == "notes":
        print(body)
        return 0
    errors = format_errors(body) + missing_commits(body)
    for error in errors:
        print(f"{version}: {error}", file=sys.stderr)
    if not errors:
        print(f"{version}: OK")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
