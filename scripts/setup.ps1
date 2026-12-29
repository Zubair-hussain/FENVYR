# Downloads the model runner and one model, and checks both against known hashes.
# Usage: .\scripts\setup.ps1            1.5B model, 1.1 GB (recommended)
#        .\scripts\setup.ps1 -Small     0.5B model, 0.5 GB, for slow computers
#        .\scripts\setup.ps1 -Create    also pictures, videos and general chat, 5.3 GB more
param([switch]$Small, [switch]$Create)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$base = if ($env:FENVYR_HOME) { $env:FENVYR_HOME } else { Join-Path $HOME '.fenvyr' }
$runtime = Join-Path $base 'runtime'
$models = Join-Path $base 'models'
New-Item -ItemType Directory -Force $runtime, $models | Out-Null

function Get-Checked([string]$url, [string]$to, [string]$sha256) {
    if ((Test-Path $to) -and (Get-FileHash $to -Algorithm SHA256).Hash -eq $sha256) { Write-Host "Already here: $to"; return }
    Write-Host "Downloading $url"
    $part = "$to.part"
    & curl.exe -fL --retry 3 -o $part $url
    if ($LASTEXITCODE -ne 0) { throw "The download failed: $url" }
    if ((Get-FileHash $part -Algorithm SHA256).Hash -ne $sha256) { Remove-Item $part; throw "The file does not match its expected hash, so it was deleted: $url" }
    Move-Item $part $to -Force
}

