#!/bin/sh
# Builds the Linux version in Docker (nothing to install on this computer but Docker):
#   dist/Linux/yilbasi-agaci, the launcher and BENIOKU.txt
# The image is Ubuntu 22.04, so the program runs on 22.04 and newer desktops.
set -e
cd "$(dirname "$0")"
IMAGE=yilbasi-agaci-build
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/yilbasi-agaci/cargo"
mkdir -p "$CACHE"
docker build -q -t "$IMAGE" -f Dockerfile.build . >/dev/null
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp \
    -v "$(pwd):/src" -v "$CACHE:/opt/cargo/registry" -w /src \
    "$IMAGE" cargo build --release --locked

rm -rf dist/Linux
mkdir -p dist/Linux
cp target/release/yilbasi-agaci "packaging/linux/Yilbasi Agaci.desktop" packaging/linux/BENIOKU.txt dist/Linux/
chmod +x dist/Linux/yilbasi-agaci "dist/Linux/Yilbasi Agaci.desktop"
echo "Hazir: dist/Linux"
