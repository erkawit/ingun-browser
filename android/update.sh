#!/bin/sh
# Updates the installed app for real on the connected device, and removes a copy that is there.
set -eu
app=com.erkawit.ingunbrowser
debug=app/build/outputs/apk/debug/app-debug.apk
# Built one after the other, so that both are signed with the same key. Android refuses the update otherwise.
newer=$(mktemp)
./gradlew --console=plain -q -Pnewer assembleDebug
cp $debug "$newer"
./gradlew --console=plain -q assembleDebug assembleDebugAndroidTest
adb uninstall $app > /dev/null || true
adb install $debug
adb install -r app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
adb push "$newer" /data/local/tmp/newer.apk
rm "$newer"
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
