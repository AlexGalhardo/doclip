---
description: How commits are cut, how CHANGELOG.md and GitHub release notes are written, and how release PRs are merged.
---

# Rule: Changelog and Release Notes

Model: <https://github.com/AlexGalhardo/stuarty/releases>.

1. **Micro-commits.** One small, self-contained commit per user-visible change, never one commit for a whole release. Subject: Conventional Commit `type(scope): subject`, header up to 100 characters, lower-case first letter, no final period. The subject becomes the release line, so write what changes for the user.
    - A pull request has at most 95 commits. When it would pass that, join commits about the same subject before the final push and list the original subjects in the body.
2. **The commit decides the section:**

    | Commit | Section |
    | :--- | :--- |
    | `feat` | Added |
    | breaking (`!` or a `BREAKING CHANGE:` footer) or a `Changed:` footer | Changed |
    | `revert` or a `Removed:` footer | Removed |
    | `fix` | Fixed |
    | scope `security` or a `Security:` footer | Security |
    | `docs`, `test`, `ci`, `build`, `chore`, `style`, `refactor`, `perf` without a footer | left out |

3. **Line format:** `- **scope:** Description ([a1b2c3d](https://github.com/AlexGalhardo/doclip/commit/<40 hex digits>))`. Sections in the order Added, Changed, Removed, Fixed, Security; empty ones omitted. No prose, sub-bullets or extra headings: an upgrade instruction goes inside the line it belongs to.
4. **Writing it**, in the `chore(release)` commit that closes the branch:
    - `python scripts/changelog.py draft origin/main..HEAD` prints the lines;
    - paste them under `## [X.Y.Z] - YYYY-MM-DD` in `CHANGELOG.md` and add the compare link at the bottom;
    - `python scripts/changelog.py check X.Y.Z` must pass (CI runs it for the current version).
5. **Merge release PRs with a merge commit** (`gh pr merge --merge`). Squash and rebase rewrite the hashes and break every link.
    The description of the PR has the same sections and linked lines as the release notes (`changelog.py draft`), updated after each push.
6. **GitHub release:** title `vX.Y.Z`, notes from `python scripts/changelog.py notes X.Y.Z`. No hand-written or auto-generated notes. To correct published notes, fix `CHANGELOG.md` and run `gh release edit vX.Y.Z --notes-file <notes>`.
