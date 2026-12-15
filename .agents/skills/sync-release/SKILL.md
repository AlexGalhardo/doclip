---
name: sync-release
description: Compila e publica releases sincronizados do MemeVault (Desktop Windows, Web Laravel Rust e Mobile Android APK) no GitHub Releases.
---

# Skill: Release Sincronizado (MemeVault)

1. Confirme que todos os testes passam sequencialmente (`desktop/`, `web/`, `mobile/`) com 0 warnings e que `web/` compila com `bun run build`.
2. Atualize `CHANGELOG.md` (Keep a Changelog + SemVer) e `STATUS.md` (sobrescrito limpo com horario de Brasilia `America/Sao_Paulo`).
3. Faça commit seguindo Conventional Commits e `git push origin main`.
4. Execute `build-all-release.bat --publish` para gerar e publicar `memevault-desktop_<STAMP>.exe`, `memevault-web_<STAMP>.exe` e `memevault-mobile_<STAMP>.apk` na mesma tag SemVer no GitHub Releases.
