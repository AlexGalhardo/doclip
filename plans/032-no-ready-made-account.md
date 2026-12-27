# 032 — DoClip comes without a ready-made account

- Priority: P1 (asked by the owner on 2026-12-27, for v0.17.0). Effort: M. Risk: MED (sign-in).
- Lane: `C:/dev/doclip-wt/web` (`advisor/web`), on top of plan 018. Surfaces: `shared/`, `web/`, `desktop/`, `mobile/`, docs.

## Why

Every new database gets the account `alex` with the password `alex123`, and the message of a wrong password prints both. DoClip
is open source: other people install it, and nobody should get an account with a public password. This replaces the
older rule of the owner that `alex` / `alex123` must always exist.

## Behaviour

1. **New database: no account.** `ensure_seeded` still creates the categories and the first playlist, never a user. The first screen of
   the three apps is "Create account"; sign-in is shown when at least one account exists.
2. **First run** is `users is empty`, not `!setup_completed && users.len() <= 1`. `setup_completed` stays in the schema and in the MCP reply;
   do not change the database. With no account, "Back to sign in" has nowhere to go: hide it, and "Forgot the password" too.
3. **Existing databases keep their accounts**, `alex` included, with whatever password it has. Never delete or lock it.
4. **The message of a wrong password** says only that the username or the password is wrong, in the three languages, in the three apps.
   No text, log line or terminal output names a default account (`web/src/main.rs:119` prints one).
5. **The public password stays dangerous where it still exists**: keep the refusal of `alex123` from other computers and the notice that asks to change it
   (both only matter to databases from before). Rename the constant to say so (`OLD_PUBLIC_PASSWORD`) with one comment on why it exists. `DEFAULT_USERNAME` goes.
6. **Direct access** (accounts turned off: `AuthSession::direct_access()`, `mobile/src/mobile.rs` `set_current_user("alex")`) must not show `alex`: use `local`. Check what that name is
   used for in the store (two-factor, history) and that nothing depends on a row for it.
7. A forged or old web session of a user that does not exist is refused as today.

## Tests

Replace the seeded user in the tests by an account that each test creates (one helper per test crate; made-up names and passwords). Keep one test with a database
that has an old `alex` row with `alex123`: it signs in from the same computer, is refused from another one, and is told to change the password. Add: a new database has no
user and `alex` / `alex123` does not sign in; the first account becomes the administrator (it was the seeded one: check who gets `is_admin` today and that the first real account gets
it); the first screen asked is the creation; after it, sign-in.

## Docs

`AGENTS.md` (lines 13, 28 and 39), `.agents/rules/domain-doclip.md`, `docs/architecture.md`, `docs/database-schema.md`, `README.md`, `site/` and every other place found with
`git grep -n -i "alex123"` outside `plans/`, `design/`, `CHANGELOG.md`, `STATUS.md`, `TODO.md`.

## STOP and report

- A server on another computer or in a container can no longer create its first account in a way that worked before this plan.
- The database schema would have to change.

## Done when

`git grep -n -i alex123` shows only the old password constant, its tests and the history files; fmt, clippy with `-D warnings` and the tests pass in the three apps; the web app
opened with a new database shows "Create account", and creating it enters the library.
