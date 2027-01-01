# DoClip — Project Status

Last updated: **2027-01-01 15:50 BRT (`America/Sao_Paulo`)**
Current release: **`v0.20.3`** (branch `release/v0.20.3` -> `main`)

---

## Shipped in `v0.20.3`

- **Native In-App Self-Update on macOS & Linux (`desktop/`):** enabled automatic in-app download, live progress bar, SHA-256 verification, atomic bundle/binary replacement with rollback, and clean relaunch for macOS (`DoClip.app` via `.dmg` and portable `.tar.gz`) and Linux (`.AppImage` and portable `.tar.gz`), alongside Windows.

---

## Verification Summary (`v0.20.3`)

- `desktop/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib self_update` (18 passed, 0 failed) PASS.
- Hygiene: `python3 scripts/changelog.py check 0.20.3` PASS.
