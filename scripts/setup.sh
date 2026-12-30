#!/bin/sh
# Downloads the model runner and one model, and checks both against known hashes.
# Usage: ./scripts/setup.sh            1.5B model, 1.1 GB (recommended)
#        ./scripts/setup.sh --small    Fenvyr Coder 0.5B, 0.4 GB, for slow computers
#        ./scripts/setup.sh --large    7B model, 4.7 GB, for 16 GB of memory or more
#        ./scripts/setup.sh --create   also pictures, videos and general chat, 5.3 GB more
set -eu
small=0 large=0 create=0
for a in "$@"; do
    case "$a" in
        --small) small=1 ;;
        --large) large=1 ;;
        --create) create=1 ;;
        *) echo "Unknown option: $a. Use --small, --large or --create." >&2; exit 2 ;;
    esac
done
base="${FENVYR_HOME:-$HOME/.fenvyr}"
models="$base/models"
mkdir -p "$base/runtime" "$models"

fail() { echo "Error: $*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }
has curl || fail "curl is needed. Install it with your package manager."

hash_of() { if has sha256sum; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1; }
get() { # address, file, hash
    if [ -f "$2" ] && [ "$(hash_of "$2")" = "$3" ]; then echo "Already here: $2"; return; fi
    echo "Downloading $1"
    curl -fL --retry 3 -o "$2.part" "$1" || fail "the download failed: $1"
    if [ "$(hash_of "$2.part")" != "$3" ]; then rm -f "$2.part"; fail "the file does not match its expected hash, so it was deleted: $1"; fi
    mv -f "$2.part" "$2"
}

# Unpacks an archive and puts the folder that holds the program in place.
unpack() { # archive, program, folder
    tmp="$base/unpack.$$"
    rm -rf "$tmp"; mkdir -p "$tmp" "$3"
    case "$1" in
        *.zip) if has unzip; then unzip -q "$1" -d "$tmp"; elif [ "$(uname -s)" = Darwin ]; then tar -xf "$1" -C "$tmp"; else rm -rf "$tmp"; fail "unzip is needed. Install it with your package manager."; fi ;;
        *) tar -xzf "$1" -C "$tmp" ;;
    esac
    found=$(find "$tmp" -name "$2" | head -n 1)
    [ -n "$found" ] || { rm -rf "$tmp"; fail "$2 is not in $1"; }
    cp -R "$(dirname "$found")/." "$3/"
    chmod +x "$3/$2"
    rm -rf "$tmp" "$1"
}

vulkan() { { has ldconfig && ldconfig -p; /sbin/ldconfig -p; } 2>/dev/null | grep -q 'libvulkan\.so\.1'; }

runner='' run_hash='' draw='' draw_hash=''
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64)
        runner=macos-arm64 run_hash=2a02258c145384f428207ac4b315861250a4b798a005188d2a7f48309a881b41
        draw=Darwin-macOS-26.7.3-arm64 draw_hash=102e391f5a3cebfba1c31aa78d00bf3f26a6f5fcb013e5100797234af396a904 ;;
    Darwin-x86_64) ;;
    Linux-x86_64)
        if vulkan; then
            runner=ubuntu-vulkan-x64 run_hash=a503a4882ad27bff381b087f2a724fb8979d8e25a5366f31b9af992a1b564ee6
            draw=Linux-Ubuntu-24.04-x86_64-vulkan draw_hash=62a5d3f3913ec80cda499c2d2bd52e6d2e49eff6aa021dfbb2a5aa2bb8193d61
        else
            echo "No Vulkan driver was found, so the processor will be used."
            runner=ubuntu-x64 run_hash=f740b64cefd0de80e83fb9075fad7be447b48fa2e68417ea1158219d8cb97f2c
            draw=Linux-Ubuntu-24.04-x86_64 draw_hash=d4ea6a1a1e3d98ae55efb136ea62c1e86406547896766fc14dd75cc75e9393dd
        fi ;;
    Linux-aarch64|Linux-arm64)
        if vulkan; then runner=ubuntu-vulkan-arm64 run_hash=c2e14056d197001d32c8523199348dbbb74e6d348bb3ec632d11093399eaa4e8
        else runner=ubuntu-arm64 run_hash=3faec8796c792c4bdc9f84259646ea86b5f396c030b83ddc1d9cd51bb0308586; fi ;;
    *) fail "there is no ready-made model runner for $(uname -s) $(uname -m). On Windows, use scripts/setup.ps1." ;;
