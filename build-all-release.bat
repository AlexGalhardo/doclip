@echo off
setlocal

set "ROOT_DIR=%~dp0"
set "PUBLISH_GH=%MEMEVAULT_PUBLISH_GITHUB%"
if /I "%~1"=="--publish" set "PUBLISH_GH=1"

if not defined MEMEVAULT_RELEASE_TAG set "MEMEVAULT_RELEASE_TAG=v1.0.0"

if not defined MEMEVAULT_BUILD_STAMP (
    for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format dd-MM-yyyy_HH-mm"') do set "MEMEVAULT_BUILD_STAMP=%%i"
)

echo Iniciando release sincronizado MemeVault (Web + Desktop + Mobile) com stamp: %MEMEVAULT_BUILD_STAMP%
call "%ROOT_DIR%desktop\build-release.bat"
if errorlevel 1 exit /b %errorlevel%

set "GH_EXE=gh"
where gh >nul 2>&1
if errorlevel 1 (
    if exist "C:\Program Files\GitHub CLI\gh.exe" set "GH_EXE=C:\Program Files\GitHub CLI\gh.exe"
)

if /I not "%PUBLISH_GH%"=="1" exit /b 0

set "ASSET_DESKTOP=%ROOT_DIR%desktop\memevault-desktop_%MEMEVAULT_BUILD_STAMP%.exe"
set "ASSET_WEB=%ROOT_DIR%web\memevault-web_%MEMEVAULT_BUILD_STAMP%.exe"
set "ASSET_APK=%ROOT_DIR%mobile\memevault-mobile_%MEMEVAULT_BUILD_STAMP%.apk"

echo ============================================================================
echo Publicando release %MEMEVAULT_RELEASE_TAG% (Build %MEMEVAULT_BUILD_STAMP%) no GitHub Releases...
echo ============================================================================
pushd "%ROOT_DIR%"
if defined MEMEVAULT_RELEASE_NOTES_FILE (
    "%GH_EXE%" release create "%MEMEVAULT_RELEASE_TAG%" ^
        "%ASSET_DESKTOP%" ^
        "%ASSET_WEB%" ^
        "%ASSET_APK%" ^
        --title "MemeVault %MEMEVAULT_RELEASE_TAG% (Build %MEMEVAULT_BUILD_STAMP%)" ^
        --notes-file "%MEMEVAULT_RELEASE_NOTES_FILE%"
) else (
    "%GH_EXE%" release create "%MEMEVAULT_RELEASE_TAG%" ^
        "%ASSET_DESKTOP%" ^
        "%ASSET_WEB%" ^
        "%ASSET_APK%" ^
        --title "MemeVault %MEMEVAULT_RELEASE_TAG% (Build %MEMEVAULT_BUILD_STAMP%)" ^
        --notes "### Added\n\n- **release:** Release inicial sincronizada MemeVault %MEMEVAULT_RELEASE_TAG% — Desktop Windows 10 (GPUI Kit), Web (Laravel Rust + React + Inertia + Tailwind v4) e Mobile Android APK (Slint Kit) [%MEMEVAULT_BUILD_STAMP%]."
)
set "GH_EXIT=%errorlevel%"
popd
exit /b %GH_EXIT%
