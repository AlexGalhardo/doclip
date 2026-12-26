@echo off
setlocal

set "PROJECT_DIR=%~dp0"
if defined DOCLIP_BUILD_STAMP (
    set "STAMP=%DOCLIP_BUILD_STAMP%"
) else (
    for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format dd-MM-yyyy_HH-mm"') do set "STAMP=%%i"
)
set "APK_NAME=doclip-mobile_%STAMP%.apk"
set "DOCLIP_BUILD_STAMP=%STAMP%"
set "SIGN_SCRIPT=%PROJECT_DIR%scripts\sign-apk.ps1"

powershell -NoProfile -ExecutionPolicy Bypass -File "%SIGN_SCRIPT%" -CheckOnly
if errorlevel 1 exit /b 1

set "DESKTOP_DIR=%PROJECT_DIR%..\desktop\"
if exist "%DESKTOP_DIR%Cargo.toml" (
    copy /Y "%DESKTOP_DIR%database\migrations\2026_12_15_000001_create_doclip_tables.rs" "%PROJECT_DIR%database\migrations\2026_12_15_000001_create_doclip_tables.rs" >nul
    copy /Y "%DESKTOP_DIR%database\migrations\2026_12_15_000002_create_activity_history.rs" "%PROJECT_DIR%database\migrations\2026_12_15_000002_create_activity_history.rs" >nul
    copy /Y "%DESKTOP_DIR%database\migrations\2026_12_18_000003_add_history_source_and_asset.rs" "%PROJECT_DIR%database\migrations\2026_12_18_000003_add_history_source_and_asset.rs" >nul
    copy /Y "%DESKTOP_DIR%assets\logo.svg" "%PROJECT_DIR%assets\logo.svg" >nul
    copy /Y "%DESKTOP_DIR%assets\logo.png" "%PROJECT_DIR%assets\logo.png" >nul
    copy /Y "%DESKTOP_DIR%assets\logo.png" "%PROJECT_DIR%android\res\drawable\doclip.png" >nul
)

if not defined JAVA_HOME (
    if exist "%LOCALAPPDATA%\PatrimonioAndroid\jdk-17.0.21.1+2" (
        set "JAVA_HOME=%LOCALAPPDATA%\PatrimonioAndroid\jdk-17.0.21.1+2"
    )
)
if not defined ANDROID_HOME (
    if exist "%LOCALAPPDATA%\PatrimonioAndroid\sdk" (
        set "ANDROID_HOME=%LOCALAPPDATA%\PatrimonioAndroid\sdk"
    )
)
if not defined ANDROID_NDK_ROOT (
    if exist "%LOCALAPPDATA%\PatrimonioAndroid\android-ndk-r30" (
        set "ANDROID_NDK_ROOT=%LOCALAPPDATA%\PatrimonioAndroid\android-ndk-r30"
    )
)

set "PATH=%USERPROFILE%\.cargo\bin;%JAVA_HOME%\bin;%PATH%"
for /f "delims=" %%s in ('rustc --print sysroot 2^>nul') do (
    if exist "%%s\lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe" (
        set "PATH=%%s\lib\rustlib\x86_64-pc-windows-msvc\bin;%PATH%"
    )
)
if not defined RUSTC_WRAPPER (
    where sccache >nul 2>&1
    if not errorlevel 1 set "RUSTC_WRAPPER=sccache"
)

if exist "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat" (
    call "%LOCALAPPDATA%\rust-setup\msvc\setup_x64.bat"
)

set "TARGET_DIR=%PROJECT_DIR%target"
if defined CARGO_TARGET_DIR set "TARGET_DIR=%CARGO_TARGET_DIR%"

rem cargo-apk2 refuses a release build without a key. This signature is thrown away: sign-apk.ps1
rem puts the real one, so the public password of the debug key is enough here.
set "CARGO_APK_RELEASE_KEYSTORE=%USERPROFILE%\.android\debug.keystore"
set "CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android"
if not exist "%CARGO_APK_RELEASE_KEYSTORE%" (
    echo Falta %CARGO_APK_RELEASE_KEYSTORE%: rode "cargo apk2 build --lib" uma vez para cria-lo.
    exit /b 1
)

pushd "%PROJECT_DIR%"
cargo apk2 build --release --target aarch64-linux-android --lib
if errorlevel 1 (
    popd
    exit /b 1
)

set "SRC_APK="
if exist "%TARGET_DIR%\release\apk\doclip-android.apk" (
    set "SRC_APK=%TARGET_DIR%\release\apk\doclip-android.apk"
) else if exist "%TARGET_DIR%\aarch64-linux-android\release\apk\doclip-android.apk" (
    set "SRC_APK=%TARGET_DIR%\aarch64-linux-android\release\apk\doclip-android.apk"
)

if not defined SRC_APK (
    echo APK gerado nao encontrado em %TARGET_DIR%\release\apk\doclip-android.apk
    popd
    exit /b 1
)

set "WORK_APK=%PROJECT_DIR%doclip-mobile.unsigned.apk"
copy /Y "%SRC_APK%" "%WORK_APK%" >nul
if errorlevel 1 (
    popd
    exit /b 1
)

if /I not "%DOCLIP_SKIP_EMBED_YTDLP%"=="1" (
    echo Embutindo runtime yt-dlp + Python ARM64 + QuickJS + FFmpeg no APK...
    powershell -NoProfile -ExecutionPolicy Bypass -File "%PROJECT_DIR%scripts\bundle-ytdlp-apk.ps1" -ApkPath "%WORK_APK%"
    if errorlevel 1 (
        del /F /Q "%WORK_APK%" >nul 2>&1
        popd
        exit /b 1
    )
)

powershell -NoProfile -ExecutionPolicy Bypass -File "%SIGN_SCRIPT%" -ApkPath "%WORK_APK%" -OutPath "%PROJECT_DIR%%APK_NAME%" -AndroidHome "%ANDROID_HOME%"
if errorlevel 1 (
    del /F /Q "%WORK_APK%" >nul 2>&1
    popd
    exit /b 1
)
del /F /Q "%WORK_APK%" >nul 2>&1

copy /Y "%PROJECT_DIR%%APK_NAME%" "%PROJECT_DIR%doclip-mobile.apk" >nul 2>&1
for %%f in ("%PROJECT_DIR%doclip-mobile_*.apk") do (
    if /I not "%%~nxf"=="%APK_NAME%" del /F /Q "%%~f" >nul 2>&1
)

echo APK gerado: %PROJECT_DIR%%APK_NAME%
echo APK atualizado: %PROJECT_DIR%doclip-mobile.apk
popd
endlocal
