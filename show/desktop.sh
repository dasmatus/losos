#!/usr/bin/env bash
# Run the debug app on this machine against the stand-in box and film it.
set -uo pipefail
os="$1"; out="$PWD/show"; mkdir -p "$out"
work="$(mktemp -d)"; mkdir -p "$work/files/Documents" "$work/files/Photos"
echo "Trip plans" > "$work/files/Documents/plans.md"
echo "Shopping: tea, bread, salmon" > "$work/files/list.txt"
cp admin-ui/app/src-tauri/icons/icon.png "$work/files/Photos/salmon.png"
MSYS_NO_PATHCONV=1 openssl req -x509 -newkey rsa:2048 -nodes -keyout "$work/box.key" -out "$work/box.crt" -days 30 -subj /CN=losos.local -addext "subjectAltName=DNS:localhost"
[ "$os" = windows ] && work="$(cygpath -m "$work")"
[ "$os" = macos ] && sudo security authorizationdb write com.apple.trust-settings.user allow
(cd admin-ui/app && BOX_CERT="$work/box.crt" BOX_KEY="$work/box.key" exec bun tests/app-box.ts 8765 "$work/files" sync-on "" open-folder) > "$out/box.log" 2>&1 &
sleep 3
exe=target/debug/losos-app; [ "$os" = windows ] && exe="$exe.exe"
LOSOS_APP_BOX=https://localhost:8765 "$exe" > "$out/app.log" 2>&1 &
shot() {
  if [ "$os" = windows ]; then powershell -NoProfile -File show/shot.ps1 "$1"; else screencapture -x "$1"; fi
}
for n in $(seq -w 1 26); do
  shot "$out/$os-$n.png"
  [ "$n" = 14 ] && echo "Written on $os" > "$HOME/LosOS/from-$os.txt"
  sleep 1
done
sleep 12
echo "--- on this machine"; ls -R "$HOME/LosOS"; echo "--- on the box"; ls -R "$work/files"
{ [ "$os" = windows ] && MSYS_NO_PATHCONV=1 reg query 'HKCU\Software\Microsoft\Windows\CurrentVersion\Run'; ls ~/Library/LaunchAgents; } 2>/dev/null
cat "$out/app.log"; tail -20 "$out/box.log"
test -f "$HOME/LosOS/Documents/plans.md" && test -f "$work/files/from-$os.txt" && echo "SYNC OK"
