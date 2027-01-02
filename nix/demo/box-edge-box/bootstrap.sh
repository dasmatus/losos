#!/usr/bin/env bash
# LosOS box, edge, box demo: stage one.
#   curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash
set -euo pipefail
say() { printf '%s\n' "$*"; }
die() { printf 'losos-demo: %s\n' "$*" >&2; exit 1; }
row() { printf '  %-10s %-34s %s\n' "$1" "$2" "${3-}"; }
have() { command -v "$1" >/dev/null 2>&1; }
MODE="${LOSOS_DEMO_MODE:-auto}"; DIR="${LOSOS_DEMO_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/losos-demo}"
TAG="${LOSOS_RELEASE_TAG:-}"; EDGE="${LOSOS_DEMO_EDGE:-https://losos-edge.onrender.com}"; HOST_MDNS="${LOSOS_DEMO_HOST_MDNS:-0}"
WRITE_ONLY=0; LAN_PORT="${LOSOS_LAN_PORT:-23456}"; NIX_ARGS="${LOSOS_NIX_ARGS:-}"
while [ $# -gt 0 ]; do case "$1" in
  --full) MODE=full ;; --light) MODE=light ;; --pause|--pull) ;; --host-mdns) HOST_MDNS=1 ;; --write-only) WRITE_ONLY=1 ;;
  --dir) [ $# -ge 2 ] || die "--dir needs a folder"; DIR="$2"; shift ;;
  --tag) [ $# -ge 2 ] || die "--tag needs a release tag"; TAG="$2"; shift ;;
  --edge) [ $# -ge 2 ] || die "--edge needs an address, or none"; EDGE="$2"; shift ;;
  -h|--help) sed -n '2,10p' "$0" | sed 's/^# \?//'; exit 0 ;; *) die "unknown option $1 (try --help)" ;; esac; shift; done
