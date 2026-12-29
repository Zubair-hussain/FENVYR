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

