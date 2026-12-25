#!/usr/bin/env bash
# The app in the Android emulator against the stand-in box: android.sh DIST
set -uo pipefail
pkg=us.dasmat.losos.companion; out="$PWD/shots"; work="$(mktemp -d)"; mkdir -p "$out"
cp -r show/files "$work/files"
bun show/box.ts 8765 "$1" "$work/files" > "$out/box.log" 2>&1 &
adb install -r "$(find admin-ui/app/src-tauri/gen/android -name '*.apk' | head -1)"
adb shell pm grant $pkg android.permission.POST_NOTIFICATIONS
adb shell cmd uimode night yes
adb reverse tcp:8765 tcp:8765
echo '[{"url":"http://localhost:8765","pin":null}]' > boxes.json
adb push boxes.json /data/local/tmp/; adb shell run-as $pkg cp /data/local/tmp/boxes.json /data/user/0/$pkg/boxes.json
sleep 20; adb shell am start -W -n $pkg/.MainActivity; sleep 15
adb exec-out screencap -p > "$out/android-connect.png"
for i in 1 2 3; do adb shell uiautomator dump /sdcard/ui.xml; adb shell grep -q localhost /sdcard/ui.xml && break; sleep 4; done
adb pull /sdcard/ui.xml "$out/"
at=$(python3 -I - "$out/ui.xml" <<'P'
import re,sys
for n in re.findall(r'<node[^>]*>', open(sys.argv[1]).read()):
    if 'localhost' in n:
        a=list(map(int,re.findall(r'\d+',re.search(r'bounds="([^"]*)"',n).group(1)))); print((a[0]+a[2])//2,(a[1]+a[3])//2); break
P
)
adb shell input tap ${at:-500 980}
for i in $(seq 60); do grep -q "POST /api/graphql" "$out/box.log" && break; sleep 3; done; echo "page after $i"
# Tidy the status bar, as Android's own demo mode does for pictures.
adb shell settings put global sysui_demo_allowed 1
demo() { adb shell am broadcast -a com.android.systemui.demo -e command "$@"; }
demo clock -e hhmm 0941; demo battery -e level 100 -e plugged false; demo notifications -e visible false; demo network -e wifi show -e level 4
for n in 01 02 03 04 05 06 07 08 09 10 11 12; do sleep 4; adb exec-out screencap -p > "$out/android-$n.png"; done
adb shell run-as $pkg ls -R LosOS
adb logcat -d | grep -iE "losos|chromium|Rust|FATAL" | grep -v AppsFilter | tail -80 > "$out/logcat.txt"
grep "no answer" "$out/box.log" | cut -c1-200 | sort -u; tail -20 "$out/box.log"; true
