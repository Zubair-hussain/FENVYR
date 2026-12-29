#!/bin/sh
# Builds fenvyr and fenvyr-engine into ./dist
set -eu
cd "$(dirname "$0")"
mkdir -p dist
(cd engine && cargo build --release --locked)
cp engine/target/release/fenvyr-engine dist/
(cd ui && go build -trimpath -ldflags '-s -w' -o ../dist/fenvyr .)
echo "Built into $(pwd)/dist"
