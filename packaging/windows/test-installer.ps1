<#
.SYNOPSIS
Auditable localhost end-to-end test suite for the DoClip Inno Setup 7.1.1+ Windows installer.

.DESCRIPTION
Compiles packaging\windows\doclip.iss with Inno Setup 7.1.1+, runs a real isolated silent install
into a temporary folder (never touching the user's real installation or PATH), audits SHA-256 parity
and live CLI/Desktop execution from the installed directory, runs a silent uninstall, verifies zero
leftover files, and writes a machine-readable JSON audit report.
#>
[CmdletBinding()]
param(
    [string]$Version = "",
    [string]$DesktopExe = "",
    [string]$CliExe = "",
    [string]$WebExe = "",
    [string]$ReportPath = ""
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
if (-not $Version) {
    $cargoToml = Get-Content (Join-Path $RepoRoot "desktop\Cargo.toml") -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "Could not read version from desktop\Cargo.toml"
    }
}

function Resolve-Binary([string]$Explicit, [string[]]$Fallbacks, [string]$Label) {
    if ($Explicit -and (Test-Path $Explicit)) { return (Resolve-Path $Explicit).Path }
    foreach ($cand in $Fallbacks) {
        if (Test-Path $cand) { return (Resolve-Path $cand).Path }
    }
    throw "$Label binary not found. Checked: $($Fallbacks -join ', ')"
}

$DesktopPath = Resolve-Binary $DesktopExe @(
    (Join-Path $RepoRoot "desktop\target\release\doclip-desktop.exe"),
    (Join-Path $RepoRoot "desktop\target\debug\doclip-desktop.exe"),
    (Join-Path $RepoRoot "desktop\doclip-desktop.exe")
) "Desktop"

$CliPath = Resolve-Binary $CliExe @(
    (Join-Path $RepoRoot "desktop\target\release\doclip.exe"),
    (Join-Path $RepoRoot "desktop\target\debug\doclip.exe")
) "CLI"

$WebPath = Resolve-Binary $WebExe @(
    (Join-Path $RepoRoot "web\target\release\doclip-web.exe"),
    (Join-Path $RepoRoot "web\target\debug\doclip-web.exe"),
    (Join-Path $RepoRoot "web\doclip-web.exe")
) "Web"

function Find-InnoSetup7 {
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 7\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 7\ISCC.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 7\ISCC.exe")
    )
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) { return $c }
    }
    $onPath = Get-Command iscc -ErrorAction SilentlyContinue
    if ($onPath) { return $onPath.Source }
    throw "Inno Setup 7.1.1+ (ISCC.exe) not found."
}

$IsccExe = Find-InnoSetup7
$InnoDir = Split-Path $IsccExe -Parent
$InnoVersion = "unknown"
$WhatsNew = Join-Path $InnoDir "whatsnew.htm"
if (Test-Path $WhatsNew) {
    $match = Select-String -Path $WhatsNew -Pattern 'class="ver">\s*([0-9]+\.[0-9]+\.[0-9]+)' | Select-Object -First 1
    if ($match) { $InnoVersion = $match.Matches[0].Groups[1].Value }
}

$AuditRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("doclip-installer-audit-" + [Guid]::NewGuid().ToString("N").Substring(0, 8))
$DistDir = Join-Path $AuditRoot "dist"
$InstallDir = Join-Path $AuditRoot "installed"
$LogsDir = Join-Path $AuditRoot "logs"
$TestDataDir = Join-Path $AuditRoot "data"
New-Item -ItemType Directory -Force $DistDir, $LogsDir, $TestDataDir | Out-Null

$Checks = New-Object System.Collections.Generic.List[object]
function Record-Check([string]$Name, [bool]$Passed, [string]$Detail) {
    $Checks.Add([PSCustomObject]@{
        name   = $Name
        passed = $Passed
        detail = $Detail
    })
    $tag = if ($Passed) { "[PASS]" } else { "[FAIL]" }
    Write-Host "$tag $Name — $Detail"
}

$InstallerPath = ""
$InstallerSha = ""
$OverallPass = $true

