#!/bin/sh
# Installs Fenvyr on Linux or macOS:
#   curl -fsSL https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.sh | sh
# Options go after "sh -s --": --small, --create (see scripts/setup.sh), --no-models.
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
            --small|--create) set -- "$@" "$a" ;;
            *) fail "unknown option: $a. Use --small, --create or --no-models." ;;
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

