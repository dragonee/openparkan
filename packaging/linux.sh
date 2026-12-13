#!/bin/bash
# openparkan-VERSION-linux-ARCH.AppImage in dist/, built inside an old Ubuntu so that it runs on
# every distribution since: a program wants at least the C library it was built against.
#
#   docker run --rm -v "$PWD:/src" ubuntu:22.04 /src/packaging/linux.sh VERSION
set -euo pipefail
version=$1
root=$(cd "$(dirname "$0")/.." && pwd)
arch=$(uname -m)

export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -qq -y build-essential ca-certificates curl desktop-file-utils file libasound2-dev pkg-config python3 > /dev/null
curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
. "$HOME/.cargo/env"

# The tool that packs an AppImage, and the runtime it puts in front, which needs no FUSE library.
case $arch in
  x86_64)
    tool=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
    runtime=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
  aarch64)
    tool=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
    runtime=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
esac
work=$(mktemp -d)
fetch() { curl -sSfL "https://github.com/AppImage/$1" -o "$work/$2"; echo "$3  $work/$2" | sha256sum -c -; }
fetch "appimagetool/releases/download/1.9.1/appimagetool-$arch.AppImage" appimagetool "$tool"
fetch "type2-runtime/releases/download/20251108/runtime-$arch" runtime "$runtime"
chmod +x "$work/appimagetool"

# Not the working copy's target/, which may be another system's.
export CARGO_TARGET_DIR=$work/target
export OPENPARKAN_VERSION=$version
cargo build --release --locked -p parkan --manifest-path "$root/engine/Cargo.toml"

app=$work/openparkan.AppDir
# Not stripped: without the names of its functions a crash's backtrace in the player's log is a
# list of unknowns. They are 0.7 MB of the file.
install -D "$work/target/release/parkan" "$app/usr/bin/openparkan"
install -D -m644 "$root/packaging/openparkan.desktop" "$app/openparkan.desktop"
install -D -m644 "$root/packaging/icon.png" "$app/openparkan.png"
install -D -m644 "$root/LICENSE" "$app/usr/share/doc/openparkan/LICENSE"
python3 "$root/packaging/licenses.py" "$app/usr/share/doc/openparkan/THIRD-PARTY.txt"
ln -s usr/bin/openparkan "$app/AppRun"

mkdir -p "$root/dist"
ARCH=$arch "$work/appimagetool" --appimage-extract-and-run --no-appstream \
  --runtime-file "$work/runtime" "$app" "$root/dist/openparkan-$version-linux-$arch.AppImage"
