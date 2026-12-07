#!/bin/sh
# Zips whatever dist/ holds (built by build-linux.sh, build-macos.sh, build-windows.cmd or the
# GitHub workflow) into release/: one zip per system and YilbasiAgaci.zip with all of them.
# zip keeps the executable bits the Mac app and the Linux program need.
set -e
cd "$(dirname "$0")"
cp packaging/BENIOKU.txt dist/
mkdir -p release
rm -f release/YilbasiAgaci*.zip
cd dist
for os in Windows Mac Linux; do
    [ -d "$os" ] && zip -qry "../release/YilbasiAgaci-$os.zip" "$os"
done
zip -qry ../release/YilbasiAgaci.zip .
cd ..
ls -la release
