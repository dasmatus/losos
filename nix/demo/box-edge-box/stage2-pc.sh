#!/usr/bin/env bash
# A new PC for the running demo: an empty disk, and the network before the disk,
# as a PC somebody plugs in. It has a second card for the internet, which the
# demo's own network does not lead to. That card offers nothing to start from.

start_pc() {
  local n="$1" name disk
  case "$n" in [1-9]) ;; *) die "a PC has a number from 1 to 9, not $n" ;; esac
  [ "$MODE" = "full" ] || die "new PCs need the full demo (--full): the boxes of the light demo cannot build the install image"
  alive "$(read_pid "$STATE_DIR/edge.pid")" || die "the demo is not running; start it with: bash stage2.sh"
  name="pc$n"
  disk="$STATE_DIR/${name}.qcow2"
  if [ ! -f "$disk" ]; then "$QEMU_IMG" create -q -f qcow2 "$disk" 40G >/dev/null; fi
  local args=()
  while IFS= read -r a; do args+=("$a"); done < <(base_args "$name" "$BOX_MEM")
  while IFS= read -r a; do args+=("$a"); done < <(ovmf_args "$name")
  args+=(-netdev "socket,id=lan,mcast=230.0.0.1:${LAN_PORT},localaddr=127.0.0.1" -device "virtio-net-pci,netdev=lan,mac=52:54:00:9c:2${n}:01,bootindex=0")
  args+=(-netdev "user,id=wan" -device "virtio-net-pci,netdev=wan,mac=52:54:00:9c:2${n}:02,romfile=")
  args+=(-drive "file=$disk,if=none,id=hd,format=qcow2,discard=unmap" -device "virtio-blk-pci,drive=hd,bootindex=1")
  while IFS= read -r a; do args+=("$a"); done < <(tpm_args "pc$n")
  launch_vm "$name" "${args[@]}"
  log "PC $n is on. Follow it under New PCs on http://127.0.0.1:18443/manage/"
}
