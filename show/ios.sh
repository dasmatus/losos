#!/usr/bin/env bash
set -uxo pipefail
limit() { perl -e 'alarm shift; exec @ARGV' "$@"; }
out="$PWD/show"; work="$(mktemp -d)"; pkg=us.dasmat.losos.companion
mkdir -p "$work/files/Documents"; echo "Trip plans" > "$work/files/Documents/plans.md"; echo "tea, bread" > "$work/files/list.txt"
(cd admin-ui/app && exec bun tests/app-box.ts 8765 "$work/files" sync-on "") > "$out/box.log" 2>&1 &
app=$(find admin-ui/app/src-tauri/gen/apple/build -maxdepth 3 -name '*.app' -print -quit)
id=$(xcrun simctl list devices available | grep -m1 -E 'iPhone 1[67]' | grep -oE '[0-9A-F-]{36}')
xcrun simctl boot "$id"; limit 420 xcrun simctl bootstatus "$id" -b
xcrun simctl install "$id" "$app"
SIMCTL_CHILD_LOSOS_APP_BOX=http://localhost:8765 limit 90 xcrun simctl launch --stdout="$out/app.log" --stderr="$out/app.err" "$id" $pkg
for n in $(seq -w 1 4); do sleep 2; limit 40 xcrun simctl io "$id" screenshot "$out/ios-$n.png"; done
limit 40 xcrun simctl ui "$id" content_size; limit 40 xcrun simctl ui "$id" content_size extra-extra-extra-large; limit 30 xcrun simctl terminate "$id" $pkg
for size in extra-extra-extra-large accessibility-extra-extra-extra-large large; do limit 40 xcrun simctl ui "$id" content_size $size; limit 30 xcrun simctl terminate "$id" $pkg
SIMCTL_CHILD_LOSOS_APP_BOX=http://localhost:8765 limit 90 xcrun simctl launch "$id" $pkg; sleep 8; limit 40 xcrun simctl io "$id" screenshot "$out/text-$size.png"; done
xcrun simctl list runtimes; limit 40 xcrun simctl spawn "$id" defaults read -g | grep -i glass
rt=$(limit 40 xcrun simctl getenv "$id" SIMULATOR_ROOT); strings -a "$rt/System/Library/PrivateFrameworks/UIKitCore.framework/UIKitCore" | grep -iE "glass.*(tint|diffus|amount)" | sort -u | head -40
ls -R "$(limit 40 xcrun simctl get_app_container "$id" $pkg data)/Documents"
cat "$out"/app.*; tail -20 "$out/box.log"; true
kill %1; exit 0
