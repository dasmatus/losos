#!/usr/bin/env bash
# Start the LosOS AppImage in a bare container of a distribution, with
# nothing installed on top of the image: no WebKitGTK, GTK, X11 libraries,
# fonts, Mesa or FUSE tools. The container borrows the runner's X server
# through its socket, and the kernel's /dev/fuse as any desktop has it. It passes when the app is still running
# after the wait and no library failed to load, and the
# terminal client it carries runs too; the screen is saved.
#
# Usage: appimage-smoke.sh APPIMAGE IMAGE SCREENSHOT
#   needs docker, Xvfb and ImageMagick's import on the runner.
set -euo pipefail

[[ $# -eq 3 ]] || { echo "usage: $0 APPIMAGE IMAGE SCREENSHOT" >&2; exit 2; }
appimage="$(realpath "$1")"
image="$2"
shot="$3"
display=:99
name="losos-appimage-smoke"

Xvfb "$display" -screen 0 1280x900x24 -nolisten tcp >/dev/null 2>&1 &
xvfb=$!
cleanup() {
  docker rm -f "$name" >/dev/null 2>&1 || true
  kill "$xvfb" 2>/dev/null || true
}
trap cleanup EXIT
for _ in $(seq 1 50); do [[ -S /tmp/.X11-unix/X${display#:} ]] && break; sleep 0.2; done

docker run -d --name "$name" -e DISPLAY="$display" \
  --device /dev/fuse --cap-add SYS_ADMIN --security-opt apparmor:unconfined \
  -v /tmp/.X11-unix:/tmp/.X11-unix \
  -v "$appimage":/opt/LosOS.AppImage:ro \
  "$image" /opt/LosOS.AppImage >/dev/null
sleep 30

state="$(docker inspect -f '{{.State.Status}} {{.State.ExitCode}}' "$name")"
log="$(docker logs "$name" 2>&1)"
printf '%s\n' "$log"
DISPLAY="$display" import -window root "$shot"

if [[ "$state" != "running 0" ]]; then
  echo "::error::the app stopped on $image ($state)"
  exit 1
fi
if grep -q 'error while loading shared libraries\|cannot open shared object' <<<"$log"; then
  echo "::error::a library failed to load on $image"
  exit 1
fi
if ! docker exec "$name" sh -c '/tmp/.mount_*/usr/libexec/losos --version'; then
  echo "::error::the losos in the AppImage does not run on $image"
  exit 1
fi
echo "the app is running on $image"
