@echo off
setlocal enabledelayedexpansion
cd /d "%~dp0"

echo ============================================================
echo  MemeVault â€” Suite E2E Completa (Local + 5 Plataformas Reais)
echo  YouTube ^| X.com ^| Reddit ^| Instagram ^| TikTok
echo ============================================================

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
for /f "delims=" %%i in ('rustc --print sysroot 2^>nul') do (
    set "PATH=%%i\lib\rustlib\x86_64-pc-windows-msvc\bin;%PATH%"
)
where sccache >nul 2>nul && set "RUSTC_WRAPPER=sccache"
if exist "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat" (
    call "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat"
)

cd /d "%~dp0desktop"

echo.
echo [1/2] Rodando E2E local (Upload, Trim+Crop, MP4->MP3, 60s Split, Rename/Move)...
cargo test -j 1 --test e2e_platforms_test e2e_full_local_pipeline_upload_edit_mp3_split60_rename_move -- --nocapture
if errorlevel 1 (
    echo [ERRO] E2E local falhou!
    exit /b 1
)

echo.
echo [2/2] Rodando E2E LIVE com links reais das 5 plataformas...
cargo test -j 1 --test e2e_platforms_test e2e_live_downloads_all_five_platforms_and_mp4_to_mp3 -- --ignored --nocapture
if errorlevel 1 (
    echo [ERRO] E2E live falhou!
    exit /b 1
)

echo.
echo [OK] Todos os testes E2E (local + 5 plataformas reais) passaram!
exit /b 0
