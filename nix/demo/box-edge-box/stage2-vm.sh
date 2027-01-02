#!/usr/bin/env bash

ovmf_args() {
  local name="$1"
  if [ -z "${OVMF_VARS:-}" ]; then
    printf '%s\n' "-bios"; printf '%s\n' "$OVMF_CODE"
    return 0
  fi
  local vars="$STATE_DIR/${name}-efivars.fd"
  if [ ! -f "$vars" ]; then cp "$OVMF_VARS" "$vars"; chmod 644 "$vars"; fi
  printf '%s\n' -drive "if=pflash,format=raw,unit=0,readonly=on,file=$OVMF_CODE" -drive "if=pflash,format=raw,unit=1,file=$vars"
}

base_args() {
  local name="$1" mem="$2" accel="tcg" cpu="max"
  [ "$KVM" = "1" ] && accel="kvm" && cpu="host"
  local args=(-name "$name" -machine "q35,accel=$accel" -cpu "$cpu" -smp 2 -m "$mem" -device virtio-rng-pci)
  if [ "$KVM" != "1" ]; then
    args+=(-smbios type=11,value=io.systemd.boot.kernel-cmdline-extra=systemd.default_device_timeout_sec=900)
  fi
  printf '%s\n' "${args[@]}"
}

overlay_disk() {
  local base="$1" dest="$2"
  [ -f "$dest" ] && return 0
  "$QEMU_IMG" create -f qcow2 -F qcow2 -b "$(cd "$(dirname "$base")" && pwd)/$(basename "$base")" "$dest" >/dev/null
}

launch_vm() {
  local name="$1"; shift
  local pidfile="$STATE_DIR/${name}.pid"
  local pid; pid="$(read_pid "$pidfile")"
  if alive "$pid"; then log "$name already running"; return 0; fi
  rm -f "$pidfile"
  "$QEMU_SYSTEM" "$@" \
    -display none \
    -serial "file:$STATE_DIR/${name}.log" \
    -qmp "unix:$STATE_DIR/${name}.qmp,server,nowait" \
    -daemonize -pidfile "$pidfile"
  pid="$(read_pid "$pidfile")"
  if ! alive "$pid"; then tail_log "$STATE_DIR/${name}.log" 40; die "$name exited right after starting; see $STATE_DIR/${name}.log"; fi
}

start_dhcp() {
  stop_pid "$STATE_DIR/dhcp.pid"
  local py; py="$(command -v python3 2>/dev/null || true)"
  [ -n "$py" ] || die "python3 is required to run lan-dhcp.py"
  nohup "$py" "$DIR/lan-dhcp.py" "$LAN_PORT" >/dev/null 2>&1 &
  echo $! > "$STATE_DIR/dhcp.pid"
}

# The code the gateway's page asks for at its first setup. Nobody sees the
# VM's screen, so the demo chooses it and puts it in the link.
edge_setup_code() {
  local file="$STATE_DIR/edge-setup-code"
  if [ ! -s "$file" ]; then
    python3 -c 'import secrets; c = [secrets.choice("23456789ABCDEFGHJKMNPQRSTUVWXYZ") for _ in range(8)]; print("".join(c[:4]) + "-" + "".join(c[4:]))' > "$file" || die "could not make the gateway's setup code"
    chmod 600 "$file"
  fi
  cat "$file"
}

start_edge() {
  local disk="$STATE_DIR/edge.qcow2" code; code="$(edge_setup_code)"
  overlay_disk "$(asset_path edge-gateway)" "$disk"
  local args=()
  while IFS= read -r a; do args+=("$a"); done < <(base_args "losos-edge" 2048)
  while IFS= read -r a; do args+=("$a"); done < <(ovmf_args "edge")
  args+=(-drive "file=$disk,if=virtio,format=qcow2,discard=unmap")
  args+=(-netdev "user,id=wan,hostfwd=tcp:127.0.0.1:18443-:8443,hostfwd=tcp:127.0.0.1:19443-:443" -device "virtio-net-pci,netdev=wan,mac=52:54:00:ed:9e:00")
  args+=(-netdev "socket,id=lan,mcast=230.0.0.1:${LAN_PORT},localaddr=127.0.0.1" -device "virtio-net-pci,netdev=lan,mac=52:54:00:ed:9e:01")
  args+=(-smbios "type=11,value=io.systemd.credential:losos.edge-setup-code=$code")
  launch_vm "edge" "${args[@]}"
  log "edge gateway: set it up at http://127.0.0.1:18443/manage/#code=$code (later just /manage/)"
}

