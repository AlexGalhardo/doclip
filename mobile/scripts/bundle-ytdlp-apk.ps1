param(
    [Parameter(Mandatory = $true)]
    [string]$ApkPath,
    [string]$CacheDir = "",
    [string]$AndroidHome = $env:ANDROID_HOME
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($CacheDir)) {
    $CacheDir = Join-Path (Split-Path $PSScriptRoot -Parent) ".android-runtime-cache"
}

$Version = "0.18.1"
$LibAarUrl = "https://repo1.maven.org/maven2/io/github/junkfood02/youtubedl-android/library/$Version/library-$Version.aar"
$FfmpegAarUrl = "https://repo1.maven.org/maven2/io/github/junkfood02/youtubedl-android/ffmpeg/$Version/ffmpeg-$Version.aar"

if (!(Test-Path $ApkPath)) {
    throw "APK not found: $ApkPath"
}

New-Item -ItemType Directory -Force -Path $CacheDir | Out-Null
$LibAar = Join-Path $CacheDir "library-$Version.aar"
$FfmpegAar = Join-Path $CacheDir "ffmpeg-$Version.aar"

if (!(Test-Path $LibAar)) {
    Write-Host "[yt-dlp APK] Downloading youtubedl-android library-$Version.aar (CPython ARM64 + QuickJS + yt-dlp)..."
    Invoke-WebRequest -Uri $LibAarUrl -OutFile $LibAar
}
if (!(Test-Path $FfmpegAar)) {
    Write-Host "[yt-dlp APK] Downloading youtubedl-android ffmpeg-$Version.aar (FFmpeg + FFprobe ARM64)..."
    Invoke-WebRequest -Uri $FfmpegAarUrl -OutFile $FfmpegAar
}

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$ExtractDir = Join-Path $CacheDir "extracted-$Version"
$Arm64Dir = Join-Path $ExtractDir "lib\arm64-v8a"
$AssetsDir = Join-Path $ExtractDir "assets"
New-Item -ItemType Directory -Force -Path $Arm64Dir | Out-Null
New-Item -ItemType Directory -Force -Path $AssetsDir | Out-Null

function Extract-FromZip([string]$ZipPath, [hashtable]$EntryMap) {
    $zip = [IO.Compression.ZipFile]::OpenRead($ZipPath)
    try {
        foreach ($src in $EntryMap.Keys) {
            $dst = $EntryMap[$src]
            if (Test-Path $dst) { continue }
            $entry = $zip.GetEntry($src)
            if ($null -eq $entry) {
                throw "Missing entry '$src' in $ZipPath"
            }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $dst, $true)
        }
    } finally {
        $zip.Dispose()
    }
}

Extract-FromZip $LibAar @{
    "jni/arm64-v8a/libpython.so"     = (Join-Path $Arm64Dir "libpython.so")
    "jni/arm64-v8a/libpython.zip.so" = (Join-Path $Arm64Dir "libpython.zip.so")
    "jni/arm64-v8a/libqjs.so"        = (Join-Path $Arm64Dir "libqjs.so")
    "res/raw/ytdlp"                  = (Join-Path $AssetsDir "ytdlp")
}

Extract-FromZip $FfmpegAar @{
    "jni/arm64-v8a/libffmpeg.so"     = (Join-Path $Arm64Dir "libffmpeg.so")
    "jni/arm64-v8a/libffmpeg.zip.so" = (Join-Path $Arm64Dir "libffmpeg.zip.so")
    "jni/arm64-v8a/libffprobe.so"    = (Join-Path $Arm64Dir "libffprobe.so")
}

$WorkApk = "$ApkPath.ytdlp-work.apk"
$AlignedApk = "$ApkPath.ytdlp-aligned.apk"
Copy-Item -Force $ApkPath $WorkApk

