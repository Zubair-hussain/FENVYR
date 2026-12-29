#!/bin/sh
# Puts the built programs into one archive for a release: scripts/package.sh NAME
# NAME is, for example, linux-x64. The archive is written to ./release-files.
set -eu
cd "$(dirname "$0")/.."
