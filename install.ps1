# Installs Fenvyr on Windows:
#   irm https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.ps1 | iex
# To choose options, download this file and run it with -Small, -Large, -Create (see
# scripts/setup.ps1) or -NoModels. Nothing is installed outside your user folder.
param([switch]$Small, [switch]$Large, [switch]$Create, [switch]$NoModels)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
& {
    $from = if ($env:FENVYR_DOWNLOAD) { $env:FENVYR_DOWNLOAD } else { 'https://github.com/Zubair-hussain/FENVYR/releases/latest/download' }
    $base = if ($env:FENVYR_HOME) { $env:FENVYR_HOME } else { Join-Path $HOME '.fenvyr' }
    $app = Join-Path $base 'app'
    $file = 'fenvyr-windows-x64.zip'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Fenvyr needs 64-bit Windows.' }
    New-Item -ItemType Directory -Force $base | Out-Null
    $tmp = Join-Path $base "install.$PID"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    try {
        Write-Host "Downloading $file"
        foreach ($f in $file, 'SHA256SUMS') {
            & curl.exe -fL --retry 3 -sS -o (Join-Path $tmp $f) "$from/$f"
            if ($LASTEXITCODE -ne 0) { throw "The download failed: $from/$f" }
        }
        $line = Get-Content (Join-Path $tmp 'SHA256SUMS') | Where-Object { $_ -match "^([0-9a-f]{64})\s+\*?$([regex]::Escape($file))$" } | Select-Object -First 1
        if (-not $line -or $line.Substring(0, 64) -ne (Get-FileHash (Join-Path $tmp $file) -Algorithm SHA256).Hash) { throw 'The download is damaged: its hash does not match. Nothing was installed.' }
        $new = Join-Path $tmp 'app'
        Expand-Archive (Join-Path $tmp $file) $new
        foreach ($f in 'fenvyr.exe', 'fenvyr-engine.exe') { if (-not (Test-Path (Join-Path $new $f))) { throw 'The download is not complete. Nothing was installed.' } }
        if (Test-Path $app) {
            try { Move-Item $app (Join-Path $tmp 'old') } catch { throw 'Fenvyr is running. Close it, then run this again.' }
        }
        Move-Item $new $app
    } finally { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
    Write-Host "Installed in $app"
    if (-not $env:FENVYR_NO_PATH) {
        # Read and written without expanding, so entries such as %USERPROFILE% stay as they are.
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
        $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        if (($path -split ';') -notcontains $app) {
            $key.SetValue('Path', ($path.TrimEnd(';') + ';' + $app).TrimStart(';'), 'ExpandString')
            # Setting any variable this way tells Windows that the list has changed.
            [Environment]::SetEnvironmentVariable('FENVYR_INSTALLED', $null, 'User')
            Write-Host 'Added to your PATH. Open a new terminal to use it.'
        }
        $key.Close()
    }
    if (-not $NoModels) {
        $options = @(); if ($Small) { $options += '-Small' }; if ($Large) { $options += '-Large' }; if ($Create) { $options += '-Create' }
        & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $app 'scripts\setup.ps1') @options
        if ($LASTEXITCODE -ne 0) { throw 'The models could not be set up. Run the last command again.' }
    }
    Write-Host "`nStart it with: fenvyr C:\path\to\your\project"
}
