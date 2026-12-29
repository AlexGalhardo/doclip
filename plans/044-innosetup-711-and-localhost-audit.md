# 044 — Inno Setup 7.1.1 Windows installer upgrade and auditable localhost installer test suite

- Priority: P1 (requested by the owner on 2026-12-29, for v0.19.0). Effort: M. Risk: LOW.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 041 (`doclip` CLI binary).
- Surfaces: `packaging/windows/doclip.iss`, `packaging/windows/build-installer.bat`, `packaging/windows/test-installer.ps1`, `.github/workflows/release.yml`, `desktop/tests/`.

## Why

DoClip's Windows installer (`packaging/windows/doclip.iss`, `packaging/windows/build-installer.bat`, and `.github/workflows/release.yml`) currently targets Inno Setup 6 (`Inno Setup 6\ISCC.exe`), only packages `doclip-desktop.exe` and `doclip-web.exe` (missing the new `doclip.exe` CLI binary and PATH option), and has no automated, auditable localhost verification proving that the compiled installer installs cleanly, launches the installed binaries without errors, and uninstalls without leftovers.

## Behaviour

1. **Inno Setup 7.1.1 (`packaging/windows/doclip.iss`, `packaging/windows/build-installer.bat`, `.github/workflows/release.yml`):**
   - Enforce minimum Inno Setup `7.1.1` (`#if VER < EncodeVer(7, 1, 1) #error ... #endif`) in `packaging/windows/doclip.iss` and enable native 64-bit Inno Setup 7 packaging (`ArchitecturesAllowed=x64compatible`, `ArchitecturesInstallIn64BitMode=x64compatible`).
   - Package all three Windows binaries: `doclip-desktop.exe`, `doclip-web.exe`, and `doclip.exe` (CLI), plus `LICENSE.md`.
   - Add an optional checked task `addtopath` ("Add `doclip` command-line tool to PATH") that cleanly appends `{app}` to `HKCU\Environment\Path` (without duplicating existing entries) and removes `{app}` on uninstall via `[Code]` Pascal script (also sets `ChangesEnvironment=yes`).
   - Update `packaging/windows/build-installer.bat` and `.github/workflows/release.yml` to discover Inno Setup 7 (`%LOCALAPPDATA%\Programs\Inno Setup 7\ISCC.exe`, `%ProgramFiles%\Inno Setup 7\ISCC.exe`, `%ProgramFiles(x86)%\Inno Setup 7\ISCC.exe`, or `PATH`), verify version >= `7.1.1`, and in CI download/install official `innosetup-7.1.1-x64.exe` from `https://files.jrsoftware.org/is/7/innosetup-7.1.1-x64.exe` when not pre-installed.

2. **Auditable localhost installer test suite (`packaging/windows/test-installer.ps1`):**
   - Accepts built binaries (or uses `desktop/target/release/` + `web/target/release/` or local ignored `.exe` paths) and a `--ReportPath` JSON audit output.
   - Verifies exact Inno Setup compiler version (`>= 7.1.1`) via `ISIDE.exe` / `ISCmplr.dll` and compiler output banner.
   - Compiles `packaging/windows/doclip.iss` into a temporary output directory.
   - Executes a real silent per-user install (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /DIR=<tmp_install> /NOICONS /TASKS="" /LOG=<install_log>`) so it never touches the user's real `%LOCALAPPDATA%\Programs\DoClip` or PATH.
   - Verifies:
     - Exit code `0` for install.
     - Exact SHA-256 hash match between source binaries and installed `doclip-desktop.exe`, `doclip-web.exe`, `doclip.exe`.
     - `LICENSE.md` and `unins000.exe` exist in `<tmp_install>`.
     - `<tmp_install>\doclip-desktop.exe --version` exits `0` and prints the expected version.
     - `<tmp_install>\doclip.exe --version` exits `0`.
     - `<tmp_install>\doclip.exe sites --json` exits `0` and returns valid JSON with all 31 named sites + `stream` + `web`.
     - `<tmp_install>\doclip.exe --db <tmp_db> stats --json` boots SQLite cleanly and exits `0`.
   - Executes silent uninstall (`<tmp_install>\unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=<uninstall_log>`) and verifies exit code `0` and complete removal of installed files.
   - Emits a machine-readable JSON audit report (compiler version, installer size & SHA-256, every step pass/fail & duration, install/uninstall log paths) plus a crisp console summary.

## Done when

- `packaging/windows/test-installer.ps1` compiles with Inno Setup `7.1.1`, installs, verifies all binaries & CLI commands, uninstalls cleanly, and exits `0` with all audit checks green on localhost.
- `.github/workflows/release.yml` and `packaging/windows/build-installer.bat` use Inno Setup `7.1.1` and package `doclip.exe` alongside `doclip-desktop.exe` and `doclip-web.exe`.
