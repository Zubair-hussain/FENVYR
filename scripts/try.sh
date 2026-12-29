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
"$engine" --root "$tmp/lantern" fix --all || fail "the error was not fixed"
(cd "$tmp/lantern" && cargo run --quiet) | grep "The lantern is lit: true" || fail "the fixed program does not work"
"$engine" --root "$tmp/api" sightaud > "$tmp/audit.txt"
grep -qi 'critical\|high' "$tmp/audit.txt" || fail "the audit found nothing"
echo "The model answers:"
"$engine" --root "$tmp/lantern" ask "What does the light function do?" > "$tmp/answer.txt" || fail "the model did not answer"
cat "$tmp/answer.txt"
[ "$(wc -c < "$tmp/answer.txt")" -gt 40 ] || fail "the answer is too short"
echo "Everything works."
