#!/bin/bash
# openparkan-VERSION-windows-x86_64.zip in dist/. Runs in the Git Bash of a Windows machine.
#
#   packaging/windows.sh VERSION
set -euo pipefail
version=$1
cd "$(dirname "$0")/.."

# With its own C runtime in it, which a Windows with no other games may not have.
export RUSTFLAGS="-C target-feature=+crt-static"
export OPENPARKAN_VERSION=$version
cargo build --release --locked -p parkan --target x86_64-pc-windows-msvc --manifest-path engine/Cargo.toml

rm -rf dist/openparkan
mkdir -p dist/openparkan
cp engine/target/x86_64-pc-windows-msvc/release/parkan.exe dist/openparkan/openparkan.exe
cp LICENSE dist/openparkan/LICENSE.txt
python packaging/licenses.py dist/openparkan/THIRD-PARTY.txt
(cd dist && 7z a -bd "openparkan-$version-windows-x86_64.zip" openparkan)
