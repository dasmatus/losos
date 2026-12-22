#!/usr/bin/env bash
set -uo pipefail
out="$PWD/show"; work="$(mktemp -d)"; pkg=us.dasmat.losos.companion
mkdir -p "$work/files/Documents"; echo "Trip plans" > "$work/files/Documents/plans.md"; echo "tea, bread" > "$work/files/list.txt"
(cd admin-ui/app && exec bun tests/app-box.ts 8765 "$work/files" sync-on "" open-folder) > "$out/box.log" 2>&1 &
app=$(find admin-ui/app/src-tauri/gen/apple/build -maxdepth 3 -name '*.app' -print -quit)
id=$(xcrun simctl list devices available | grep -m1 -E 'iPhone 1[67]' | grep -oE '[0-9A-F-]{36}')
xcrun simctl boot "$id"; xcrun simctl bootstatus "$id" -b
xcrun simctl install "$id" "$app"
SIMCTL_CHILD_LOSOS_APP_BOX=http://localhost:8765 xcrun simctl launch --stdout="$out/app.log" --stderr="$out/app.err" "$id" $pkg
for n in $(seq -w 1 18); do sleep 2; xcrun simctl io "$id" screenshot "$out/ios-$n.png"; done
xcrun simctl ui "$id" content_size; xcrun simctl ui "$id" content_size extra-extra-extra-large; xcrun simctl terminate "$id" $pkg
SIMCTL_CHILD_LOSOS_APP_BOX=http://localhost:8765 xcrun simctl launch "$id" $pkg; sleep 20; xcrun simctl io "$id" screenshot "$out/ios-text.png"
xcrun simctl list runtimes; xcrun simctl spawn "$id" defaults read -g | grep -i glass
rt=$(xcrun simctl getenv "$id" SIMULATOR_ROOT); strings -a "$rt/System/Library/PrivateFrameworks/UIKitCore.framework/UIKitCore" | grep -iE "glass.*(tint|diffus|amount)" | sort -u | head -40
ls -R "$(xcrun simctl get_app_container "$id" $pkg data)/Documents"
cat "$out"/app.*; tail -20 "$out/box.log"; true
