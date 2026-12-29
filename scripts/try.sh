#!/bin/sh
# Checks an installed Fenvyr with real work: scripts/try.sh FOLDER_OF_THE_PROGRAMS
# Needs cargo and a model for code. Works on a copy of the example.
set -eu
app="$1"
engine="$app/fenvyr-engine"
if [ -f "$engine.exe" ]; then engine="$engine.exe"; fi
here=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
cp -R "$here/examples/lantern" "$here/examples/api" "$tmp/"
