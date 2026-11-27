#!/bin/sh
# Cross-compiles the Windows x64 .exe from macOS into dist/.
# Needs: brew install rustup mingw-w64
#        rustup toolchain install stable --target x86_64-pc-windows-gnu
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
RUSTUP="$(brew --prefix rustup)/bin/rustup"
RUSTC=$("$RUSTUP" which rustc --toolchain stable) "$("$RUSTUP" which cargo --toolchain stable)" \
  build --release --target x86_64-pc-windows-gnu
mkdir -p dist
OUT="dist/Prince_of_Portugal-${VERSION}-Windows-x64.exe"
cp target/x86_64-pc-windows-gnu/release/prince_of_portugal.exe "$OUT"
echo "$OUT"
