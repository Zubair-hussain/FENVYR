#!/bin/sh
# Installs Fenvyr on Linux or macOS:
#   curl -fsSL https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.sh | sh
# Options go after "sh -s --": --small, --large, --create (see scripts/setup.sh), --no-models.
# Nothing is installed outside your home folder, and no password is asked for.
set -eu
main() {
    from="${FENVYR_DOWNLOAD:-https://github.com/Zubair-hussain/FENVYR/releases/latest/download}"
    base="${FENVYR_HOME:-$HOME/.fenvyr}"
    bin="${FENVYR_BIN:-$HOME/.local/bin}"
    fail() { echo "Error: $*" >&2; exit 1; }
    has() { command -v "$1" >/dev/null 2>&1; }
    models=1
    for a in "$@"; do
        shift
        case "$a" in
            --no-models) models=0 ;;
            --small|--large|--create) set -- "$@" "$a" ;;
            *) fail "unknown option: $a. Use --small, --large, --create or --no-models." ;;
        esac
    done
    has curl || fail "curl is needed. Install it with your package manager."
    case "$(uname -s)" in
        Linux) os=linux ;;
        Darwin) os=macos ;;
        *) fail "this script is for Linux and macOS. On Windows, use install.ps1." ;;
    esac
    case "$(uname -m)" in
        x86_64|amd64) arch=x64 ;;
        arm64|aarch64) arch=arm64 ;;
        *) fail "there is no ready-made program for $(uname -m). Build it with ./build.sh." ;;
    esac

    file="fenvyr-$os-$arch.tar.gz"
    mkdir -p "$base" "$bin"
    tmp=$(mktemp -d "$base/install.XXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    echo "Downloading $file"
    curl -fL --retry 3 -o "$tmp/$file" "$from/$file" || fail "the download failed: $from/$file"
    curl -fsSL --retry 3 -o "$tmp/sums" "$from/SHA256SUMS" || fail "the download failed: $from/SHA256SUMS"
    want=$(grep " $file\$" "$tmp/sums" | cut -d ' ' -f 1)
    got=$(if has sha256sum; then sha256sum "$tmp/$file"; else shasum -a 256 "$tmp/$file"; fi | cut -d ' ' -f 1)
    if [ -z "$want" ] || [ "$want" != "$got" ]; then fail "the download is damaged: its hash does not match. Nothing was installed."; fi

    mkdir "$tmp/app"
    tar -xzf "$tmp/$file" -C "$tmp/app"
    [ -f "$tmp/app/fenvyr" ] && [ -f "$tmp/app/fenvyr-engine" ] || fail "the download is not complete. Nothing was installed."
    rm -rf "$base/app.old"
    if [ -d "$base/app" ]; then mv "$base/app" "$base/app.old"; fi
    mv "$tmp/app" "$base/app"
    rm -rf "$base/app.old"
    ln -sf "$base/app/fenvyr" "$bin/fenvyr"
    ln -sf "$base/app/fenvyr-engine" "$bin/fenvyr-engine"
    echo "Installed in $base/app"
    if [ "$models" = 1 ]; then sh "$base/app/scripts/setup.sh" "$@"; fi

    echo
    case ":$PATH:" in
        *":$bin:"*) ;;
        *) echo "Add this line to your ~/.profile or ~/.zshrc, then open a new terminal:"
           echo "  export PATH=\"$bin:\$PATH\"" ;;
    esac
    echo "Start it with: fenvyr path/to/your/project"
}
main "$@"
