#!/usr/bin/env bash
# The app in the iPhone simulator against the stand-in box: ios.sh DIST
set -uxo pipefail
limit() { perl -e 'alarm shift; exec @ARGV' "$@"; }
out="$PWD/shots"; mkdir -p "$out"; work="$(mktemp -d)"; pkg=us.dasmat.losos.companion
cp -r show/files "$work/files"
bun show/box.ts 8765 "$1" "$work/files" > "$out/box.log" 2>&1 &
app=$(find admin-ui/app/src-tauri/gen/apple/build -maxdepth 3 -name '*.app' -print -quit)
id=$(xcrun simctl list devices available | grep -m1 -E 'iPhone 1[67]' | grep -oE '[0-9A-F-]{36}')
xcrun simctl boot "$id"; limit 420 xcrun simctl bootstatus "$id" -b
xcrun simctl ui "$id" appearance dark
xcrun simctl status_bar "$id" override --time 9:41 --batteryState charged --batteryLevel 100 --wifiBars 3
xcrun simctl install "$id" "$app"
SIMCTL_CHILD_LOSOS_APP_BOX=http://localhost:8765 limit 90 xcrun simctl launch --stdout="$out/app.log" --stderr="$out/app.err" "$id" $pkg
for n in 01 02 03 04 05 06 07 08 09 10; do sleep 3; limit 40 xcrun simctl io "$id" screenshot "$out/ios-$n.png"; done
ls -R "$(limit 40 xcrun simctl get_app_container "$id" $pkg data)/Documents"
cat "$out"/app.*; grep "no answer" "$out/box.log" | cut -c1-200 | sort -u; tail -20 "$out/box.log"
kill %1; exit 0
