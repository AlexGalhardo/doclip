param(
    [Parameter(Mandatory = $true)]
    [string]$InputPng,

    [Parameter(Mandatory = $true)]
    [string]$OutputIco
)

$ErrorActionPreference = 'Stop'

$resolvedIn = (Resolve-Path $InputPng).Path
$outDir = Split-Path -Parent $OutputIco
if ($outDir -and -not (Test-Path $outDir)) {
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}
$resolvedOut = [System.IO.Path]::GetFullPath($OutputIco)

# Build a 256x256 PNG-in-ICO icon using built-in Windows .NET System.Drawing
Add-Type -AssemblyName System.Drawing

$src = [System.Drawing.Image]::FromFile($resolvedIn)
try {
    $bmp = New-Object System.Drawing.Bitmap(256, 256)
    try {
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        try {
            $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
            $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
            $g.DrawImage($src, 0, 0, 256, 256)
        } finally {
            $g.Dispose()
        }

        $ms = New-Object System.IO.MemoryStream
        try {
            $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
            $pngBytes = $ms.ToArray()
        } finally {
            $ms.Dispose()
        }
    } finally {
        $bmp.Dispose()
    }
} finally {
    $src.Dispose()
}

$fs = [System.IO.File]::Create($resolvedOut)
try {
    $bw = New-Object System.IO.BinaryWriter($fs)
    try {
        # ICONDIR (6 bytes)
        $bw.Write([UInt16]0)        # Reserved
        $bw.Write([UInt16]1)        # Type: ICO
        $bw.Write([UInt16]1)        # Image count: 1

        # ICONDIRENTRY (16 bytes)
        $bw.Write([Byte]0)          # Width: 0 means 256px
        $bw.Write([Byte]0)          # Height: 0 means 256px
        $bw.Write([Byte]0)          # Color palette count
        $bw.Write([Byte]0)          # Reserved
        $bw.Write([UInt16]1)        # Color planes
        $bw.Write([UInt16]32)       # Bits per pixel
        $bw.Write([UInt32]$pngBytes.Length)
        $bw.Write([UInt32]22)       # Offset of PNG image data (6 + 16)

        $bw.Write($pngBytes)
    } finally {
        $bw.Dispose()
    }
} finally {
    $fs.Dispose()
}

Write-Output "Generated Windows icon: $resolvedOut ($($pngBytes.Length + 22) bytes)"
