#!/bin/sh
# Starts the release APK on the connected device, takes screenshots and fails if the app crashed.
set -eu
out=$1
apk=$2
mkdir -p "$out"
app=com.erkawit.ingunbrowser
shot() { sleep "${2:-3}"; adb exec-out screencap -p > "$out/$1.png"; }
adb install -r "$apk"
adb logcat -c
adb shell am start -W -n $app/.BrowserActivity
shot first-question 5
# The question about keeping passwords stays until it is answered.
# A slow emulator may need a while, or show a message of its own in front of the app at first.
for try in 1 2 3 4 5 6 7 8 9 10; do
  adb shell uiautomator dump /sdcard/window.xml
  place=$(adb shell cat /sdcard/window.xml | tr '>' '\n' | grep -i 'text="do not keep them"' | sed 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\].*/\1 \2/' || true)
  test -z "$place" || break
  # The system may say that its own launcher does not answer. That message covers the app until someone picks "Wait".
  wait=$(adb shell cat /sdcard/window.xml | tr '>' '\n' | grep 'android:id/aerr_wait' | sed 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\].*/\1 \2/' || true)
  test -z "$wait" || adb shell input tap $(echo "$wait" | awk '{print $1 + 30, $2 + 30}')
  sleep 3
done
if [ -z "$place" ]; then
  echo "the question is not there. On the screen:"
  adb shell cat /sdcard/window.xml
  adb logcat -d -b crash
  exit 1
fi
adb shell input tap $(echo "$place" | awk '{print $1 + 30, $2 + 30}')
shot home-light 2
adb shell am start -W -a android.intent.action.VIEW -d https://example.com/ $app
shot page 8
adb shell cmd uimode night yes
shot page-dark 5
adb shell am start -W -a android.intent.action.VIEW -d https://www.wikipedia.org/ $app
sleep 8
# The page itself is drawn by a separate WebView process, so both count.
adb shell dumpsys meminfo $app | grep "TOTAL PSS"
adb shell dumpsys meminfo | grep -m2 -E "$app|sandboxed_process"
adb shell cmd uimode night no
adb shell pidof $app
adb shell am force-stop $app
adb shell am start -W -n $app/.BrowserActivity
shot start-again 5
adb shell pidof $app
if adb logcat -d -b crash | grep -A30 "$app"; then
  echo "the app crashed"
  exit 1
fi