Write-Host "[yt-dlp APK] Injecting ARM64 Python, QuickJS, FFmpeg, FFprobe and yt-dlp into APK..."
$apkZip = [IO.Compression.ZipFile]::Open($WorkApk, [IO.Compression.ZipArchiveMode]::Update)
try {
    # Remove old APK v1 signature entries so apksigner can re-sign cleanly
    $oldMeta = @($apkZip.Entries | Where-Object { $_.FullName -like "META-INF/*" })
    foreach ($e in $oldMeta) { $e.Delete() }

    $injectFiles = @(
        @{ Path = (Join-Path $Arm64Dir "libpython.so");     ZipName = "lib/arm64-v8a/libpython.so";     Level = [IO.Compression.CompressionLevel]::Optimal },
        @{ Path = (Join-Path $Arm64Dir "libpython.zip.so"); ZipName = "lib/arm64-v8a/libpython.zip.so"; Level = [IO.Compression.CompressionLevel]::NoCompression },
        @{ Path = (Join-Path $Arm64Dir "libqjs.so");        ZipName = "lib/arm64-v8a/libqjs.so";        Level = [IO.Compression.CompressionLevel]::Optimal },
        @{ Path = (Join-Path $Arm64Dir "libffmpeg.so");     ZipName = "lib/arm64-v8a/libffmpeg.so";     Level = [IO.Compression.CompressionLevel]::Optimal },
        @{ Path = (Join-Path $Arm64Dir "libffmpeg.zip.so"); ZipName = "lib/arm64-v8a/libffmpeg.zip.so"; Level = [IO.Compression.CompressionLevel]::NoCompression },
        @{ Path = (Join-Path $Arm64Dir "libffprobe.so");    ZipName = "lib/arm64-v8a/libffprobe.so";    Level = [IO.Compression.CompressionLevel]::Optimal },
        @{ Path = (Join-Path $AssetsDir "ytdlp");           ZipName = "assets/ytdlp";                   Level = [IO.Compression.CompressionLevel]::NoCompression }
    )

    foreach ($item in $injectFiles) {
        $existing = $apkZip.GetEntry($item.ZipName)
        if ($null -ne $existing) { $existing.Delete() }
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($apkZip, $item.Path, $item.ZipName, $item.Level) | Out-Null
    }
} finally {
    $apkZip.Dispose()
}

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

Write-Host "[yt-dlp APK] Running zipalign..."
& $ZipAlign -f -p 4 $WorkApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "zipalign failed with exit code $LASTEXITCODE" }

$Keystore = if ($env:DOCLIP_ANDROID_KEYSTORE) { $env:DOCLIP_ANDROID_KEYSTORE } else { Join-Path $env:USERPROFILE ".android\debug.keystore" }
$KsPass = if ($env:DOCLIP_ANDROID_KS_PASS) { $env:DOCLIP_ANDROID_KS_PASS } else { "pass:android" }
$KeyAlias = if ($env:DOCLIP_ANDROID_KEY_ALIAS) { $env:DOCLIP_ANDROID_KEY_ALIAS } else { "androiddebugkey" }
$KeyPass = if ($env:DOCLIP_ANDROID_KEY_PASS) { $env:DOCLIP_ANDROID_KEY_PASS } else { "pass:android" }

if (!(Test-Path $Keystore)) {
    throw "Android keystore not found at $Keystore"
}

Write-Host "[yt-dlp APK] Re-signing APK with apksigner..."
& $ApkSigner sign --ks $Keystore --ks-pass $KsPass --ks-key-alias $KeyAlias --key-pass $KeyPass --out $ApkPath $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "apksigner failed with exit code $LASTEXITCODE" }

Remove-Item -Force -ErrorAction SilentlyContinue $WorkApk, $AlignedApk, "$ApkPath.idsig"
$SizeMb = [Math]::Round((Get-Item $ApkPath).Length / 1MB, 1)
Write-Host "[yt-dlp APK] Standalone APK ready ($SizeMb MB): $ApkPath"
