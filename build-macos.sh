#!/bin/sh
# Builds the Mac version on a Mac (Xcode command line tools and Rust from rustup.rs):
#   dist/Mac/Yilbasi Agaci.app, one program for Apple Silicon and Intel Macs, and BENIOKU.txt
# GPUI compiles its Metal shaders with Apple's tools, so this cannot be built on Linux.
set -e
cd "$(dirname "$0")"
rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
export MACOSX_DEPLOYMENT_TARGET=10.15.7
cargo build --release --locked --target aarch64-apple-darwin
cargo build --release --locked --target x86_64-apple-darwin

APP="dist/Mac/Yilbasi Agaci.app"
rm -rf dist/Mac
mkdir -p "$APP/Contents/MacOS"
lipo -create -output "$APP/Contents/MacOS/yilbasi-agaci" \
    target/aarch64-apple-darwin/release/yilbasi-agaci \
    target/x86_64-apple-darwin/release/yilbasi-agaci
cp packaging/macos/Info.plist "$APP/Contents/"
cp packaging/macos/BENIOKU.txt dist/Mac/
# Ad-hoc signature: Apple Silicon runs no unsigned program. It is not a Developer ID, so the
# first start still needs "Yine de Aç" (see BENIOKU.txt).
codesign --force --deep --sign - "$APP"
echo "Hazir: dist/Mac"
