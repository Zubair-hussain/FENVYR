#!/bin/sh
# Puts the built programs into one archive for a release: scripts/package.sh NAME
# NAME is, for example, linux-x64. The archive is written to ./release-files.
set -eu
cd "$(dirname "$0")/.."
name="fenvyr-$1" exe=''
case "$1" in windows-*) exe=.exe ;; esac
rm -rf "release-files/$name"
mkdir -p "release-files/$name/scripts"
cp "dist/fenvyr$exe" "dist/fenvyr-engine$exe" LICENSE THIRD_PARTY_NOTICES.md README.md "release-files/$name/"
