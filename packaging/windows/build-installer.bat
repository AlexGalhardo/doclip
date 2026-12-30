@echo off
setlocal

set "SCRIPT_DIR=%~dp0"
set "REPO_ROOT=%SCRIPT_DIR%..\.."
set "OUT_DIR=%REPO_ROOT%\dist"
set "VERSION=%~1"
if "%VERSION%"=="" set "VERSION=0.20.0"

set "DESKTOP_EXE=%REPO_ROOT%\desktop\target\release\doclip-desktop.exe"
set "CLI_EXE=%REPO_ROOT%\desktop\target\release\doclip.exe"
set "WEB_EXE=%REPO_ROOT%\web\target\release\doclip-web.exe"

if not exist "%DESKTOP_EXE%" (
    echo [ERROR] Desktop binary not found: %DESKTOP_EXE%
    echo Run build-all-release.bat or cargo build --release first.
    exit /b 1
)
if not exist "%CLI_EXE%" (
    echo [ERROR] CLI binary not found: %CLI_EXE%
    echo Run cargo build --release in desktop\ first.
    exit /b 1
)
if not exist "%WEB_EXE%" (
    echo [ERROR] Web binary not found: %WEB_EXE%
    echo Run build-all-release.bat or cargo build --release first.
    exit /b 1
)

if not exist "%OUT_DIR%" mkdir "%OUT_DIR%"

powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%make-ico.ps1" -InputPng "%REPO_ROOT%\desktop\assets\logo.png" -OutputIco "%OUT_DIR%\doclip.ico"
if errorlevel 1 exit /b %errorlevel%

set "ISCC_EXE="
if exist "%LOCALAPPDATA%\Programs\Inno Setup 7\ISCC.exe" set "ISCC_EXE=%LOCALAPPDATA%\Programs\Inno Setup 7\ISCC.exe"
if not defined ISCC_EXE if exist "%ProgramFiles%\Inno Setup 7\ISCC.exe" set "ISCC_EXE=%ProgramFiles%\Inno Setup 7\ISCC.exe"
if not defined ISCC_EXE if exist "%ProgramFiles(x86)%\Inno Setup 7\ISCC.exe" set "ISCC_EXE=%ProgramFiles(x86)%\Inno Setup 7\ISCC.exe"
if not defined ISCC_EXE (
    for /f "delims=" %%i in ('where iscc 2^>nul') do if not defined ISCC_EXE set "ISCC_EXE=%%i"
)

if not defined ISCC_EXE (
    echo [ERROR] Inno Setup 7.1.1+ ^(ISCC.exe^) not found.
    echo Download from: https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe
    exit /b 1
)

"%ISCC_EXE%" /DAppVersion=%VERSION% /DDesktopExe="%DESKTOP_EXE%" /DCliExe="%CLI_EXE%" /DWebExe="%WEB_EXE%" /DIconFile="%OUT_DIR%\doclip.ico" /DOutputDir="%OUT_DIR%" "%SCRIPT_DIR%doclip.iss"
if errorlevel 1 exit /b %errorlevel%

echo [OK] Windows installer created with Inno Setup 7: %OUT_DIR%\doclip-setup-%VERSION%-windows-x64.exe
endlocal
