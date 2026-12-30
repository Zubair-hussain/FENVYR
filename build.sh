#!/bin/sh
# Builds fenvyr and fenvyr-engine into ./dist
set -eu
cd "$(dirname "$0")"
mkdir -p dist
(cd engine && cargo build --release --locked)
cp engine/target/release/fenvyr-engine dist/
(cd ui && go build -trimpath -ldflags '-s -w' -o ../dist/fenvyr .)
mkdir -p dist/docs
if command -v python3 >/dev/null 2>&1; then python3 release/manuals.py --pack dist/docs/manuals.pack
else echo "Python 3 was not found, so the language manuals are left out." >&2; fi
echo "Built into $(pwd)/dist"