esac

if [ -x "$base/runtime/llama-server" ]; then echo "Already here: $base/runtime/llama-server"
elif [ -n "$runner" ]; then
    get "https://github.com/ggml-org/llama.cpp/releases/download/b13751/llama-b13751-bin-$runner.tar.gz" "$base/llama.tar.gz" "$run_hash"
    unpack "$base/llama.tar.gz" llama-server "$base/runtime"
elif has llama-server; then echo "Using $(command -v llama-server)"
else fail "llama.cpp has no ready-made program for Macs with an Intel chip. Run 'brew install llama.cpp', then this script again."; fi
if [ -x "$base/runtime/llama-server" ] && ! "$base/runtime/llama-server" --version >/dev/null 2>&1; then
    "$base/runtime/llama-server" --version >&2 || true
    fail "the model runner does not start on this system (reason above). It is built for Ubuntu 22.04 or newer. Build llama.cpp yourself and put llama-server on your PATH, then delete $base/runtime."
fi

hub=https://huggingface.co
if [ "$small" = 1 ]; then
    get "$hub/zubairH123/fenvyr-coder-0.5b/resolve/main/fenvyr-coder-0.5b-q4_k_m.gguf" "$models/fenvyr-coder-0.5b-q4_k_m.gguf" 63144688b33f7ee9d3e068ee18e565bffaac07e3503c31616919da91b479b816
elif [ "$large" = 1 ]; then
    get "$hub/Qwen/Qwen2.5-Coder-7B-Instruct-GGUF/resolve/main/qwen2.5-coder-7b-instruct-q4_k_m.gguf" "$models/qwen2.5-coder-7b-instruct-q4_k_m.gguf" 509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c
else
    get "$hub/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf" "$models/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf" cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046
fi

if [ "$create" = 1 ]; then
    if [ -x "$base/runtime-image/sd-cli" ] || { [ -z "$draw" ] && has sd-cli; }; then echo "Already here: sd-cli"
    elif [ -n "$draw" ]; then
        get "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1352-400a530/sd-master-400a530-bin-$draw.zip" "$base/sd.zip" "$draw_hash"
        unpack "$base/sd.zip" sd-cli "$base/runtime-image"
    else fail "stable-diffusion.cpp has no ready-made program for this computer. Build it from https://github.com/leejet/stable-diffusion.cpp, put sd-cli on your PATH and run this script again."; fi
    mkdir -p "$models/image"
    get "$hub/unsloth/FLUX.2-klein-4B-GGUF/resolve/main/flux-2-klein-4b-Q4_K_M.gguf" "$models/image/flux-2-klein-4b-Q4_K_M.gguf" 0b25d143c8469b342bc5af3bce92b783bf6b0636d285f7b2f75e38af63af9a15
    get "$hub/black-forest-labs/FLUX.2-klein-4B/resolve/main/vae/diffusion_pytorch_model.safetensors" "$models/image/flux2-vae.safetensors" ca70d2202afe6415bdbcb8793ba8cd99fd159cfe6192381504d6c4d3036e0f04
    get "$hub/Qwen/Qwen3-4B-GGUF/resolve/main/Qwen3-4B-Q4_K_M.gguf" "$models/qwen3-4b-q4_k_m.gguf" 7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5
    has ffmpeg || echo "Videos and 4K pictures also need ffmpeg, which was not found. Install it with your package manager (on a Mac: brew install ffmpeg)."
fi
echo
echo "Ready. From now on Fenvyr works without the internet."
