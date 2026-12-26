#!/bin/sh
# One-time check with the released IngUn Explorer and IngUn Compress.
set -x
pip install -q pillow --break-system-packages
out=$1
app=com.erkawit.ingunbrowser
mkdir -p "$out" /tmp/www
curl -sLo /tmp/explorer.apk https://github.com/erkawit/ingun-explorer/releases/download/v1.4.0/IngUn-Explorer.apk
curl -sLo /tmp/compress.apk https://raw.githubusercontent.com/erkawit/ingun-compress/website/website/download/1.1.0/IngUn-Compress.apk
echo "hello from the browser" > /tmp/www/hello.txt
(cd /tmp/www && zip -q photos.zip hello.txt && python3 -m http.server 8123 >/dev/null 2>&1 &)
adb install -r "$2"; adb install /tmp/explorer.apk; adb install /tmp/compress.apk
adb shell appops set com.ingun.explorer MANAGE_EXTERNAL_STORAGE allow
tap() {
  adb shell uiautomator dump /sdcard/w.xml >/dev/null
  place=$(adb shell cat /sdcard/w.xml | tr '>' '\n' | grep -iE "$1" | head -1 | sed 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\].*/\1 \2/')
  echo "tap $1: $place"
  adb shell input tap $(echo "$place" | awk '{print $1 + 20, $2 + 20}'); sleep 3
}
shot() {
  adb exec-out screencap -p > "$out/$1.png"
  adb shell uiautomator dump /sdcard/w.xml >/dev/null; echo "SCREEN $1:"; adb shell cat /sdcard/w.xml | grep -oE '(package|text|content-desc)="[^"]+"' | sort -u | tr '\n' ' '
  python3 ../desktop/tests/show.py "$out/$1.png"
}
adb shell am start -W -n $app/.BrowserActivity; sleep 5
tap 'text="do not keep them"'
adb shell am start -W -a android.intent.action.VIEW -d http://10.0.2.2:8123/photos.zip $app; sleep 8
tap 'content-desc="(menu|more)"'; tap 'text="downloads"'; shot real-list
tap 'content-desc="more"'; shot real-tasks
tap 'text="unpack with'; sleep 10; shot real-compress
adb shell am start -n $app/.BrowserActivity; sleep 3
tap 'content-desc="more"'; tap 'text="show the download'; sleep 10; shot real-explorer
adb shell dumpsys activity activities | grep -i "ingun" | head -20
adb logcat -d | grep -iE "ingun.*(denial|exception)|SecurityException" | head -20
adb uninstall com.ingun.explorer; adb uninstall com.ingun.compress
exit 0
