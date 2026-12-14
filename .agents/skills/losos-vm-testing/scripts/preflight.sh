#!/usr/bin/env bash
# Host gates for LosOS manual VM runs (QEMU / libvirt / VirtualBox / VMware).
# Usage: preflight.sh [installer.iso] [workdir]
# Prints one verdict per hypervisor: USABLE or HOST-BLOCKED (<reason>).
# A HOST-BLOCKED cell is a rig result, not a LosOS result. Fix the gate
# on the host, or record the cell as blocked; never silently swap cells.
set -u

ISO="${1:-}"
WORKDIR="${2:-$PWD}"
say()  { printf '%s\n' "$*"; }
ok()   { printf '  ok      %s\n' "$*"; }
warn() { printf '  warn    %s\n' "$*"; }
bad()  { printf '  blocked %s\n' "$*"; }

say "== tools =="
for t in qemu-system-x86_64 qemu-img swtpm virsh virt-install VBoxManage vmrun ovftool curl; do
  if command -v "$t" >/dev/null 2>&1; then
    ok "$t: $(command -v "$t")"
  else
    warn "$t: not found"
  fi
done
qemu-system-x86_64 --version 2>/dev/null | head -1 | sed 's/^/  ok      /'
VBoxManage --version 2>/dev/null | sed 's/^/  ok      VirtualBox /'
vmware --version 2>/dev/null | sed 's/^/  ok      VMware /'

say "== QEMU (raw) =="
qemu_block=""
if [ ! -e /dev/kvm ]; then
  bad "/dev/kvm missing: KVM cells impossible, TCG only"
  qemu_block="no-kvm"
else
  # A permission/arch gate blocks the open before QEMU configures the guest;
  # a healthy KVM start just sits in -S until timeout kills it (124).
  out=$(timeout 3 qemu-system-x86_64 -machine q35,accel=kvm -display none \
        -serial none -monitor none -S 2>&1)
  rc=$?
  if [ "$rc" = 124 ]; then
    ok "/dev/kvm usable (accel=kvm reached running state)"
  else
    bad "/dev/kvm present but QEMU accel=kvm fails: $out"
    qemu_block="kvm-open-failed"
  fi
fi
ovmf_found=""
for d in /usr/share/edk2-ovmf/x64 /usr/share/OVMF/x64 /usr/share/edk2/x64 /usr/share/edk2/ovmf; do
  [ -d "$d" ] && ovmf_found="$ovmf_found $d"
done
if [ -n "$ovmf_found" ]; then
  ok "OVMF candidates:$ovmf_found"
  ls /usr/share/edk2-ovmf/x64/OVMF*.fd /usr/share/OVMF/x64/OVMF*.fd /usr/share/edk2/x64/OVMF*.fd 2>/dev/null | sed 's/^/    /'
else
  bad "no OVMF firmware found in the usual paths; UEFI cells need one (or a nix-built OVMF.fd pair)"
  qemu_block="${qemu_block:+$qemu_block,}no-ovmf"
fi
command -v swtpm >/dev/null 2>&1 && ok "swtpm present (vTPM cells)" \
  || { bad "swtpm missing: TPM cells need an emulator (or use VBox/VMware/libvirt-managed vTPM)"; qemu_block="${qemu_block:+$qemu_block,}no-swtpm"; }
[ -n "$qemu_block" ] && say "QEMU: HOST-BLOCKED ($qemu_block) — TCG/no-TPM cells may still run; name them as such" \
                    || say "QEMU: USABLE"

say "== exclusive virtualisation (one hypervisor powered on at a time?) =="
if command -v hypervisor-switch >/dev/null 2>&1; then
  hypervisor-switch status 2>&1 | sed 's/^/  ok      /'
else
  ok "no hypervisor-switch found; if VM starts fail with VT-x/AMD-V errors, one module stack owns the extensions"
fi

say "== libvirt =="
for uri in "qemu:///system" "qemu:///session"; do
  if virsh -c "$uri" version >/dev/null 2>&1; then
    ok "$uri reachable"
    virsh -c "$uri" net-list --all 2>/dev/null | sed -n '3,99p' | awk 'NF{print "    net: "$0}'
  else
    bad "$uri NOT reachable ($(virsh -c "$uri" version 2>&1 | head -1))"
  fi
done
say "LIBVIRT: see lines above — a session-only host blocks the system cell, not the test"

say "== VirtualBox =="
if lsmod 2>/dev/null | grep -q '^vboxdrv'; then
  ok "vboxdrv loaded"
  VBoxManage list vms 2>/dev/null | sed 's/^/    vm: /'
  say "VBOX: USABLE"
else
  bad "vboxdrv NOT loaded: no VM can start (sudo /sbin/vboxconfig rebuilds it for the running kernel)"
  say "VBOX: HOST-BLOCKED (vboxdrv)"
fi
VBoxManage list extpacks 2>/dev/null | grep -A2 'Extension Pack' | sed 's/^/    /' | head -4

say "== VMware =="
if command -v vmrun >/dev/null 2>&1; then
  running=$(timeout 10 vmrun -T ws list 2>/dev/null)
  if [ -n "$running" ]; then
    printf '%s\n' "$running" | sed 's/^/  ok      /'
    say "VMWARE: USABLE (note any running VM above: its .vmx/.vmdk are locked)"
  else
    bad "vmrun did not answer: Workstation services may be down"
    say "VMWARE: HOST-BLOCKED (vmrun)"
  fi
else
  say "VMWARE: HOST-BLOCKED (no vmrun)"
fi

say "== installer artefact =="
if [ -z "$ISO" ]; then
  warn "no ISO argument given; pass the installer ISO to check it (existence, size, sha256)"
elif [ ! -f "$ISO" ]; then
  bad "$ISO does not exist (a .vmx/.conf pointing at a rebuilt result/ path fails exactly here)"
else
  ok "$ISO ($(du -h "$ISO" | cut -f1))"
  if [ "${LOSOS_PREFLIGHT_NOHASH:-0}" != 1 ] && command -v sha256sum >/dev/null 2>&1; then
    ok "sha256: $(sha256sum "$ISO" | cut -d' ' -f1)"
  fi
  git -C "$(dirname "$ISO")" rev-parse HEAD >/dev/null 2>&1 \
    && ok "tree at ISO dir: $(git -C "$(dirname "$ISO")" rev-parse --short HEAD)" \
    || warn "ISO dir is not a git tree; record the build commit yourself"
fi

say "== resources =="
df -h "$WORKDIR" 2>/dev/null | tail -1 | sed 's/^/  ok      /'
free -h 2>/dev/null | sed -n '2p' | sed 's/^/  ok      /'
nproc 2>/dev/null | sed 's/^/  ok      cores: /'
for p in 8080 8443; do
  if (exec 3<>"/dev/tcp/127.0.0.1/$p") 2>/dev/null; then
    warn "port $p already listening: NAT-forward cells (QEMU user-net, VBox NAT) will collide"
    exec 3>&- 3<&- || true
  else
    ok "port $p free"
  fi
done
say "done. A blocked gate above is the cell's result until the host changes."
