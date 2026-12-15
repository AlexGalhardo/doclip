@echo off
setlocal

set "ROOT_DIR=%~dp0"
set "PUBLISH_GH=%MEMEVAULT_PUBLISH_GITHUB%"
if /I "%~1"=="--publish" set "PUBLISH_GH=1"

if not defined MEMEVAULT_RELEASE_TAG set "MEMEVAULT_RELEASE_TAG=v1.4.0"

if not defined MEMEVAULT_BUILD_STAMP (
    for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format dd-MM-yyyy_HH-mm"') do set "MEMEVAULT_BUILD_STAMP=%%i"
)
if not defined MEMEVAULT_RELEASE_TITLE (
    for /f "delims=" %%i in ('powershell -NoProfile -Command "$s='%MEMEVAULT_BUILD_STAMP%'; $p=$s.Split('_'); if($p.Length -ge 2){'Build ' + $p[0] + ' ' + $p[1].Replace('-',':')} else {'Build ' + (Get-Date -Format 'dd-MM-yyyy HH:mm')}"') do set "MEMEVAULT_RELEASE_TITLE=%%i"
)

echo Iniciando release sincronizado MemeVault (Web + Desktop + Mobile) com stamp: %MEMEVAULT_BUILD_STAMP%
echo Titulo da Release: %MEMEVAULT_RELEASE_TITLE%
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
echo Publicando release %MEMEVAULT_RELEASE_TAG% ("%MEMEVAULT_RELEASE_TITLE%") no GitHub Releases...
echo ============================================================================
pushd "%ROOT_DIR%"
if defined MEMEVAULT_RELEASE_NOTES_FILE (
    "%GH_EXE%" release create "%MEMEVAULT_RELEASE_TAG%" ^
        "%ASSET_DESKTOP%" ^
        "%ASSET_WEB%" ^
        "%ASSET_APK%" ^
        --title "%MEMEVAULT_RELEASE_TITLE%" ^
        --notes-file "%MEMEVAULT_RELEASE_NOTES_FILE%"
) else (
    "%GH_EXE%" release create "%MEMEVAULT_RELEASE_TAG%" ^
        "%ASSET_DESKTOP%" ^
        "%ASSET_WEB%" ^
        "%ASSET_APK%" ^
        --title "%MEMEVAULT_RELEASE_TITLE%" ^
        --notes "Release sincronizada MemeVault %MEMEVAULT_RELEASE_TAG% (%MEMEVAULT_RELEASE_TITLE%) Ã¢â‚¬â€ Desktop Windows 10 (GPUI Kit), Web (Laravel Rust + React + Inertia + Tailwind v4) e Mobile Android APK (Slint Kit)."
)
set "GH_EXIT=%errorlevel%"
popd
exit /b %GH_EXIT%
