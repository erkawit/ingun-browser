#!/bin/sh
# Wraps the installer's window around a finished app: macos-installer.sh <ingun-setup> <IngUn Browser.app> <output folder>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
app="$3/Install IngUn Browser.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$2/Contents/Info.plist" "$app/Contents/Info.plist"
for change in "Set :CFBundleName Install IngUn Browser" "Set :CFBundleDisplayName Install IngUn Browser" "Set :CFBundleExecutable ingun-setup" \
  "Set :CFBundleIdentifier com.erkawit.ingunbrowser.setup" "Delete :CFBundleURLTypes" "Delete :CFBundleDocumentTypes" \
  "Delete :NSCameraUsageDescription" "Delete :NSMicrophoneUsageDescription" "Delete :NSLocationWhenInUseUsageDescription"; do
  /usr/libexec/PlistBuddy -c "$change" "$app/Contents/Info.plist"
done
cp "$1" "$app/Contents/MacOS/ingun-setup"
cp "$here/../../assets/icon.icns" "$app/Contents/Resources/icon.icns"
ditto "$2" "$app/Contents/Resources/IngUn Browser.app"
codesign --force --sign - "$app"
