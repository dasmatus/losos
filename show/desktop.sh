#!/usr/bin/env bash
# Run the debug app on this machine against the stand-in box and film it.
set -uo pipefail
os="$1"; out="$PWD/show"; mkdir -p "$out"
work="$(mktemp -d)"; mkdir -p "$work/files/Documents" "$work/files/Photos"
echo "Trip plans" > "$work/files/Documents/plans.md"
echo "Shopping: tea, bread, salmon" > "$work/files/list.txt"
cp admin-ui/app/src-tauri/icons/icon.png "$work/files/Photos/salmon.png"
[ "$os" = windows ] && work="$(cygpath -m "$work")"
MSYS_NO_PATHCONV=1 openssl req -x509 -newkey rsa:2048 -nodes -keyout "$work/box.key" -out "$work/box.crt" -days 30 -subj /CN=losos.local -addext "subjectAltName=DNS:mattbox.test"
[ "$os" = macos ] && sudo security authorizationdb write com.apple.trust-settings.user allow
(cd admin-ui/app && BOX_CERT="$work/box.crt" BOX_KEY="$work/box.key" exec bun tests/app-box.ts 8765 "$work/files" sync-on "" open-folder) > "$out/box.log" 2>&1 &
sleep 3
exe=target/debug/losos-app; [ "$os" = windows ] && exe="$exe.exe"
shot() {
  if [ "$os" = windows ]; then powershell -NoProfile -File show/shot.ps1 "$1"; else screencapture -x "$1"; fi
}
if [ "$os" = macos ]; then
  echo "127.0.0.1 mattbox.test" | sudo tee -a /etc/hosts
  # First run: macOS asks the owner's password to trust the box. The runner
  # has nobody to type it, so root answers, and the app is opened again.
  LOSOS_APP_BOX=https://mattbox.test:8765 "$exe" > "$out/first.log" 2>&1 &
  first=$!; sleep 14; shot "$out/macos-trust.png"
  osascript -e 'tell application "System Events" to get name of every process whose visible is true' || true
  for name in NotificationCenter UserNotificationCenter universalAccessAuthWarn CoreServicesUIAgent; do
    osascript -e "tell application \"System Events\" to tell process \"$name\" to click button \"Allow\" of window 1" 2>&1 | head -1
  done
  pem=$(ls "$TMPDIR"losos-gate/*.pem | head -1); openssl x509 -in "$pem" -noout -subject -ext subjectAltName
  sudo security add-trusted-cert -d -r trustRoot -p ssl -k /Library/Keychains/System.keychain "$pem"
  kill $first; pkill security; sudo pkill -9 SecurityAgent; sudo pkill -9 authorizationhost; sleep 3; shot "$out/macos-clear.png"
fi
if [ "$os" = windows ]; then
  echo "127.0.0.1 mattbox.test" >> /c/Windows/System32/drivers/etc/hosts
  powershell -NoProfile -Command 'Get-Process | Where-Object MainWindowTitle | Select-Object ProcessName,MainWindowTitle; (New-Object -ComObject WScript.Shell).SendKeys("{ENTER}")'
fi
[ "$os" = windows ] && powershell -NoProfile -Command '(New-Object -ComObject Shell.Application).MinimizeAll()'
LOSOS_APP_BOX=https://mattbox.test:8765 "$exe" > "$out/app.log" 2>&1 &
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
