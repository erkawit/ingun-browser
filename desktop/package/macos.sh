#!/bin/sh
# Wraps a built binary in an app bundle: macos.sh <binary> <output folder>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../Cargo.toml" | head -1)
app="$2/IngUn Browser.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
sed "s/@VERSION@/$version/" "$here/Info.plist" > "$app/Contents/Info.plist"
cp "$1" "$app/Contents/MacOS/ingun-browser"
cp "$here/../../assets/icon.icns" "$app/Contents/Resources/icon.icns"
# An ad-hoc signature is enough to run on Apple silicon. Gatekeeper still asks users to confirm the first launch.
codesign --force --sign - "$app"
echo "$app"
