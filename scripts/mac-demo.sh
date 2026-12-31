#!/bin/sh
# What the Mac recording shows: a real session in Terminal. Used by .github/workflows/mac-recording.yml
# Usage: mac-demo.sh FOLDER_FOR_THE_RESULT
out="$1"
export PATH="$HOME/.local/bin:$PATH" FENVYR_GPU_LAYERS=0 FENVYR_PORT=8765
# The runner cannot start programs of the project unless Rust is on the PATH.
# shellcheck source=/dev/null
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
say() { printf '\n\033[1;32m$\033[0m \033[1m%s\033[0m\n' "$*"; sleep 1; }
run() { say "$*"; "$@"; code=$?; sleep "${pause:-3}"; return $code; }
printf '\033[8;38;118t\033[2J\033[H'; sleep 2
run sw_vers
run uname -m
run fenvyr --version
cd "$HOME/demo/lantern" || exit 1
fenvyr-engine trust >/dev/null 2>&1
pause=5 run fenvyr errors
pause=6 run fenvyr fix --all; fixed=$?
pause=4 run cargo run --quiet
cd "$HOME/demo/api" || exit 1
say "fenvyr sightaud"; fenvyr sightaud > "$out/audit.txt"; head -14 "$out/audit.txt"; sleep 5
cd "$HOME/demo/lantern" || exit 1
say "fenvyr app"; fenvyr app . & window=$!
sleep 18; kill "$window" 2>/dev/null
echo "$fixed" > "$out/done"
