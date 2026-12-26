#!/bin/sh
# One-time check with the real IngUn Antivirus, built from its own repository. Runs after smoke.sh.
set -eu
out=$1
app=com.erkawit.ingunbrowser
mkdir -p /tmp/www2
printf '%s' 'X5O!P%@AP[4\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*' > /tmp/www2/sample.com
echo hello > /tmp/www2/letter.bin
(cd /tmp/www2 && exec python3 -m http.server 8124 >/dev/null 2>&1) &
adb install -r "$2"
adb shell am force-stop $app
adb logcat -c
adb shell am start -W -n $app/.BrowserActivity
sleep 8
adb shell am start -W -a android.intent.action.VIEW -d https://www.threat.ingun.example/ $app
sleep 5
adb exec-out screencap -p > "$out/antivirus-site.png"
adb shell uiautomator dump /sdcard/w.xml > /dev/null
adb shell cat /sdcard/w.xml | grep -q "reported for taking money" || { echo "the site was not stopped"; adb logcat -d -s IngUn; exit 1; }
adb shell am start -W -a android.intent.action.VIEW -d http://10.0.2.2:8124/letter.bin $app
sleep 6
adb shell am start -W -a android.intent.action.VIEW -d http://10.0.2.2:8124/sample.com $app
sleep 6
adb exec-out screencap -p > "$out/antivirus-download.png"
adb logcat -d -s IngUn
adb shell ls /sdcard/Download
adb logcat -d -s IngUn | grep -q "deleted a threat" || { echo "the threat was not found"; exit 1; }
adb shell ls /sdcard/Download | grep -q letter
! adb shell ls /sdcard/Download | grep -q sample
echo "ok: the browser works with the real IngUn Antivirus"
