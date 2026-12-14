#!/usr/bin/env bash
# Probe an installed LosOS box from the host (never from inside the guest:
# no shell there, and loopback sources get 403 from the LAN-only guard
# by design).
# Usage: probe-box.sh <url-or-host[:port]> [<url-or-host[:port]> ...]
# Exit 0 iff every given address answered HTTP(S) (any status).
set -u

[ $# -ge 1 ] || { echo "usage: $0 <url-or-host>..." >&2; exit 2; }
fail=0

probe_one() {
  local arg="$1" url hostport host port code
  case "$arg" in
    http://*|https://*) url="$arg" ;;
    *) url="http://$arg" ;;
  esac
  url="${url%/}"
  hostport="${url#*://}"; hostport="${hostport%%/*}"
  host="${hostport%%:*}"
  if [ "$hostport" != "$host" ]; then port="${hostport##*:}";
  else case "$url" in https://*) port=443 ;; *) port=80 ;; esac; fi

  code=$(curl -sk -o /dev/null -w '%{http_code}' --max-time 10 "$url/" 2>/dev/null)
  [ -z "$code" ] && code=000
  printf '%s -> HTTP %s\n' "$url" "$code"
  if [ "$code" = 403 ]; then
    printf '  note: 403 from a host forward/loopback source is the LAN-only guard by design;\n'
    printf '        probe over the LAN IP or a 10.0.2.2-sourced user-net forward instead.\n'
  fi
  [ "$code" = 000 ] && fail=1

  case "$url" in
    http://*)
      state=$(curl -sk --max-time 10 "$url/setup/state.json" 2>/dev/null)
      [ -n "$state" ] && printf '  /setup/state.json: %s\n' "$state"
      ;;
  esac

  if timeout 3 bash -c "exec 3<>/dev/tcp/$host/22" 2>/dev/null; then
    printf '  port 22 (%s): OPEN — unexpected on an installed box (no SSH by design)\n' "$host"
  else
    printf '  port 22 (%s): closed (expected — no SSH/login shell by design)\n' "$host"
  fi
}

for a in "$@"; do probe_one "$a"; done
exit "$fail"
