#!/bin/sh
# Updates the installed app for real on the connected device: sh update.sh <app.apk> <test.apk> <newer app.apk>
# The three files are signed with the same key.
set -eu
app=com.erkawit.ingunbrowser
adb install -r "$1"
adb install -r "$2"
adb push "$3" /data/local/tmp/newer.apk
adb shell chmod 644 /data/local/tmp/newer.apk
# Stands for the person who allows this in the settings of Android.
adb shell appops set $app REQUEST_INSTALL_PACKAGES allow
# The test ends together with the app that it replaces, so its own result says nothing.
adb shell am instrument -w -e update /data/local/tmp/newer.apk -e class $app.UpdateTest#installsTheNewVersion $app.test/androidx.test.runner.AndroidJUnitRunner || true
for try in 1 2 3 4 5 6 7 8 9 10; do
  version=$(adb shell dumpsys package $app | grep -m1 versionName= | tr -d ' \r')
  test "$version" != versionName=99.0.0 || break
  sleep 3
done
echo "installed: $version"
if [ "$version" != versionName=99.0.0 ]; then
  adb logcat -d -s IngUn PackageInstaller PackageManager AndroidRuntime | tail -60
  exit 1
fi
adb shell am start -W -n $app/.BrowserActivity
sleep 5
adb shell pidof $app