[ "$EDGE" = "none" ] && EDGE=""
[ -z "$EDGE" ] || printf '%s' "$EDGE" | grep -Eq '^https?://[A-Za-z0-9._:/-]+$' || die "the official edge is an http(s) address or none, not $EDGE"
case "$LAN_PORT" in ''|*[!0-9]*) die "LOSOS_LAN_PORT must be an integer in 1024..65535, not $LAN_PORT" ;; esac
[ "$LAN_PORT" -ge 1024 ] && [ "$LAN_PORT" -le 65535 ] || die "LOSOS_LAN_PORT must be an integer in 1024..65535, not $LAN_PORT"
say "LosOS box, edge, box demo"; say ""; say "This machine:"
OS_TYPE="$(uname -s)"; UARCH="$(uname -m)"; [ "$OS_TYPE" = "Linux" ] || die "the demo runs its VMs on Linux; this is $OS_TYPE"
[ "$UARCH" = "x86_64" ] || die "LosOS is built for x86_64; this machine is $UARCH"; row system "$OS_TYPE $UARCH" "ok"
KVM=0; if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then KVM=1; row KVM "/dev/kvm" "ok"; elif [ -e /dev/kvm ]; then row KVM "/dev/kvm is there, not usable" "add yourself to the kvm group for a fast demo"; else row KVM "none" "the VMs run in software emulation"; fi
row processors "$(nproc 2>/dev/null || getconf _NPROCESSORS_ONLN 2>/dev/null || echo 1)" ""
MEM_GIB=$(awk '/^MemTotal:/ {print int($2/1048576)}' /proc/meminfo); AVAIL_GIB=$(awk '/^MemAvailable:/ {print int($2/1048576)}' /proc/meminfo)
row memory "${MEM_GIB} GiB, ${AVAIL_GIB} GiB free" ""
mkdir -p "$DIR"; DIR="$(cd "$DIR" && pwd)"; DISK_GB=$(df -Pk "$DIR" | awk 'NR==2 {print int($4/1000000)}'); row disk "${DISK_GB} GB free in $DIR" ""
NIX_BIN=""; for c in nix /nix/var/nix/profiles/default/bin/nix; do if have "$c" || [ -x "$c" ]; then NIX_BIN="$c"; break; fi; done
if [ -n "$NIX_BIN" ]; then row Nix "$($NIX_BIN --version 2>/dev/null | head -n1)" "optional fallback"; else row Nix "not installed" "not required"; fi
MISSING=(); for b in qemu-system-x86_64 qemu-img swtpm; do have "$b" || MISSING+=("$b"); done
OVMF=""; for p in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd /usr/share/edk2/x64/OVMF_CODE.fd /usr/share/edk2-ovmf/x64/OVMF_CODE.fd /usr/share/qemu/OVMF.fd; do [ -e "$p" ] && OVMF="$p" && break; done
[ -n "$OVMF" ] || MISSING+=("OVMF")
if [ ${#MISSING[@]} -eq 0 ]; then row runtime "QEMU, swtpm, OVMF" "ok"; elif [ -n "$NIX_BIN" ]; then row runtime "${MISSING[*]}" "will fetch missing tools via nixpkgs"; else row runtime "${MISSING[*]}" "install packages or install Nix"; fi
SU_CMD="${LOSOS_DEMO_SU:-}"; if [ -z "$SU_CMD" ]; then if [ "$(id -u)" = "0" ]; then SU_CMD=none; else for c in sudo doas run0; do if have "$c"; then SU_CMD="$c"; break; fi; done; fi; fi
say ""
FULL_OK=1; WHY_NOT_FULL=""; [ "$KVM" = "1" ] || { FULL_OK=0; WHY_NOT_FULL="no KVM (installing two boxes in software takes hours)"; }
[ "$MEM_GIB" -ge 14 ] || WHY_NOT_FULL="${WHY_NOT_FULL:+$WHY_NOT_FULL; }${MEM_GIB} GiB of memory, 14 needed"
[ "$DISK_GB" -ge 60 ] || WHY_NOT_FULL="${WHY_NOT_FULL:+$WHY_NOT_FULL; }60 GB of free disk needed"
LIGHT_OK=1; [ "$MEM_GIB" -ge 6 ] || { LIGHT_OK=0; say "Only ${MEM_GIB} GiB of memory: the light demo needs 6."; }
[ "$DISK_GB" -ge 15 ] || { LIGHT_OK=0; say "Only ${DISK_GB} GB of free disk: the light demo needs 15."; }
if [ "$MODE" = "auto" ]; then if [ "$LIGHT_OK" = "1" ]; then MODE=light; else die "this machine is too small for the demo"; fi
elif [ "$MODE" = "full" ]; then [ "$FULL_OK" = "1" ] || say "Full demo asked for, though: $WHY_NOT_FULL. Carrying on."
elif [ "$MODE" = "light" ]; then [ "$LIGHT_OK" = "1" ] || say "Light demo asked for on a machine below its needs. Carrying on."
else die "LOSOS_DEMO_MODE is full, light or auto, not $MODE"; fi

json_pick() { python3 - <<'PY'
import json, os, sys, urllib.request
api, mode, tag = "https://api.github.com/repos/dasmatus/losos/releases", os.environ["MODE"], os.environ.get("TAG","").strip()
url = api + "/tags/" + urllib.request.quote(tag, safe="") if tag else api + "?per_page=20"
req = urllib.request.Request(url, headers={"User-Agent":"losos-demo","Accept":"application/vnd.github+json"})
try: data = json.load(urllib.request.urlopen(req))
except Exception as e: print("ERROR:could not reach GitHub at "+url+" ("+str(e)+")", file=sys.stderr); sys.exit(2)
releases = [data] if isinstance(data, dict) else data
def resolve(r):
    t, html, assets = (r.get("tag_name") or "").strip(), r.get("html_url") or "", r.get("assets") or []
    if not t: return None, "GitHub release JSON has no tag_name"
    want = [("edge-gateway", f"losos-edge-gateway-{t}.qcow2"), ("installer-iso" if mode=="full" else "demo-disk", f"losos-installer-{t}.iso" if mode=="full" else f"losos-demo-{t}.qcow2")]
    out=[]
    for role, name in want:
        found = next((a for a in assets if a.get("name")==name), None)
        sidecar = next((a for a in assets if a.get("name")==name+".sha256"), None)
        sha = sidecar.get("browser_download_url") if sidecar else None
        u = (found.get("browser_download_url") if found else None) or (sha and role=="demo-disk" and "https://ghcr.io/v2/dasmatus/losos-demo-qcow2")
        if not u: return None, f"release {t} ({html or 'no html_url'}) is missing required asset(s): {name}"
        out.append({"role":role,"name":name,"url":u,"size": found.get("size") if found and isinstance(found.get("size"),int) else 0,"sha256Url":sha})
    return {"tag":t,"html_url":html,"assets":out}, None
picked, err = None, None
for r in releases:
    if r.get("draft") is True: continue
    res, err = resolve(r)
    if res: picked = res; break
if not picked and releases: picked, err = resolve(releases[0])
if not picked: print("ERROR:"+(err or "no usable release found"), file=sys.stderr); sys.exit(1)
print(json.dumps(picked))
PY
}
export MODE TAG
RELEASE_JSON="$(json_pick)" || exit 1
RELEASE_TAG="$(printf '%s' "$RELEASE_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["tag"])')"
RELEASE_URL="$(printf '%s' "$RELEASE_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("html_url",""))')"
say "Official edge: ${EDGE:-none}"; say "Release: ${RELEASE_TAG}${RELEASE_URL:+ ($RELEASE_URL)}"
printf '%s' "$RELEASE_JSON" | python3 -c '
import json,sys
for a in json.load(sys.stdin)["assets"]:
    size = " (" + str(round(a["size"]/1048576)) + " MiB)" if a.get("size") else (" (about 5 GB, from the project'\''s container registry)" if "ghcr.io/v2/" in a["url"] else "")
    sha = " + .sha256" if a.get("sha256Url") else ""
    print("  asset      " + a["name"] + size + sha)
