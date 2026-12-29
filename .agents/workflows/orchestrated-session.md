---
description: Workflow for sessions where Claude Code plans and reviews, and Sonnet agents write the code.
---

# Workflow: Orchestrated Session (Claude Code)

Set by the owner on 2026-12-26. It applies to work with more than one implementation step.

## Roles

| Role | Who | Does |
| :--- | :--- | :--- |
| Orchestrator | The main session | Splits the work, writes the briefs, reviews every delivery and corrects its problems. Does not implement the plans |
| Executor | Agents on **Sonnet 5.6, high effort** (`senior-a` to `senior-e`, called with `effort: high`) | Implements one plan and reports |

Only the orchestrator pushes, opens or changes a PR, and prepares a release. The owner merges.

## Steps

1. **Resume:** read `STATUS.md`, `plans/README.md` and `git worktree list`. Look at uncommitted work before giving a folder to another agent.
2. **Brief the agents:** plan, folder, files in scope, what was already discarded, checks to run and the report format. Up to three work in parallel, one for each app (`desktop/`, `web/`, `mobile/`), each in its own worktree. Other uses of worktrees or more agents need the owner's yes.
3. **Review the delivery:** a report is a claim, not evidence. Read the whole diff, look for changes outside the plan, verify that any UI change includes synchronized FigCraft updates in `design/v2/` (`build_screens.py check`, `main`, `monitors`, `overview.py`, and `design/v2/README.md`), and run the checks yourself (`scripts/verify.sh <app>`).
4. **Correct:** the orchestrator fixes what the review finds. A delivery that is wrong as a whole goes back to the same agent with the reasons.
5. **Integrate:** cherry-pick the reviewed commits onto the release branch, confirm `design/v2/` (FigCraft), `site/`, and `README.md` reflect all UI/user-facing changes, run the checks of the three apps there, then push and wait for CI.
6. **Close:** update the plan's status, stop the agent and the processes it left, and write new problems as new plans.

## Rules for every executor

- Work only in the folder given in the brief, never on the owner's library (`exports/`, `uploads/`, `shared/doclip.sqlite`).
- Follow the plan and its STOP conditions. Report problems outside its scope instead of fixing them.
- Make micro-commits as in `.agents/rules/changelog.md`, with the hooks on. No push, no new dependency, no subagents.
- Do not edit `plans/`, `CHANGELOG.md`, `STATUS.md` or version numbers.
- A change of the interface brings its change in `design/v2/` in the same delivery (via the FigCraft scripts in `design/v2/`, never hand-edited outputs).
- Run one cargo command at a time, with the same `CARGO_TARGET_DIR` for every agent, so that cargo's lock makes the builds take turns. Leave no process running.
- Report each step with the result that was really seen, and say what failed or was skipped.

## Plans about security

This repository is public. A plan that describes a security problem that is not fixed goes to GitHub only when the owner says so, as on 2026-12-26 for v0.17.0.
