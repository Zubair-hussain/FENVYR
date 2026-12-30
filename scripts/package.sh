#!/bin/sh
# Puts the built programs into one archive for a release: scripts/package.sh NAME
# NAME is, for example, linux-x64. The archive is written to ./release-files.
set -eu
cd "$(dirname "$0")/.."
name="fenvyr-$1" exe=''
case "$1" in windows-*) exe=.exe ;; esac
rm -rf "release-files/$name"
mkdir -p "release-files/$name/scripts" "release-files/$name/docs/licences"
cp "dist/fenvyr$exe" "dist/fenvyr-engine$exe" LICENSE THIRD_PARTY_NOTICES.md README.md "release-files/$name/"
# The manuals of the languages in one file, and their licences.
py=python3; command -v python3 >/dev/null 2>&1 || py=python
"$py" release/manuals.py --pack "release-files/$name/docs/manuals.pack"
cp docs/languages/licences/* "release-files/$name/docs/licences/"
if [ -n "$exe" ]; then
    cp scripts/setup.ps1 "release-files/$name/scripts/"
    (cd "release-files/$name" && powershell.exe -NoProfile -Command "Compress-Archive -Path * -DestinationPath '../$name.zip' -Force")
else
    cp scripts/setup.sh "release-files/$name/scripts/"
    chmod 755 "release-files/$name/fenvyr" "release-files/$name/fenvyr-engine" "release-files/$name/scripts/setup.sh"
    tar -czf "release-files/$name.tar.gz" -C "release-files/$name" .
fi
rm -rf "release-files/$name"
ls -l release-files
