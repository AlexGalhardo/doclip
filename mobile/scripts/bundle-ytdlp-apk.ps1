param(
    [Parameter(Mandatory = $true)]
    [string]$ApkPath,
    [string]$CacheDir = ""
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
Copy-Item -Force $ApkPath $WorkApk

Write-Host "[yt-dlp APK] Injecting ARM64 Python, QuickJS, FFmpeg, FFprobe and yt-dlp into APK..."
$apkZip = [IO.Compression.ZipFile]::Open($WorkApk, [IO.Compression.ZipArchiveMode]::Update)
try {
    # Remove old APK v1 signature entries so sign-apk.ps1 can sign cleanly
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

Move-Item -Force $WorkApk $ApkPath
Write-Host "[yt-dlp APK] Runtime embedded in $ApkPath"
