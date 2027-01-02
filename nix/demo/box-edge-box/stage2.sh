#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG="${CONFIG:-$SCRIPT_DIR/config.json}"
# shellcheck source=stage2-lib.sh
source "$SCRIPT_DIR/stage2-lib.sh"
# shellcheck source=stage2-fetch.sh
source "$SCRIPT_DIR/stage2-fetch.sh"
# shellcheck source=stage2-images.sh
source "$SCRIPT_DIR/stage2-images.sh"
# shellcheck source=stage2-vm.sh
source "$SCRIPT_DIR/stage2-vm.sh"
# shellcheck source=stage2-pc.sh
source "$SCRIPT_DIR/stage2-pc.sh"

require_tools() {
  QEMU_SYSTEM="$(find_tool qemu-system-x86_64 || true)"
  QEMU_IMG="$(find_tool qemu-img || true)"
  SWTPM=""
  [ "$MODE" = "full" ] && SWTPM="$(find_tool swtpm || true)"
  local missing=()
  [ -n "$QEMU_SYSTEM" ] || missing+=("qemu (qemu-system-x86_64)")
  [ -n "$QEMU_IMG" ] || missing+=("qemu (qemu-img)")
  [ "$MODE" = "full" ] && [ -z "$SWTPM" ] && missing+=("swtpm (swtpm)")
  OVMF_CODE=""; OVMF_VARS=""
  find_ovmf || true
  [ -n "$OVMF_CODE" ] || missing+=("edk2-ovmf (OVMF_CODE_4M.fd)")
  if [ ${#missing[@]} -gt 0 ]; then
    die "missing runtime tools: ${missing[*]}. Install the packages (qemu, swtpm if full, edk2-ovmf/ovmf) or install Nix so this script can fetch only the missing tool from nixpkgs."
  fi
  export QEMU_SYSTEM QEMU_IMG SWTPM OVMF_CODE OVMF_VARS
}

cmd="${1:-run}"
case "$cmd" in
  download|build)
    require_tools
    download_assets
    ;;
  demo|run)
    require_tools
    download_assets
    mkdir -p "$STATE_DIR"
    start_dhcp
    start_edge
    start_box 1
    start_box 2
    host_mdns_up
    log "demo started in $DIR; stop with: bash $0 down"
    ;;
  pc)
    require_tools
    start_pc "${2:-1}"
    ;;
  down) down ;;
  host-mdns-off) host_mdns_off ;;
  clean) clean ;;
  -h|--help) echo "usage: bash $0 [download|build|demo|run|pc [1-9]|down|host-mdns-off|clean]" ;;
  *) die "usage: bash $0 [download|build|demo|run|pc [1-9]|down|host-mdns-off|clean]" ;;
esac
