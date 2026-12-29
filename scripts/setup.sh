#!/bin/sh
# Downloads the model runner and one model, and checks both against known hashes.
# Usage: ./scripts/setup.sh            1.5B model, 1.1 GB (recommended)
#        ./scripts/setup.sh --small    0.5B model, 0.5 GB, for slow computers
#        ./scripts/setup.sh --create   also pictures, videos and general chat, 5.3 GB more
set -eu
small=0 create=0
for a in "$@"; do
    case "$a" in
        --small) small=1 ;;
        --create) create=1 ;;
        *) echo "Unknown option: $a. Use --small or --create." >&2; exit 2 ;;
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

