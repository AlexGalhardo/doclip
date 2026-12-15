# Fluxo de Release Sincronizado e GitHub Releases

Todos os 3 alvos (`web/`, `desktop/`, `mobile/`) compartilham o mesmo carimbo **`MEMEVAULT_BUILD_STAMP`** no formato `DD-MM-AAAA_HH-MM`.

## Artefatos da Release

- `desktop/memevault-desktop_<STAMP>.exe` (Windows 10 nativo — GPUI Kit + SQLite)
- `web/memevault-web_<STAMP>.exe` (Servidor Web Windows — Laravel Rust + React + Inertia + Tailwind v4)
- `mobile/memevault-mobile_<STAMP>.apk` (Android APK — Slint Kit + SQLite + `VideoView` + `MediaMuxer`)

## Comandos

```powershell
# Build local sincronizado (Web + Desktop + Mobile)
cmd /c "C:\dev\vault\build-all-release.bat"

# Build sincronizado + publicação automática no GitHub Releases
cmd /c "C:\dev\vault\build-all-release.bat --publish"
```

## Versionamento e Changelog

- Segue **SemVer** (`v1.0.0`, `v1.1.0`, ...) e **Conventional Commits** (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`).
- Notas de release seguem **Keep a Changelog** (`CHANGELOG.md`).
- `STATUS.md` é sempre sobrescrito do zero com data e hora no fuso `America/Sao_Paulo`.
