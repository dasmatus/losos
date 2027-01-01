#!/usr/bin/env bash
set -euo pipefail

log() { printf '\033[1;36m[%s]\033[0m %s\n' "$(date +%H:%M:%S)" "$*" >&2; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }

cfg() { python3 -c "import json,sys; c=json.load(open('$CONFIG')); v=c$1
print(v if not isinstance(v,bool) else ('1' if v else '0'))"; }
cfg_raw() { python3 -c "import json; c=json.load(open('$CONFIG')); print(c$1)"; }

CONFIG="${CONFIG:-$(dirname "${BASH_SOURCE[0]}")/config.json}"
DIR="$(cfg_raw '["dir"]')"
MODE="$(cfg_raw '["mode"]')"
TAG="$(cfg_raw '["tag"]')"
KVM="$(cfg '["kvm"]')"
BOX_MEM="$(cfg_raw '["boxMem"]')"
HOST_MDNS="$(cfg '["hostMdns"]')"
SU_CMD="$(cfg_raw '["suCmd"]')"
NIX_BIN="$(cfg_raw '["nix"]')"
NIX_ARGS_RAW="$(cfg_raw '["nixArgs"]')"
LAN_PORT="$(cfg_raw '["lanPort"]')"
OFFICIAL_EDGE="$(cfg_raw '["officialEdge"]')"
STATE_DIR="$DIR/state"
IMAGES_DIR="$DIR/images"

read_pid() { local f="$1"; [ -f "$f" ] && tr -d '[:space:]' < "$f" || echo 0; }
alive() { local pid="$1"; [ "${pid:-0}" -gt 0 ] 2>/dev/null && kill -0 "$pid" 2>/dev/null; }
stop_pid() { local f="$1" pid; pid="$(read_pid "$f")"; if alive "$pid"; then kill "$pid" 2>/dev/null || true; sleep 1; fi; rm -f "$f"; }
tail_log() { local p="$1" n="$2"; [ -f "$p" ] || return 0; log "last $n lines of $p:"; tail -n "$n" "$p" >&2 || true; }

sha256_file() { sha256sum "$1" | awk '{print $1}'; }

asset_field() {
  local role="$1" field="$2"
  python3 - "$CONFIG" "$role" "$field" <<'PY'
import json,sys
c=json.load(open(sys.argv[1]))
role,field=sys.argv[2],sys.argv[3]
for a in c.get("assets",[]):
    if a.get("role")==role:
        print(a.get(field,""))
        sys.exit(0)
print("")
PY
}

asset_names() { python3 -c "import json; c=json.load(open('$CONFIG')); print('\n'.join(a['name'] for a in c.get('assets',[])))"; }
asset_role_by_name() { local name="$1"; python3 - "$CONFIG" "$name" <<'PY'
import json,sys
c=json.load(open(sys.argv[1])); name=sys.argv[2]
for a in c.get('assets',[]): 
    if a.get('name')==name: print(a.get('role','')); break
PY
}
asset_url_by_name() { local name="$1"; python3 - "$CONFIG" "$name" <<'PY'
import json,sys
c=json.load(open(sys.argv[1])); name=sys.argv[2]
for a in c.get('assets',[]): 
    if a.get('name')==name: print(a.get('url','')); break
PY
}
asset_sha_url_by_name() { local name="$1"; python3 - "$CONFIG" "$name" <<'PY'
import json,sys
c=json.load(open(sys.argv[1])); name=sys.argv[2]
for a in c.get('assets',[]): 
    if a.get('name')==name: print(a.get('sha256Url','') or ''); break
PY
}
asset_size_by_name() { local name="$1"; python3 - "$CONFIG" "$name" <<'PY'
import json,sys
c=json.load(open(sys.argv[1])); name=sys.argv[2]
for a in c.get('assets',[]): 
    if a.get('name')==name: print(a.get('size',0)); break
PY
}

# The store paths of one package of nixpkgs, fetched when they are missing.
from_nix() {
  [ -n "$NIX_BIN" ] || return 1
  # shellcheck disable=SC2086 # NIX_ARGS_RAW holds several arguments
  $NIX_BIN --extra-experimental-features 'nix-command flakes' $NIX_ARGS_RAW build --no-link --print-out-paths "nixpkgs#$1" 2>/dev/null
}

find_tool() {
  local cmd="$1" found=""
  if have "$cmd"; then command -v "$cmd"; return 0; fi
  local attr="qemu"; [ "$cmd" = "swtpm" ] && attr="swtpm"
  local out
  out="$(from_nix "$attr" || true)"
  while IFS= read -r line; do [ -n "$line" ] || continue; if [ -x "$line/bin/$cmd" ]; then echo "$line/bin/$cmd"; return 0; fi; done <<< "$out"
  return 1
}

find_ovmf() {
  local code="" vars=""
  for pair in \
    "/usr/share/OVMF/OVMF_CODE_4M.fd|/usr/share/OVMF/OVMF_VARS_4M.fd" \
    "/usr/share/OVMF/OVMF_CODE.fd|/usr/share/OVMF/OVMF_VARS.fd" \
    "/usr/share/edk2/x64/OVMF_CODE.fd|/usr/share/edk2/x64/OVMF_VARS.fd" \
    "/usr/share/edk2-ovmf/x64/OVMF_CODE.fd|/usr/share/edk2-ovmf/x64/OVMF_VARS.fd" \
    "/usr/share/qemu/OVMF.fd|"; do
    code="${pair%%|*}"; vars="${pair#*|}"
    if [ -e "$code" ]; then [ -n "$vars" ] && [ ! -e "$vars" ] && vars=""; OVMF_CODE="$code"; OVMF_VARS="$vars"; return 0; fi
  done
  # nixpkgs keeps the firmware in the output `fd` of OVMF.
  OVMF_CODE=""; OVMF_VARS=""
  local dir
  while IFS= read -r dir; do
    if [ -n "$dir" ] && [ -e "$dir/FV/OVMF_CODE.fd" ]; then
      OVMF_CODE="$dir/FV/OVMF_CODE.fd"
      [ -e "$dir/FV/OVMF_VARS.fd" ] && OVMF_VARS="$dir/FV/OVMF_VARS.fd"
      return 0
    fi
  done <<< "$(from_nix OVMF.fd || true)"
  return 1
}