box_nets() {
  local n="$1"
  local port=$((18080 + n))
  printf '%s\n' -netdev "socket,id=lan,mcast=230.0.0.1:${LAN_PORT},localaddr=127.0.0.1" -device "virtio-net-pci,netdev=lan,mac=52:54:00:b0:1${n}:01"
  printf '%s\n' -netdev "user,id=host,hostfwd=tcp:127.0.0.1:${port}-:443" -device "virtio-net-pci,netdev=host,mac=52:54:00:b0:1${n}:02"
  if [ -n "$OFFICIAL_EDGE" ]; then
    printf '%s\n' -smbios "type=11,value=io.systemd.credential:losos.edge-url=$OFFICIAL_EDGE"
  fi
}

tpm_args() {
  local n="$1"
  local tpm_dir="$STATE_DIR/tpm${n}"
  local sock="$tpm_dir/swtpm-sock" pidfile="$tpm_dir/swtpm.pid" logf="$tpm_dir/swtpm.log"
  mkdir -p "$tpm_dir"
  local pid; pid="$(read_pid "$pidfile")"
  if alive "$pid" && [ -S "$sock" ]; then :; else
    stop_pid "$pidfile"; rm -f "$sock" "$pidfile"
    "$SWTPM" socket --tpm2 --tpmstate "dir=$tpm_dir" --ctrl "type=unixio,path=$sock" --pid "file=$pidfile" --log "file=$logf" -d || { tail_log "$logf" 40; die "could not start swtpm for $n"; }
    local i
    for i in $(seq 1 50); do pid="$(read_pid "$pidfile")"; if [ -S "$sock" ] && alive "$pid"; then break; fi; if [ "${pid:-0}" -gt 0 ] && ! alive "$pid"; then break; fi; sleep 0.1; done
    pid="$(read_pid "$pidfile")"
    if ! [ -S "$sock" ] || ! alive "$pid"; then tail_log "$logf" 40; die "swtpm for $n did not start"; fi
  fi
  printf '%s\n' -chardev "socket,id=chrtpm,path=$sock" -tpmdev "emulator,id=tpm0,chardev=chrtpm" -device "tpm-tis,tpmdev=tpm0"
}

wait_install() {
  local n="$1" name="$2" disk="$3" started now size last_size=0 quiet=0 warned=0 pid pidfile installer_log tpm_log
  started="$(date +%s)"
  pidfile="$STATE_DIR/${name}.pid"
  installer_log="$STATE_DIR/${name}.log"
  tpm_log="$STATE_DIR/tpm${n}/swtpm.log"
  log "box $n: installer running unattended; watching $disk"
  while true; do
    sleep 10
    size="$(stat -c%s "$disk" 2>/dev/null || echo 0)"
    if [ "$size" = "$last_size" ]; then quiet=$((quiet+1)); else quiet=0; fi
    last_size="$size"
    now="$(date +%s)"
    local elapsed=$(( (now - started) * 1000 ))
    pid="$(read_pid "$pidfile")"
    log "box $n: installing, disk $((size/1048576)) MiB"
    if ! alive "$pid"; then
      if [ "$size" -ge $((64*1024*1024)) ]; then return 0; fi
      tail_log "$installer_log" 40; [ -f "$tpm_log" ] && tail_log "$tpm_log" 40
      die "box $n: installer exited before writing the disk (disk $((size/1048576)) MiB); see $installer_log"
    fi
    if [ "$elapsed" -ge $((150*60*1000)) ]; then die "box $n: installation did not finish in 150 minutes"; fi
    if [ "$size" -ge $((64*1024*1024)) ] && [ "$elapsed" -ge 180000 ] && [ "$quiet" -ge 6 ]; then return 0; fi
    if [ "$warned" = "0" ] && [ "$elapsed" -ge 300000 ] && [ "$size" -lt $((64*1024*1024)) ]; then warned=1; log "box $n: disk is still $((size/1048576)) MiB after 5 minutes; see $installer_log"; fi
  done
}

