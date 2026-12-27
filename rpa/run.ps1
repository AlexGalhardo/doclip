# Builds the desktop app and the robot, then opens the robot.
#   .\rpa\run.ps1                          the window: pick the screens and press EXECUTAR
#   .\rpa\run.ps1 run                      every scenario, real mouse and keyboard
#   .\rpa\run.ps1 run --only download,edit some of them
#   .\rpa\run.ps1 run --background         the mouse does not move
#   .\rpa\run.ps1 run --background --open-issues
#   .\rpa\run.ps1 report-issues rpa\logs\<run>
#   .\rpa\run.ps1 list
#   .\rpa\run.ps1 inspect page:settings
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) { $cargo = "cargo" }
# A portable MSVC needs its environment; a Visual Studio install does not.
$msvc = Join-Path $env:LOCALAPPDATA "rust-setup\msvc\setup_x64.bat"
$prefix = if (Test-Path $msvc) { "`"$msvc`" >nul && " } else { "" }

function Invoke-Build([string]$What, [string]$Folder, [string]$Command) {
    Write-Host "Building $What..."
    Push-Location (Join-Path $repo $Folder)
    try {
        cmd /c "$prefix$Command"
        if ($LASTEXITCODE -ne 0) { throw "building $What failed" }
    } finally {
        Pop-Location
    }
}

Invoke-Build "the desktop app" "desktop" "`"$cargo`" build -j 1"
Invoke-Build "the robot" "rpa" "`"$cargo`" build --release -j 1"

$robotExe = if ($env:CARGO_TARGET_DIR) {
    Join-Path $env:CARGO_TARGET_DIR "release\doclip-rpa.exe"
} else {
    Join-Path $repo "rpa\target\release\doclip-rpa.exe"
}

Set-Location $repo
& $robotExe @args
exit $LASTEXITCODE
