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
