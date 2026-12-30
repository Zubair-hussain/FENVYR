# Downloads the model runner and one model, and checks both against known hashes.
# Usage: .\scripts\setup.ps1            1.5B model, 1.1 GB (recommended)
#        .\scripts\setup.ps1 -Small     Fenvyr Coder 0.5B, 0.4 GB, for slow computers
#        .\scripts\setup.ps1 -Large     7B model, 4.7 GB, for 16 GB of memory or more
#        .\scripts\setup.ps1 -Create    also pictures, videos and general chat, 5.3 GB more
param([switch]$Small, [switch]$Large, [switch]$Create)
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
    Get-Checked 'https://huggingface.co/zubairH123/fenvyr-coder-0.5b/resolve/main/fenvyr-coder-0.5b-q4_k_m.gguf' (Join-Path $models 'fenvyr-coder-0.5b-q4_k_m.gguf') '63144688b33f7ee9d3e068ee18e565bffaac07e3503c31616919da91b479b816'
} elseif ($Large) {
    Get-Checked 'https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF/resolve/main/qwen2.5-coder-7b-instruct-q4_k_m.gguf' (Join-Path $models 'qwen2.5-coder-7b-instruct-q4_k_m.gguf') '509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c'
} else {
    Get-Checked 'https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf' (Join-Path $models 'qwen2.5-coder-1.5b-instruct-q4_k_m.gguf') 'cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046'
}
if ($Create) {
    $draw = Join-Path $base 'runtime-image'
    $pictures = Join-Path $models 'image'
    New-Item -ItemType Directory -Force $draw, $pictures | Out-Null
    if (-not (Test-Path (Join-Path $draw 'sd-cli.exe'))) {
        $zip = Join-Path $base 'sd.zip'
        Get-Checked 'https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1352-400a530/sd-master-400a530-bin-win-vulkan-x64.zip' $zip '8deed846e8ca3d3aff009f64bbde37b23719b9484e8fd091382640bfecce694a'
        Expand-Archive $zip $draw -Force
        Remove-Item $zip
    }
    Get-Checked 'https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF/resolve/main/flux-2-klein-4b-Q4_K_M.gguf' (Join-Path $pictures 'flux-2-klein-4b-Q4_K_M.gguf') '0b25d143c8469b342bc5af3bce92b783bf6b0636d285f7b2f75e38af63af9a15'
    Get-Checked 'https://huggingface.co/black-forest-labs/FLUX.2-klein-4B/resolve/main/vae/diffusion_pytorch_model.safetensors' (Join-Path $pictures 'flux2-vae.safetensors') 'ca70d2202afe6415bdbcb8793ba8cd99fd159cfe6192381504d6c4d3036e0f04'
    Get-Checked 'https://huggingface.co/Qwen/Qwen3-4B-GGUF/resolve/main/Qwen3-4B-Q4_K_M.gguf' (Join-Path $models 'qwen3-4b-q4_k_m.gguf') '7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5'
    if (-not (Get-Command ffmpeg -ErrorAction SilentlyContinue)) { Write-Warning 'Videos and 4K pictures also need ffmpeg, which was not found. Get it from https://ffmpeg.org' }
}
Write-Host "`nReady. From now on Fenvyr works without the internet."
