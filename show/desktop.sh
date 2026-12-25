#!/usr/bin/env bash
# The app on a desktop system against the stand-in box: desktop.sh linux|macos|windows DIST
set -uo pipefail
os="$1"; dist="$2"; out="$PWD/shots"; mkdir -p "$out"
work="$(mktemp -d)"; cp -r show/files "$work/files"
[ "$os" = windows ] && work="$(cygpath -m "$work")" && dist="$(cygpath -m "$(realpath "$dist")")"
MSYS_NO_PATHCONV=1 openssl req -x509 -newkey rsa:2048 -nodes -keyout "$work/box.key" -out "$work/box.crt" -days 30 -subj /CN=losos.local -addext "subjectAltName=DNS:mattbox.test"
BOX_CERT="$work/box.crt" BOX_KEY="$work/box.key" bun show/box.ts 8765 "$dist" "$work/files" > "$out/box.log" 2>&1 &
sleep 3
exe=target/debug/losos-app; box=https://mattbox.test:8765
shot() {
  case "$os" in
    windows) powershell -NoProfile -File show/shot.ps1 "$1" ;;
    # The app's own window alone: a dialog of the runner's own programs can
    # lie over the screen.
    macos) screencapture -x "$1"; id=$(swift show/window.swift); [ -n "$id" ] && screencapture -x -o -l "$id" "${1%.png}-window.png" ;;
    linux) import -window root "$1" ;;
  esac
}
case "$os" in
  linux)
    grep -q mattbox /etc/hosts || echo "127.0.0.1 mattbox.test" | sudo tee -a /etc/hosts
    # The app signs in and syncs with the `losos` of this checkout.
    export DISPLAY=:77 GTK_THEME=Adwaita:dark PATH="$PWD/target/debug:$PATH"
    Xvfb :77 -screen 0 1440x900x24 & sleep 2
    xfwm4 & sleep 1
    echo -n x | gnome-keyring-daemon --unlock --components=secrets
    losos auth login $box --fingerprint "$(openssl x509 -in "$work/box.crt" -outform der | sha256sum | cut -d' ' -f1)" </dev/null
    ;;
  macos)
    echo "127.0.0.1 mattbox.test" | sudo tee -a /etc/hosts
    osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to true'
    sudo security authorizationdb write com.apple.trust-settings.user allow
    # macOS asks the owner's password to trust the box, and the runner has
    # nobody to type it: root answers, and the app is opened again.
    LOSOS_APP_BOX=$box "$exe" > "$out/first.log" 2>&1 &
    first=$!; sleep 14; shot "$out/first.png"
    pem=$(ls "$TMPDIR"losos-gate/*.pem | head -1)
    sudo security add-trusted-cert -d -r trustRoot -p ssl -k /Library/Keychains/System.keychain "$pem"
    kill $first; pkill security; sudo pkill -9 SecurityAgent; sudo pkill -9 authorizationhost; sleep 3
    osascript -e 'tell application "Finder" to close every window'
    ;;
  windows)
    exe="$exe.exe"
    echo "127.0.0.1 mattbox.test" >> /c/Windows/System32/drivers/etc/hosts
    powershell -NoProfile -Command "Set-DisplayResolution -Width 1600 -Height 900 -Force"
    for name in AppsUseLightTheme SystemUsesLightTheme; do
      MSYS_NO_PATHCONV=1 reg add 'HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' /v $name /t REG_DWORD /d 0 /f
    done
    powershell -NoProfile -Command '(New-Object -ComObject WScript.Shell).SendKeys("{ENTER}"); (New-Object -ComObject Shell.Application).MinimizeAll()'
    ;;
esac
LOSOS_APP_BOX=$box "$exe" > "$out/app.log" 2>&1 &
sleep 8
if [ "$os" = macos ]; then
  # The box's sync button is in the menu bar there.
  sleep 4
  osascript -e 'tell application "System Events" to tell process "losos-app" to click menu item "Sync files to this device" of menu 1 of menu bar item "File" of menu bar 1'
fi
for n in 01 02 03 04 05 06 07 08 09 10; do sleep 4; shot "$out/$os-$n.png"; done
echo "--- on this machine"; ls -R "$HOME/LosOS"
cat "$out/app.log"; grep "no answer" "$out/box.log" | cut -c1-200 | sort -u; tail -20 "$out/box.log"
pkill -f show/box.ts; [ "$os" = windows ] && taskkill //F //IM losos-app.exe
exit 0
