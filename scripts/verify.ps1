# The checks of CI for one machine, one crate at a time. Stops at the first failure.
# Usage: scripts\verify.ps1 [web|desktop|mobile]
param(
    [ValidateSet('web', 'desktop', 'mobile')]
    [string[]]$Target = @('web', 'desktop', 'mobile')
)

$root = Split-Path -Parent $PSScriptRoot

function Invoke-Check {
    param([string]$Folder, [string]$Program, [string[]]$Arguments)

    Write-Host "`n==> ${Folder}: $Program $Arguments"
    Push-Location (Join-Path $root $Folder)
    try {
        & $Program @Arguments
        if ($LASTEXITCODE -ne 0) {
            throw "${Folder}: '$Program $Arguments' failed with exit code $LASTEXITCODE."
        }
    } finally {
        Pop-Location
    }
}

foreach ($crate in $Target) {
    # The web binary embeds the bundle, so without it the crate does not compile.
    if ($crate -eq 'web') {
        Invoke-Check web bun @('install', '--frozen-lockfile')
        Invoke-Check web bun @('run', 'typecheck')
        Invoke-Check web bun @('run', 'test')
        Invoke-Check web bun @('run', 'build')
    }
    Invoke-Check $crate cargo @('fmt', '--check')
    Invoke-Check $crate cargo @('clippy', '--locked', '-j', '1', '--all-targets', '--', '-D', 'warnings')
    Invoke-Check $crate cargo @('test', '--locked', '-j', '1')
}
Write-Host "`nAll checks passed."
