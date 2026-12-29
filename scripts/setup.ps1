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

$zip = Join-Path $base 'llama.zip'
if (-not (Test-Path (Join-Path $runtime 'llama-server.exe'))) {
    Get-Checked 'https://github.com/ggml-org/llama.cpp/releases/download/b13751/llama-b13751-bin-win-vulkan-x64.zip' $zip 'f34d777f0580c6553a7d36689059e48eca683378660fa3c3f533f607824ce004'
    Expand-Archive $zip $runtime -Force
    Remove-Item $zip
}
if ($Small) {
    Get-Checked 'https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-0.5b-instruct-q4_k_m.gguf' (Join-Path $models 'qwen2.5-coder-0.5b-instruct-q4_k_m.gguf') '1d9614638d18024d0fbb36575a15f1302a3adf044df10345688ec4f6e1c4ff32'
} else {
    Get-Checked 'https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf' (Join-Path $models 'qwen2.5-coder-1.5b-instruct-q4_k_m.gguf') 'cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046'
}