try {
    # 1. Verify Inno Setup version >= 7.1.1
    $verOk = $false
    if ($InnoVersion -match '^\d+\.\d+\.\d+$') {
        $verOk = ([version]$InnoVersion -ge [version]"7.1.1")
    }
    Record-Check "inno_setup_version" $verOk "ISCC=$IsccExe version=$InnoVersion (required >= 7.1.1)"
    if (-not $verOk) { $OverallPass = $false }

    # 2. Build .ico and compile doclip.iss
    $IcoPath = Join-Path $DistDir "doclip.ico"
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "make-ico.ps1") `
        -InputPng (Join-Path $RepoRoot "desktop\assets\logo.png") `
        -OutputIco $IcoPath
    $icoOk = ($LASTEXITCODE -eq 0 -and (Test-Path $IcoPath))
    Record-Check "build_ico" $icoOk "icon=$IcoPath"
    if (-not $icoOk) { throw "Failed to build icon." }

    $IssPath = Join-Path $PSScriptRoot "doclip.iss"
    $compileLog = Join-Path $LogsDir "compile.log"
    $compileOut = & $IsccExe `
        "/DAppVersion=$Version" `
        "/DDesktopExe=$DesktopPath" `
        "/DCliExe=$CliPath" `
        "/DWebExe=$WebPath" `
        "/DIconFile=$IcoPath" `
        "/DOutputDir=$DistDir" `
        $IssPath 2>&1
    $compileOut | Out-File -FilePath $compileLog -Encoding utf8
    $InstallerPath = Join-Path $DistDir "doclip-setup-$Version-windows-x64.exe"
    $compileOk = ($LASTEXITCODE -eq 0 -and (Test-Path $InstallerPath))
    if ($compileOk) {
        $InstallerSha = (Get-FileHash $InstallerPath -Algorithm SHA256).Hash
        $sizeMb = [math]::Round((Get-Item $InstallerPath).Length / 1MB, 2)
        Record-Check "compile_installer" $true "output=$InstallerPath size=${sizeMb}MB sha256=$InstallerSha"
    } else {
        Record-Check "compile_installer" $false "ISCC exit=$LASTEXITCODE see $compileLog"
        throw "ISCC compilation failed."
    }

    # 3. Silent isolated per-user install (no desktop icons, no PATH mutation)
    $installLog = Join-Path $LogsDir "install.log"
    $installProc = Start-Process -FilePath $InstallerPath `
        -ArgumentList @(
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/CURRENTUSER",
            "/NOICONS",
            '/TASKS=""',
            "/DIR=$InstallDir",
            "/LOG=$installLog"
        ) -Wait -PassThru
    $installOk = ($installProc.ExitCode -eq 0)
    Record-Check "silent_install" $installOk "exit=$($installProc.ExitCode) dir=$InstallDir"
    if (-not $installOk) { throw "Silent install failed with exit $($installProc.ExitCode)." }

    # 4. Verify installed artifacts & exact SHA-256 parity
    $expectedBinaries = @(
        @{ Name = "doclip-desktop.exe"; Source = $DesktopPath },
        @{ Name = "doclip.exe";         Source = $CliPath },
        @{ Name = "doclip-web.exe";     Source = $WebPath }
    )
    foreach ($item in $expectedBinaries) {
        $destFile = Join-Path $InstallDir $item.Name
        if (-not (Test-Path $destFile)) {
            Record-Check "sha256_$($item.Name)" $false "missing at $destFile"
            $OverallPass = $false
            continue
        }
        $srcHash = (Get-FileHash $item.Source -Algorithm SHA256).Hash
        $dstHash = (Get-FileHash $destFile -Algorithm SHA256).Hash
        $match = ($srcHash -eq $dstHash)
        Record-Check "sha256_$($item.Name)" $match "sha256=$dstHash"
        if (-not $match) { $OverallPass = $false }
    }

    $licenseOk = Test-Path (Join-Path $InstallDir "LICENSE.md")
    $uninsPath = Join-Path $InstallDir "unins000.exe"
    $uninsExists = Test-Path $uninsPath
    Record-Check "installed_support_files" ($licenseOk -and $uninsExists) "LICENSE.md=$licenseOk unins000.exe=$uninsExists"
    if (-not ($licenseOk -and $uninsExists)) { $OverallPass = $false }

    # 5. Run installed Desktop & CLI binaries from the installed folder
    $installedDesktop = Join-Path $InstallDir "doclip-desktop.exe"
    $installedCli = Join-Path $InstallDir "doclip.exe"
    $deskVerOut = (& $installedDesktop --version 2>&1) -join " "
    $deskVerOk = ($LASTEXITCODE -eq 0)
    Record-Check "installed_desktop_version" $deskVerOk "exit=$LASTEXITCODE out=$deskVerOut"
    if (-not $deskVerOk) { $OverallPass = $false }

    $cliVerOut = (& $installedCli version --json 2>&1) -join "`n"
    $cliVerOk = ($LASTEXITCODE -eq 0 -and ($cliVerOut | ConvertFrom-Json).version -eq $Version)
    Record-Check "installed_cli_version" $cliVerOk "exit=$LASTEXITCODE version=$Version"
    if (-not $cliVerOk) { $OverallPass = $false }

    $sitesOut = (& $installedCli sites --json 2>&1) -join "`n"
    $sitesJson = $sitesOut | ConvertFrom-Json
    $sitesOk = ($LASTEXITCODE -eq 0 -and $sitesJson.named_sites_count -eq 31 -and $sitesJson.total_remote_targets -eq 33)
    Record-Check "installed_cli_sites" $sitesOk "named=$($sitesJson.named_sites_count) total=$($sitesJson.total_remote_targets)"
    if (-not $sitesOk) { $OverallPass = $false }

    $testDb = Join-Path $TestDataDir "audit.sqlite"
    $statsOut = (& $installedCli --db $testDb stats --json 2>&1) -join "`n"
    $statsJson = $statsOut | ConvertFrom-Json
    $statsOk = ($LASTEXITCODE -eq 0 -and $statsJson.playlists -eq 0)
    Record-Check "installed_cli_db_boot" $statsOk "playlists=$($statsJson.playlists)"
    if (-not $statsOk) { $OverallPass = $false }

    $pdfOut = Join-Path $TestDataDir "history.pdf"
    $histOut = (& $installedCli --db $testDb history --export pdf -o $pdfOut --json 2>&1) -join "`n"
    $pdfHeader = if (Test-Path $pdfOut) { ([System.IO.File]::ReadAllBytes($pdfOut) | Select-Object -First 8) -join "," } else { "" }
    $pdfOk = ($LASTEXITCODE -eq 0 -and (Test-Path $pdfOut) -and $pdfHeader -eq "37,80,68,70,45,49,46,52")
    Record-Check "installed_cli_history_pdf" $pdfOk "pdf=$pdfOut"
    if (-not $pdfOk) { $OverallPass = $false }

    # 6. Silent uninstall & zero leftover check
    $uninstallLog = Join-Path $LogsDir "uninstall.log"
    $uninsProc = Start-Process -FilePath $uninsPath `
        -ArgumentList @(
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/LOG=$uninstallLog"
        ) -Wait -PassThru
    # Inno Setup uninstaller spawns a helper in %TEMP% to delete unins000.exe asynchronously
    for ($wait = 0; $wait -lt 20; $wait++) {
        if (-not (Test-Path $InstallDir)) { break }
        $leftovers = @(Get-ChildItem $InstallDir -ErrorAction SilentlyContinue)
        if ($leftovers.Count -eq 0) { break }
        Start-Sleep -Milliseconds 300
    }
    $remaining = if (Test-Path $InstallDir) { @(Get-ChildItem $InstallDir -Recurse -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name) } else { @() }
    $uninsOk = ($uninsProc.ExitCode -eq 0 -and $remaining.Count -eq 0)
    Record-Check "silent_uninstall_clean" $uninsOk "exit=$($uninsProc.ExitCode) remaining=$($remaining.Count)"
    if (-not $uninsOk) { $OverallPass = $false }
} finally {
    $report = [PSCustomObject]@{
        audited_at     = (Get-Date).ToString("o")
        app_version    = $Version
        inno_version   = $InnoVersion
        iscc_path      = $IsccExe
        installer_path = $InstallerPath
        installer_sha256 = $InstallerSha
        passed         = $OverallPass
        checks         = $Checks
    }
    if ($ReportPath) {
        $parent = Split-Path $ReportPath -Parent
        if ($parent) { New-Item -ItemType Directory -Force $parent | Out-Null }
        $report | ConvertTo-Json -Depth 6 | Out-File -FilePath $ReportPath -Encoding utf8
        Write-Host "Audit report written to: $ReportPath"
    }
    # Clean up temporary audit workspace
    Remove-Item -Path $AuditRoot -Recurse -Force -ErrorAction SilentlyContinue
}

if (-not $OverallPass) {
    exit 1
}
Write-Host "`n[OK] All Inno Setup $InnoVersion installer audit checks passed!"
exit 0