'
say ""; [ "$HOST_MDNS" = "1" ] && say "--host-mdns tap bridging is not active with the built-in QEMU multicast socket LAN; use the http://127.0.0.1 forwards. VM-to-VM mDNS works automatically."
BOX_MEM=4096; [ "$MEM_GIB" -ge 24 ] && BOX_MEM=8192
RAW_BASE="https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo"; SCRIPT_DIR=""
[ -n "${BASH_SOURCE[0]:-}" ] && [ "${BASH_SOURCE[0]}" != "bash" ] && [ -f "${BASH_SOURCE[0]}" ] && SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
get() { if command -v curl >/dev/null 2>&1; then curl -fsSL "$1" -o "$2"; else wget -qO "$2" "$1"; fi; }
copy_file() { local name="$1" rel="$2" mode="${3:-644}" src=""; if [ -n "$SCRIPT_DIR" ] && [ -f "$SCRIPT_DIR/$rel" ]; then src="$SCRIPT_DIR/$rel"; else local url="$RAW_BASE/box-edge-box/$rel"; case "$rel" in ../*) url="$RAW_BASE/${rel#../}" ;; esac; src="$DIR/.tmp-$name"; get "$url" "$src" || die "could not fetch $name ($url)"; fi; cp "$src" "$DIR/$name"; chmod "$mode" "$DIR/$name"; case "$src" in "$DIR/.tmp-"*) rm -f "$src" ;; esac; }
for name in stage2.sh stage2-lib.sh stage2-fetch.sh stage2-images.sh stage2-vm.sh stage2-pc.sh; do copy_file "$name" "$name" 755; done
copy_file "lan-dhcp.py" "../lan-dhcp.py" 644
ASSETS_JSON="$(printf '%s' "$RELEASE_JSON" | python3 -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["assets"]))')"
MODE="$MODE" RELEASE_TAG="$RELEASE_TAG" DIR="$DIR" KVM="$KVM" BOX_MEM="$BOX_MEM" HOST_MDNS="$HOST_MDNS" SU_CMD="$SU_CMD" NIX_BIN="$NIX_BIN" NIX_ARGS="$NIX_ARGS" LAN_PORT="$LAN_PORT" EDGE="$EDGE" ASSETS_JSON="$ASSETS_JSON" \
python3 - <<'PY'
import json, os
config = {"mode":os.environ["MODE"],"tag":os.environ["RELEASE_TAG"],"dir":os.environ["DIR"],"kvm":os.environ["KVM"]=="1","boxMem":int(os.environ["BOX_MEM"]),"hostMdns":os.environ["HOST_MDNS"]=="1","mdnsHost":"","suCmd":os.environ["SU_CMD"],"nix":os.environ["NIX_BIN"],"nixArgs":os.environ["NIX_ARGS"],"lanPort":int(os.environ["LAN_PORT"]),"assets":json.loads(os.environ["ASSETS_JSON"]),"officialEdge":os.environ["EDGE"]}
open(os.path.join(os.environ["DIR"],"config.json"),"w").write(json.dumps(config, indent=2)+"\n")
PY
say "Wrote $DIR/stage2.sh ($MODE demo, release $RELEASE_TAG)."
[ "$WRITE_ONLY" = "1" ] && { say "Run it with: bash $DIR/stage2.sh"; exit 0; }
say ""; exec bash "$DIR/stage2.sh" run
