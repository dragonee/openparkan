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
# The names of its functions, which a crash's backtrace in the player's log is made of, are in a
# file of their own on Windows, and that has every function only with the lines of the code in it
# too: those of the project's crates, the others' being most of the size.
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
cargo build --release --locked -p parkan --target x86_64-pc-windows-msvc --manifest-path engine/Cargo.toml \
  --config 'profile.release.package."*".debug=false'

rm -rf dist/openparkan
mkdir -p dist/openparkan
cp engine/target/x86_64-pc-windows-msvc/release/parkan.exe dist/openparkan/openparkan.exe
# Beside the program and by this name is where it looks for it.
cp engine/target/x86_64-pc-windows-msvc/release/parkan.pdb dist/openparkan/parkan.pdb
cp LICENSE dist/openparkan/LICENSE.txt
python packaging/licenses.py dist/openparkan/THIRD-PARTY.txt
(cd dist && 7z a -bd "openparkan-$version-windows-x86_64.zip" openparkan)
