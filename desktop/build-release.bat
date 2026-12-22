@echo off
setlocal

set "PROJECT_DIR=%~dp0"
if defined DOCLIP_BUILD_STAMP (
    set "STAMP=%DOCLIP_BUILD_STAMP%"
) else (
    for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format dd-MM-yyyy_HH-mm"') do set "STAMP=%%i"
)
set "BIN_NAME=doclip-desktop_%STAMP%.exe"
set "DOCLIP_BUILD_STAMP=%STAMP%"
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\.bun\bin;%PATH%"

if not defined RUSTC_WRAPPER (
    where sccache >nul 2>&1
    if not errorlevel 1 set "RUSTC_WRAPPER=sccache"
)
for /f "delims=" %%s in ('rustc --print sysroot 2^>nul') do (
    if exist "%%s\lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe" (
        set "PATH=%%s\lib\rustlib\x86_64-pc-windows-msvc\bin;%PATH%"
    )
)

set "MOBILE_DIR=%PROJECT_DIR%..\mobile\"
set "WEB_DIR=%PROJECT_DIR%..\web\"

echo ============================================================================
echo [1/4] Sincronizando migracoes e logo entre desktop, web e mobile (%STAMP%)
echo ============================================================================
if exist "%MOBILE_DIR%Cargo.toml" (
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_15_000001_create_doclip_tables.rs" "%MOBILE_DIR%database\migrations\2026_12_15_000001_create_doclip_tables.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_15_000002_create_activity_history.rs" "%MOBILE_DIR%database\migrations\2026_12_15_000002_create_activity_history.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_18_000003_add_history_source_and_asset.rs" "%MOBILE_DIR%database\migrations\2026_12_18_000003_add_history_source_and_asset.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_21_000004_add_vault_cover_image.rs" "%MOBILE_DIR%database\migrations\2026_12_21_000004_add_vault_cover_image.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_21_000005_add_asset_compressed.rs" "%MOBILE_DIR%database\migrations\2026_12_21_000005_add_asset_compressed.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_21_000006_create_user_backup_codes.rs" "%MOBILE_DIR%database\migrations\2026_12_21_000006_create_user_backup_codes.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_22_000007_add_user_totp.rs" "%MOBILE_DIR%database\migrations\2026_12_22_000007_add_user_totp.rs" >nul
    copy /Y "%PROJECT_DIR%assets\logo.svg" "%MOBILE_DIR%assets\logo.svg" >nul
    copy /Y "%PROJECT_DIR%assets\logo.png" "%MOBILE_DIR%assets\logo.png" >nul
)
if exist "%WEB_DIR%Cargo.toml" (
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_15_000001_create_doclip_tables.rs" "%WEB_DIR%database\migrations\2026_12_15_000001_create_doclip_tables.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_15_000002_create_activity_history.rs" "%WEB_DIR%database\migrations\2026_12_15_000002_create_activity_history.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_18_000003_add_history_source_and_asset.rs" "%WEB_DIR%database\migrations\2026_12_18_000003_add_history_source_and_asset.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_21_000004_add_vault_cover_image.rs" "%WEB_DIR%database\migrations\2026_12_21_000004_add_vault_cover_image.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_21_000005_add_asset_compressed.rs" "%WEB_DIR%database\migrations\2026_12_21_000005_add_asset_compressed.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_21_000006_create_user_backup_codes.rs" "%WEB_DIR%database\migrations\2026_12_21_000006_create_user_backup_codes.rs" >nul
    copy /Y "%PROJECT_DIR%database\migrations\2026_12_22_000007_add_user_totp.rs" "%WEB_DIR%database\migrations\2026_12_22_000007_add_user_totp.rs" >nul
    copy /Y "%PROJECT_DIR%assets\logo.svg" "%WEB_DIR%public\logo.svg" >nul
    copy /Y "%PROJECT_DIR%assets\logo.png" "%WEB_DIR%public\logo.png" >nul
)

if exist "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat" (
    call "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat"
)
if not defined GPUI_FXC_PATH (
    for /f "delims=" %%i in ('where fxc.exe 2^>nul') do if not defined GPUI_FXC_PATH set "GPUI_FXC_PATH=%%i"
)

echo ============================================================================
echo [2/4] Compilando Web (React + Inertia + Tailwind v4 + Laravel Rust)
echo ============================================================================
if exist "%WEB_DIR%package.json" (
    pushd "%WEB_DIR%"
    if not exist "node_modules" call bun install
    call bun run build
    if errorlevel 1 (
        popd
        exit /b %errorlevel%
    )
    cargo build --release -j 1
    if errorlevel 1 (
        popd
        exit /b %errorlevel%
    )
    copy /Y "%WEB_DIR%target\release\doclip-web.exe" "%WEB_DIR%doclip-web_%STAMP%.exe" >nul
    copy /Y "%WEB_DIR%target\release\doclip-web.exe" "%WEB_DIR%doclip-web.exe" >nul 2>&1
    for %%f in ("%WEB_DIR%doclip-web_*.exe") do (
        if /I not "%%~nxf"=="doclip-web_%STAMP%.exe" del /F /Q "%%~f" >nul 2>&1
    )
    popd
)

echo ============================================================================
echo [3/4] Compilando Desktop Windows (--release, -j 1)
echo ============================================================================
pushd "%PROJECT_DIR%"
cargo build --release -j 1
if errorlevel 1 (
    popd
    exit /b %errorlevel%
)

copy /Y "%PROJECT_DIR%target\release\doclip-desktop.exe" "%PROJECT_DIR%%BIN_NAME%" >nul
copy /Y "%PROJECT_DIR%target\release\doclip-desktop.exe" "%PROJECT_DIR%doclip-desktop.exe" >nul 2>&1
for %%f in ("%PROJECT_DIR%doclip-desktop_*.exe") do (
    if /I not "%%~nxf"=="%BIN_NAME%" del /F /Q "%%~f" >nul 2>&1
)
popd

if /I "%DOCLIP_SKIP_ANDROID%"=="1" (
    echo [4/4] Build Mobile ignorado ^(DOCLIP_SKIP_ANDROID=1^).
    exit /b 0
)

if exist "%MOBILE_DIR%build-apk.bat" (
    echo ============================================================================
    echo [4/4] Compilando Mobile Android APK (%STAMP%)
    echo ============================================================================
    call "%MOBILE_DIR%build-apk.bat"
    if errorlevel 1 exit /b %errorlevel%
)

echo ============================================================================
echo Release sincronizado DoClip concluido [%STAMP%]:
echo   - Desktop : %PROJECT_DIR%%BIN_NAME%
echo   - Web     : %WEB_DIR%doclip-web_%STAMP%.exe
echo   - Mobile  : %MOBILE_DIR%doclip-mobile_%STAMP%.apk
echo ============================================================================
endlocal
