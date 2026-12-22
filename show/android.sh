#!/usr/bin/env bash
set -uo pipefail
pkg=us.dasmat.losos.companion; out="$PWD/show"; work="$(mktemp -d)"
mkdir -p "$work/files/Documents"; echo "Trip plans" > "$work/files/Documents/plans.md"; echo "tea, bread" > "$work/files/list.txt"
(cd admin-ui/app && exec bun tests/app-box.ts 8765 "$work/files" sync-on "" open-folder) > "$out/box.log" 2>&1 &
adb install -r "$(find admin-ui/app/src-tauri/gen/android -name '*.apk' | head -1)"
adb shell pm grant $pkg android.permission.POST_NOTIFICATIONS
echo '[{"url":"http://10.0.2.2:8765","pin":null}]' > boxes.json
adb push boxes.json /data/local/tmp/; adb shell run-as $pkg cp /data/local/tmp/boxes.json /data/user/0/$pkg/boxes.json
sleep 25; adb logcat -c
adb shell am start -W -n $pkg/.MainActivity; sleep 15
adb shell dumpsys activity activities | grep -E "ResumedActivity|mFinishing" | head
adb logcat -b crash -d | tail -60
adb logcat -d | grep -E "RustStdout|panick|FATAL|tombstone|libc    " | tail -30
adb shell pidof $pkg || { adb shell am start -W -n $pkg/.MainActivity; sleep 12; }
adb exec-out screencap -p > "$out/android-0.png"
for i in 1 2 3; do adb shell uiautomator dump /sdcard/ui.xml; adb shell grep -q 10.0.2.2 /sdcard/ui.xml && break; sleep 4; done; adb pull /sdcard/ui.xml "$out/"
at=$(python3 - "$out/ui.xml" <<'P'
import re,sys
t=open(sys.argv[1]).read()
for n in re.findall(r'<node[^>]*>',t):
    if '10.0.2.2' in n:
        a=list(map(int,re.findall(r'\d+',re.search(r'bounds="([^"]*)"',n).group(1)))); print((a[0]+a[2])//2,(a[1]+a[3])//2); break
P
)
adb shell input tap ${at:-500 980}
for i in $(seq 60); do grep -q "GET /api/s" "$out/box.log" && break; sleep 3; done; echo "page after $i"; tail -3 "$out/box.log"
for n in $(seq -w 1 14); do sleep 3; adb exec-out screencap -p > "$out/android-$n.png"; done
for at in 1.0 1.5; do adb shell settings put system font_scale $at; sleep 3; adb shell am start -W -n $pkg/.MainActivity; sleep 11; adb exec-out screencap -p > "$out/android-text-$at.png"; done
adb shell settings put system font_scale 1.0
adb root; sleep 4; for f in $(adb shell ls /data/anr); do adb pull /data/anr/$f "$out/"; done
adb shell dumpsys activity services $pkg | head -30
adb shell run-as $pkg ls -R LosOS; adb shell am kill com.google.android.documentsui
adb shell am start -a android.intent.action.VIEW -d content://$pkg.files/root/losos -t vnd.android.document/root; sleep 12
adb exec-out screencap -p > "$out/android-files.png"
sleep 1; adb logcat -d | grep -vE "glBind|NetworkFactory" | grep -iE "losos|chromium|Rust|AndroidRuntime|FATAL|DEBUG  *:|WebView" | grep -v AppsFilter | tail -150 > "$out/logcat.txt"; tail -20 "$out/box.log"; tail -30 "$out/logcat.txt"; true
