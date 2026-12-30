# Builds fenvyr.exe and fenvyr-engine.exe into .\dist
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
function Find-Tool([string]$name, [string[]]$places, [string]$help) {
    $c = Get-Command $name -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($c) { return $c.Source }
    foreach ($p in $places) {
        $f = Get-Item $p -ErrorAction SilentlyContinue | Select-Object -Last 1
        if ($f) { return $f.FullName }
    }
    throw "$name was not found. $help"
}
$cargo = Find-Tool 'cargo.exe' @("$HOME\.cargo\bin\cargo.exe") 'Install Rust from https://rustup.rs'
$go = Find-Tool 'go.exe' @("$HOME\sdk\go*\bin\go.exe", 'C:\Program Files\Go\bin\go.exe') 'Install Go from https://go.dev/dl'
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null

Push-Location (Join-Path $root 'engine')
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
# Keeps your user name, which is part of folder names, out of the program.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$HOME=~"
try {
    & $cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'The Rust build failed.' }
    Copy-Item 'target\release\fenvyr-engine.exe' $dist -Force
} finally { $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags; Pop-Location }

Push-Location (Join-Path $root 'ui')
try {
    & $go build -trimpath -ldflags '-s -w' -o (Join-Path $dist 'fenvyr.exe') .
    if ($LASTEXITCODE -ne 0) { throw 'The Go build failed.' }
} finally { Pop-Location }
New-Item -ItemType Directory -Force (Join-Path $dist 'docs') | Out-Null
$python = Get-Command python, python3 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($python) { & $python.Source (Join-Path $root 'release\manuals.py') --pack (Join-Path $dist 'docs\manuals.pack') }
else { Write-Warning 'Python was not found, so the language manuals are left out.' }
Write-Host "Built into $dist"
