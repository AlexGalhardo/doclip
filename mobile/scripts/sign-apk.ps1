# Aligns and signs an APK, then checks that it carries DoClip's permanent certificate.
param(
    [string]$ApkPath = "",
    [string]$OutPath = "",
    [string]$AndroidHome = $env:ANDROID_HOME,
    # Only checks the signing variables, so that a long build does not end in a missing key.
    [switch]$CheckOnly
)

$ErrorActionPreference = "Stop"

# Android refuses an update signed with another certificate: the user would have to uninstall,
# which deletes the library. This is the certificate of v0.16.0 and must never change.
$PermanentCertSha256 = "e41990129c32f7b4ef49abb12ff9175703bfdca0e28c81d4ffedaf3d62efac5b"

$TestSigning = $false
if ([string]::IsNullOrWhiteSpace($env:DOCLIP_ANDROID_KEYSTORE)) {
    if ($env:DOCLIP_ALLOW_DEBUG_SIGNING -ne "1") {
        throw ("No signing key. Set DOCLIP_ANDROID_KEYSTORE, DOCLIP_ANDROID_KS_PASS and " +
            "DOCLIP_ANDROID_KEY_ALIAS (and DOCLIP_ANDROID_KEY_PASS if the key has its own password). " +
            "For a local test build only, set DOCLIP_ALLOW_DEBUG_SIGNING=1. See docs/release-workflow.md.")
    }
    $TestSigning = $true
    $Keystore = Join-Path $env:USERPROFILE ".android\debug.keystore"
    $KeyAlias = "androiddebugkey"
    $StorePassSource = "env:DOCLIP_TEST_SIGNING_PASS"
    $KeyPassSource = $StorePassSource
    $env:DOCLIP_TEST_SIGNING_PASS = "android"
    Write-Warning "TEST SIGNING with this computer's debug key. Do NOT publish this APK."
} else {
    foreach ($name in "DOCLIP_ANDROID_KS_PASS", "DOCLIP_ANDROID_KEY_ALIAS") {
        if ([string]::IsNullOrEmpty([Environment]::GetEnvironmentVariable($name))) {
            throw "DOCLIP_ANDROID_KEYSTORE is set but $name is not. See docs/release-workflow.md."
        }
    }
    $Keystore = $env:DOCLIP_ANDROID_KEYSTORE
    $KeyAlias = $env:DOCLIP_ANDROID_KEY_ALIAS
    # `env:NAME` keeps the passwords out of the command line, which other processes can read.
    $StorePassSource = "env:DOCLIP_ANDROID_KS_PASS"
    $KeyPassSource = if ($env:DOCLIP_ANDROID_KEY_PASS) { "env:DOCLIP_ANDROID_KEY_PASS" } else { $StorePassSource }
}
if (!(Test-Path $Keystore)) {
    throw "Android keystore not found at $Keystore"
}
if ($CheckOnly) { exit 0 }

if (!(Test-Path $ApkPath)) { throw "APK not found: $ApkPath" }
if ([string]::IsNullOrWhiteSpace($OutPath)) { throw "Missing -OutPath" }

if ([string]::IsNullOrWhiteSpace($AndroidHome)) {
    $AndroidHome = Join-Path $env:LOCALAPPDATA "PatrimonioAndroid\sdk"
}
$BuildToolsRoot = Join-Path $AndroidHome "build-tools"
$LatestBuildTools = Get-ChildItem $BuildToolsRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
if ($null -eq $LatestBuildTools) {
    throw "Android SDK build-tools not found under $BuildToolsRoot"
}
$ZipAlign = Join-Path $LatestBuildTools.FullName "zipalign.exe"
$ApkSigner = Join-Path $LatestBuildTools.FullName "apksigner.bat"

$AlignedApk = "$ApkPath.aligned.apk"
$SignedApk = "$ApkPath.signed.apk"
try {
    Write-Host "[APK] Aligning..."
    & $ZipAlign -f -p 4 $ApkPath $AlignedApk
    if ($LASTEXITCODE -ne 0) { throw "zipalign failed with exit code $LASTEXITCODE" }

    Write-Host "[APK] Signing..."
    & $ApkSigner sign --ks $Keystore --ks-pass $StorePassSource --ks-key-alias $KeyAlias --key-pass $KeyPassSource --out $SignedApk $AlignedApk
    if ($LASTEXITCODE -ne 0) { throw "apksigner failed with exit code $LASTEXITCODE" }

    $Report = (& $ApkSigner verify --print-certs $SignedApk) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "The signature of the APK is not valid" }
    $Certificates = @([regex]::Matches($Report, "certificate SHA-256 digest: ([0-9a-f]{64})") |
        ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique)
    if ($Certificates.Count -eq 0) { throw "apksigner reported no certificate" }
    Write-Host "[APK] Certificate SHA-256: $($Certificates -join ', ')"
    if (!$TestSigning -and ($Certificates.Count -ne 1 -or $Certificates[0] -ne $PermanentCertSha256)) {
        throw "Wrong certificate: users could not update to this APK. Expected $PermanentCertSha256"
    }

    Move-Item -Force $SignedApk $OutPath
} finally {
    Remove-Item -Force -ErrorAction SilentlyContinue $AlignedApk, $SignedApk, "$SignedApk.idsig"
}

$SizeMb = [Math]::Round((Get-Item $OutPath).Length / 1MB, 1)
Write-Host "[APK] Ready ($SizeMb MB): $OutPath"
if ($TestSigning) { Write-Warning "This APK is for local tests only. Do NOT publish it." }
