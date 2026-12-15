---
description: Mandatory Rust quality standards (BeautifulRust) for every MemeVault session.
---

# Rule: Mandatory Rust Quality (BeautifulRust)

1. **Mandatory activation at the start of every session:**
    - Whenever starting work involving Rust code (`shared/`, `desktop/`, `web/`, `mobile/`), diff reviews, refactoring, debugging, or release preparation, **read and apply** both installed skills:
        - `.agents/skills/rust-best-practices/SKILL.md`
        - `.agents/skills/rust-review/SKILL.md`
2. **Writing and evolving code (`rust-best-practices`):**
    - Avoid `unwrap()` on reachable production paths outside tests; prefer `Result`/`Option` or `expect("context explaining invariant")`.
    - Prefer `&str`/`&[T]` in parameters, model invariants with enums/newtypes instead of ambiguous `bool` flags, and avoid `.clone()` solely to appease the borrow checker.
3. **Mandatory verification before finishing (`rust-review`):**
    - Validate `cargo fmt --check`, `cargo clippy -j 1 --all-targets -- -D warnings`, and `cargo test -j 1` sequentially across `web/`, `desktop/`, and `mobile/`, maintaining **0 warnings**.
    - Follow `.agents/workflows/rust-session.md`.
