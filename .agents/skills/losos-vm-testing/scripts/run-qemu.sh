#!/usr/bin/env bash
# Run one LosOS QEMU cell in its two phases.
#   --mode best|worst --phase install --iso <iso> --workdir <dir>
#   --mode best|worst --phase disk    --workdir <dir>      (ISO detached)
# --dry-run prints the swtpm/qemu commands without executing them.
# Safety: the disk is always <workdir>/disk.qcow2 created by this script;
# device paths (/dev/...) are refused, because losos-install wipes every
# fixed disk it finds. Snapshot/copy the workdir before phase install.
set -eu

MODE=""; PHASE=""; ISO=""; WORKDIR=""; DRY=0
MEM=""; SMP=""; DISKSIZE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --mode) MODE="$2"; shift 2 ;;
    --phase) PHASE="$2"; shift 2 ;;
    --iso) ISO="$2"; shift 2 ;;
    --workdir) WORKDIR="$2"; shift 2 ;;
    --dry-run) DRY=1; shift ;;
    --memory) MEM="$2"; shift 2 ;;
    --smp) SMP="$2"; shift 2 ;;
    --disk-size) DISKSIZE="$2"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
[ -n "$MODE" ] && [ -n "$PHASE" ] && [ -n "$WORKDIR" ] \
  || { echo "usage: $0 --mode best|worst --phase install|disk [--iso <file>] --workdir <dir> [--dry-run]" >&2; exit 2; }
case "$MODE:$PHASE" in best:*|worst:*) ;; *) echo "bad --mode/--phase: $MODE/$PHASE" >&2; exit 2 ;; esac
case "$WORKDIR" in /*) ;; *) echo "--workdir must be absolute: $WORKDIR" >&2; exit 2 ;; esac
case "$ISO" in /dev/*) echo "refusing device as ISO: $ISO" >&2; exit 2 ;; esac
[ "$PHASE" = install ] && { [ -n "$ISO" ] && [ -f "$ISO" ] || { echo "--phase install needs an existing --iso file" >&2; exit 2; }; }
[ "$PHASE" = disk ] && [ "$DRY" = 0 ] && [ ! -f "$WORKDIR/disk.qcow2" ] \
  && { echo "no $WORKDIR/disk.qcow2: run --phase install first" >&2; exit 2; }

case "$MODE" in
  best)  MEM="${MEM:-8192}"; SMP="${SMP:-4}"; DISKSIZE="${DISKSIZE:-64G}" ;;
  worst) MEM="${MEM:-2048}"; SMP="${SMP:-2}"; DISKSIZE="${DISKSIZE:-40G}" ;;
esac
DISK="$WORKDIR/disk.qcow2"
SERIAL="$WORKDIR/serial-$PHASE.log"
FWD="hostfwd=tcp::8080-:80,hostfwd=tcp::8443-:443"

find_ovmf() {  # echoes "<code> <vars-template>" for the first complete pair
  local d
  for d in /usr/share/edk2-ovmf/x64 /usr/share/OVMF/x64 /usr/share/edk2/x64 /usr/share/edk2/ovmf; do
    if [ -f "$d/OVMF_CODE.4m.fd" ] && [ -f "$d/OVMF_VARS.4m.fd" ]; then
      printf '%s %s\n' "$d/OVMF_CODE.4m.fd" "$d/OVMF_VARS.4m.fd"; return 0
    fi
    if [ -f "$d/OVMF_CODE.fd" ] && [ -f "$d/OVMF_VARS.fd" ]; then
      printf '%s %s\n' "$d/OVMF_CODE.fd" "$d/OVMF_VARS.fd"; return 0
    fi
  done
  return 1
}

args=(-name "losos-qemu-$MODE-$PHASE" -m "$MEM" -smp "$SMP"
      -serial "file:$SERIAL")
if [ "$MODE" = best ]; then
  read -r OVMF_CODE OVMF_VARS_TPL <<EOF
$(find_ovmf || true)
EOF
  [ -n "${OVMF_CODE:-}" ] || { echo "best mode needs OVMF CODE+VARS (see preflight.sh output)" >&2; exit 2; }
  VARS="$WORKDIR/OVMF_VARS.fd"
  TPMDIR="$WORKDIR/tpm"; TPMSOCK="$TPMDIR/sock"
  args+=(-machine q35,accel=kvm -cpu host
         -drive "if=pflash,format=raw,unit=0,readonly=on,file=$OVMF_CODE"
         -drive "if=pflash,format=raw,unit=1,file=$VARS"
         -chardev "socket,id=chrtpm,path=$TPMSOCK"
         -tpmdev emulator,id=tpm0,chardev=chrtpm
         -device tpm-tis,tpmdev=tpm0
         -drive "file=$DISK,if=virtio,format=qcow2"
         -nic "user,model=virtio-net-pci,$FWD")
else
  # Worst-case smoke cell (see matrix.md): BIOS, TCG stated out loud, IDE, e1000, no TPM.
  args+=(-machine pc,accel=tcg -cpu max
         -drive "file=$DISK,if=ide,format=qcow2"
         -nic "user,model=e1000,$FWD")
fi
[ "$PHASE" = install ] && args+=(-drive "file=$ISO,media=cdrom,readonly=on")

if [ "$DRY" = 1 ]; then
  [ "$MODE" = best ] && printf 'swtpm socket --tpmstate dir=%s --ctrl type=unixio,path=%s --tpm2 --daemon\n' "$WORKDIR/tpm" "$WORKDIR/tpm/sock"
  [ ! -f "$DISK" ] && printf 'qemu-img create -f qcow2 %s %s\n' "$DISK" "$DISKSIZE"
  [ "$MODE" = best ] && [ ! -f "$WORKDIR/OVMF_VARS.fd" ] && printf 'cp %s %s\n' "$OVMF_VARS_TPL" "$WORKDIR/OVMF_VARS.fd"
  printf 'qemu-system-x86_64'; printf ' %q' "${args[@]}"; printf '\n'
  exit 0
fi

mkdir -p "$WORKDIR"
if [ "$MODE" = best ]; then
  mkdir -p "$TPMDIR"
  if [ ! -S "$TPMSOCK" ]; then
    swtpm socket --tpmstate "dir=$TPMDIR" --ctrl "type=unixio,path=$TPMSOCK" --tpm2 --daemon
    echo "swtpm started on persistent state $TPMDIR (keep this dir with the VM)"
  fi
  [ -f "$VARS" ] || cp "$OVMF_VARS_TPL" "$VARS"
fi
[ -f "$DISK" ] || qemu-img create -f qcow2 "$DISK" "$DISKSIZE"

echo "cell: QEMU-$MODE-$PHASE  disk: $DISK  serial: $SERIAL"
echo "admin forwards: http://127.0.0.1:8080/  https://127.0.0.1:8443/"
printf 'exec qemu-system-x86_64'; printf ' %q' "${args[@]}"; printf '\n'
exec qemu-system-x86_64 "${args[@]}"
