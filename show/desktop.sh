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
names() { osascript -e 'tell application "System Events" to tell process "losos-app"
set out to ""
repeat with m in menu bar items of menu bar 1
set out to out & linefeed & (name of m as text) & ": "
try
repeat with i in menu items of menu 1 of m
set out to out & (name of i as text) & " | "
end repeat
end try
end repeat
return out
end tell' 2>&1; }
menus() {
  names
  osascript -e 'tell application "Finder" to close every window' -e 'tell application "System Events" to set frontmost of process "losos-app" to true'; sleep 2
  for m in LosOS File Edit View Go Window Help; do
    (osascript -e "tell application \"System Events\" to tell process \"losos-app\" to click menu bar item \"$m\" of menu bar 1" >/dev/null 2>&1 &)
    sleep 2; shot "$out/menu-$m.png"; osascript -e 'tell application "System Events" to key code 53'; sleep 1
  done
  osascript -e 'tell application "System Events" to tell process "losos-app" to click menu item "Wiki" of menu 1 of menu bar item "Go" of menu bar 1' 2>&1 | tail -1
  sleep 3; shot "$out/menu-went.png"
  osascript -e 'tell application "System Events" to tell process "losos-app" to click menu item "Zoom In" of menu 1 of menu bar item "View" of menu bar 1' 2>&1 | tail -1
  sleep 2; shot "$out/menu-zoomed.png"
}
glasses() {
  sw_vers; defaults read -g | grep -i glass
  ls "/System/Library/Desktop Pictures" | head -40
  pic=$(ls "/System/Library/Desktop Pictures"/*.heic "/System/Library/Desktop Pictures"/*.madesktop 2>/dev/null | head -1); echo "picture $pic"
  python3 - <<'P'
import zlib,struct
w,h=1024,768
rows=b''.join(b'\0'+b''.join(bytes(((x*255//w),(80 if (x//64+y//64)%2 else 200),255-(y*255//h))) for x in range(w)) for y in range(h))
c=lambda t,d: struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
open('/tmp/desk.png','wb').write(b'\x89PNG\r\n\x1a\n'+c(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+c(b'IDAT',zlib.compress(rows))+c(b'IEND',b''))
P
  osascript -e 'tell application "System Events" to set picture of every desktop to "/tmp/desk.png"'
  osascript -e 'tell application "System Events" to tell process "losos-app" to click menu item "Actual Size" of menu 1 of menu bar item "View" of menu bar 1' -e 'tell application "System Events" to tell process "losos-app" to set size of window 1 to {900, 560}' -e 'tell application "System Events" to tell process "losos-app" to set position of window 1 to {60, 70}'; sleep 3
  for at in 0 0.5 1; do
    defaults write -g NSGlassTintAmount -float $at
    osascript -e 'tell application "Finder" to activate'; sleep 1
    osascript -e 'tell application "System Events" to set frontmost of process "losos-app" to true'; sleep 3; shot "$out/glass-$at.png"
  done
}
texts() {
  for at in 100 150; do
    MSYS_NO_PATHCONV=1 reg add 'HKCU\Software\Microsoft\Accessibility' /v TextScaleFactor /t REG_DWORD /d $at /f
    LOSOS_APP_BOX=https://mattbox.test:8765 "$exe" > "$out/text-$at.log" 2>&1 & sleep 14; shot "$out/text-$at.png"; taskkill //F //IM losos-app.exe; sleep 2
  done
}
for n in $(seq -w 1 26); do
  [ "$os" = macos ] && [ "$n" = 08 ] && osascript -e 'tell application "System Events" to tell process "losos-app" to click menu item "Sync files to this device" of menu 1 of menu bar item "File" of menu bar 1'
  shot "$out/$os-$n.png"
  [ "$n" = 14 ] && echo "Written on $os" > "$HOME/LosOS/from-$os.txt"
  sleep 1
done
[ "$os" = macos ] && menus && glasses
[ "$os" = windows ] && taskkill //F //IM losos-app.exe && texts
if [ "$os" = macos ]; then
  pkill losos-app; sw_vers; echo '<body style="background:#fafafa"><h1>Hello from a page</h1><p style="color:red">text</p><button>Button</button>' > /tmp/plain.html
  open -a Safari /tmp/plain.html; sleep 8; shot "$out/safari.png"
fi
sleep 2
echo "--- on this machine"; ls -R "$HOME/LosOS"; echo "--- on the box"; ls -R "$work/files"
{ [ "$os" = windows ] && MSYS_NO_PATHCONV=1 reg query 'HKCU\Software\Microsoft\Windows\CurrentVersion\Run'; ls ~/Library/LaunchAgents; } 2>/dev/null
cat "$out/app.log"; tail -20 "$out/box.log"
test -f "$HOME/LosOS/Documents/plans.md" && test -f "$work/files/from-$os.txt" && echo "SYNC OK"
