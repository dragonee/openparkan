#!/bin/bash
# openparkan-VERSION-macos.zip in dist/: openparkan.app, for Apple silicon and Intel both.
#
#   packaging/macos.sh VERSION
#
# TARGETS names the architectures to build for, where not every one is installed.
set -euo pipefail
version=$1
root=$(cd "$(dirname "$0")/.." && pwd)
read -ra targets <<< "${TARGETS:-aarch64-apple-darwin x86_64-apple-darwin}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

export MACOSX_DEPLOYMENT_TARGET=11.0
export OPENPARKAN_VERSION=$version
built=()
for target in "${targets[@]}"; do
  cargo build --release --locked -p parkan --target "$target" --manifest-path "$root/engine/Cargo.toml"
  built+=("$root/engine/target/$target/release/parkan")
done

app=$work/openparkan.app/Contents
mkdir -p "$app/MacOS" "$app/Resources"
# Not stripped: the names of its functions are what a crash's backtrace in the player's log is
# made of, and without them it names wrong ones. They are 0.7 MB of the zip.
lipo -create "${built[@]}" -output "$app/MacOS/openparkan"
cp "$root/LICENSE" "$app/Resources/"
python3 "$root/packaging/licenses.py" "$app/Resources/THIRD-PARTY.txt"

mkdir "$work/openparkan.iconset"
for size in 16 32 128 256 512; do
  for scale in 1 2; do
    name=icon_${size}x$size$([ $scale = 2 ] && echo @2x || true).png
    sips -z $((size * scale)) $((size * scale)) "$root/packaging/icon.png" --out "$work/openparkan.iconset/$name" > /dev/null
  done
done
iconutil -c icns "$work/openparkan.iconset" -o "$app/Resources/openparkan.icns"

# The system takes numbers alone for a version: 0.1.0-alpha.1 is its 0.1.0.
cat > "$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>openparkan</string>
  <key>CFBundleIconFile</key><string>openparkan</string>
  <key>CFBundleIdentifier</key><string>io.github.dragonee.openparkan</string>
  <key>CFBundleName</key><string>openparkan</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${version%%-*}</string>
  <key>CFBundleVersion</key><string>${version%%-*}</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.games</string>
  <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Signed by nobody: Apple silicon runs nothing unsigned, and a name on it takes an Apple
# developer account. The player lets it through once, as the release notes say.
codesign --force --sign - "$work/openparkan.app"
mkdir -p "$root/dist"
ditto -c -k --keepParent "$work/openparkan.app" "$root/dist/openparkan-$version-macos.zip"
