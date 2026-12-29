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
if command -v cygpath >/dev/null 2>&1; then tmp=$(cygpath -m "$tmp"); fi
trap '"$engine" --root "$tmp/lantern" untrust >/dev/null 2>&1 || true; rm -rf "$tmp"' EXIT
fail() { echo "FAILED: $*" >&2; exit 1; }

"$engine" --version
"$app/fenvyr" --version
"$engine" --root "$tmp/lantern" trust
"$engine" --root "$tmp/lantern" errors > "$tmp/errors.txt" 2>/dev/null && fail "the error was not found"
cat "$tmp/errors.txt"
grep -q '^1 error,' "$tmp/errors.txt" || fail "expected 1 error"
