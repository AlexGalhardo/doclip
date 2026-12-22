@echo off
setlocal

set "ROOT_DIR=%~dp0"
set "PUBLISH_GH=%DOCLIP_PUBLISH_GITHUB%"
if /I "%~1"=="--publish" set "PUBLISH_GH=1"

if not defined DOCLIP_RELEASE_TAG set "DOCLIP_RELEASE_TAG=v0.16.0"

if not defined DOCLIP_BUILD_STAMP (
    for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format dd-MM-yyyy_HH-mm"') do set "DOCLIP_BUILD_STAMP=%%i"
)
if not defined DOCLIP_RELEASE_TITLE set "DOCLIP_RELEASE_TITLE=%DOCLIP_RELEASE_TAG%"

rem Release notes come from CHANGELOG.md; a missing section stops before the long build.
if /I not "%PUBLISH_GH%"=="1" goto :notes_ready
if defined DOCLIP_RELEASE_NOTES_FILE goto :notes_ready
python "%ROOT_DIR%scripts\changelog.py" notes %DOCLIP_RELEASE_TAG% > "%TEMP%\doclip-release-notes.md"
if errorlevel 1 exit /b 1
set "DOCLIP_RELEASE_NOTES_FILE=%TEMP%\doclip-release-notes.md"
:notes_ready

echo Iniciando release sincronizado DoClip (Web + Desktop + Mobile) com stamp: %DOCLIP_BUILD_STAMP%
echo Titulo da Release: %DOCLIP_RELEASE_TITLE%
call "%ROOT_DIR%desktop\build-release.bat"
if errorlevel 1 exit /b %errorlevel%

set "GH_EXE=gh"
where gh >nul 2>&1
if errorlevel 1 (
    if exist "C:\Program Files\GitHub CLI\gh.exe" set "GH_EXE=C:\Program Files\GitHub CLI\gh.exe"
)

if /I not "%PUBLISH_GH%"=="1" exit /b 0

set "ASSET_DESKTOP=%ROOT_DIR%desktop\doclip-desktop_%DOCLIP_BUILD_STAMP%.exe"
set "ASSET_WEB=%ROOT_DIR%web\doclip-web_%DOCLIP_BUILD_STAMP%.exe"
set "ASSET_APK=%ROOT_DIR%mobile\doclip-mobile_%DOCLIP_BUILD_STAMP%.apk"

echo ============================================================================
echo Publicando release %DOCLIP_RELEASE_TAG% ("%DOCLIP_RELEASE_TITLE%") no GitHub Releases...
echo ============================================================================
pushd "%ROOT_DIR%"
"%GH_EXE%" release create "%DOCLIP_RELEASE_TAG%" ^
    "%ASSET_DESKTOP%" ^
    "%ASSET_WEB%" ^
    "%ASSET_APK%" ^
    --title "%DOCLIP_RELEASE_TITLE%" ^
    --notes-file "%DOCLIP_RELEASE_NOTES_FILE%"
set "GH_EXIT=%errorlevel%"
popd
exit /b %GH_EXIT%