start_box() {
  local n="$1" disk
  local name="box$n"
  if [ "$MODE" = "light" ]; then disk="$STATE_DIR/${name}-demo.qcow2"; else disk="$STATE_DIR/${name}.qcow2"; fi
  local args=()
  if [ "$MODE" = "light" ]; then
    overlay_disk "$(asset_path demo-disk)" "$disk"
    while IFS= read -r a; do args+=("$a"); done < <(base_args "$name" "$BOX_MEM")
    while IFS= read -r a; do args+=("$a"); done < <(ovmf_args "$name")
    args+=(-drive "file=$disk,if=none,id=hd,format=qcow2,discard=unmap" -device "virtio-blk-pci,drive=hd,bootindex=0")
    while IFS= read -r a; do args+=("$a"); done < <(box_nets "$n")
    launch_vm "$name" "${args[@]}"
  else
    if [ ! -f "$disk" ]; then "$QEMU_IMG" create -q -f qcow2 "$disk" 40G >/dev/null; fi
    if [ ! -f "$STATE_DIR/${name}-installed" ]; then
      while IFS= read -r a; do args+=("$a"); done < <(base_args "$name" "$BOX_MEM")
      while IFS= read -r a; do args+=("$a"); done < <(ovmf_args "$name")
      args+=(-drive "file=$disk,if=virtio,format=qcow2,discard=unmap")
      args+=(-drive "if=none,id=cd,format=raw,readonly=on,media=cdrom,file=$(asset_path installer-iso)" -device "ide-cd,drive=cd,bootindex=0")
      while IFS= read -r a; do args+=("$a"); done < <(tpm_args "$n")
      while IFS= read -r a; do args+=("$a"); done < <(box_nets "$n")
      launch_vm "$name" "${args[@]}"
      wait_install "$n" "$name" "$disk"
      stop_pid "$STATE_DIR/${name}.pid"
      rm -f "$STATE_DIR/${name}.qmp"
      date -Iseconds > "$STATE_DIR/${name}-installed"
      args=()
    fi
    while IFS= read -r a; do args+=("$a"); done < <(base_args "$name" "$BOX_MEM")
    while IFS= read -r a; do args+=("$a"); done < <(ovmf_args "$name")
    args+=(-drive "file=$disk,if=none,id=hd,format=qcow2,discard=unmap" -device "virtio-blk-pci,drive=hd,bootindex=0")
    while IFS= read -r a; do args+=("$a"); done < <(tpm_args "$n")
    while IFS= read -r a; do args+=("$a"); done < <(box_nets "$n")
    launch_vm "$name" "${args[@]}"
  fi
  log "box $n: https://127.0.0.1:$((18080 + n))/"
}

host_mdns_up() {
  [ "$HOST_MDNS" = "1" ] || return 0
  log "--host-mdns tap bridging is not active with the built-in QEMU multicast socket LAN; use http://127.0.0.1:18081/, http://127.0.0.1:18082/ or http://127.0.0.1:18443/ instead. VM-to-VM mDNS works automatically."
}

host_mdns_off() {
  stop_pid "$STATE_DIR/plug2tap.pid"
  local tap="vde-tap77"
  [ -e "/sys/class/net/$tap" ] || return 0
  local ip_bin=""; have ip && ip_bin="$(command -v ip)" || true
  [ -n "$ip_bin" ] || return 0
  if [ "$SU_CMD" = "none" ]; then "$ip_bin" link del "$tap" && log "removed $tap" || true
  elif [ -n "$SU_CMD" ]; then "$SU_CMD" "$ip_bin" link del "$tap" && log "removed $tap" || true
  fi
}

down() {
  host_mdns_off
  for name in box1 box2 pc{1..9} edge dhcp; do stop_pid "$STATE_DIR/${name}.pid"; done
  for n in 1 2 pc{1..9}; do stop_pid "$STATE_DIR/tpm${n}/swtpm.pid"; done
  log "down (disks and images kept in $DIR)"
}

clean() {
  down
  rm -rf "$DIR"
  log "deleted $DIR"
}
