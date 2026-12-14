---
name: losos-vm-testing
description: Use when testing a LosOS setup, install or boot in a virtual machine outside the NixOS test driver — plain QEMU, QEMU through libvirt/virt-manager, VirtualBox or VMware Workstation — in a best-case configuration (UEFI, KVM, vTPM 2.0, virtio) or a worst-case one (BIOS, TCG/software emulation, no TPM, legacy disk/NIC models, restricted resources or network). Covers installing from the LosOS installer ISO onto a virtual disk and booting the installed disk on its own, per hypervisor.
---

# Testing LosOS in QEMU, libvirt, VirtualBox and VMware

## Context

LosOS is a NixOS appliance: tmpfs root rebuilt every boot, state on an
encrypted `/persist` (LUKS on LVM over every fixed disk), no SSH and no
login shell — the owner gets the admin pages on the LAN and a console
banner showing the address. The installer ISO wipes every fixed disk it
finds, encrypts them, and installs unattended after a 30 s firmware-mode
menu. Unlock is TPM2-sealed where a chip exists, keyfile-in-initrd where
it does not.

That makes a manual hypervisor run different from `nix/tests/` in one
load-bearing way: the NixOS test driver gives the guest a shell and a
backdoor. A QEMU/libvirt/VBox/VMware run has neither. Your evidence is
the screen (splash, tty1 banner, installer steps), the serial log if you
wired one, and the network from the host. Design the run around what
you can actually observe.

Two artefacts are *not* this test, and must be labelled as such:

- `losos-disk-qcow2` (the demo image) boots the product surface with no
  FDE, no TPM, no LVM and no tmpfs root. It never runs the installer. A
  boot of it proves the web surface, never the install path.
- A NixOS VM test (`nix build .#checks.x86_64-linux.losos-iso-install`
  and friends) already covers the offline install, TPM enrolment and
  impermanence under the test driver. Run those too; they do not cover
  real firmware, real hypervisor device models, or this skill's cells.

Per-hypervisor commands: [references/commands.md](references/commands.md).
Cell definitions: [references/matrix.md](references/matrix.md).

## Golden rules

1. **Two phases, always.** Phase 1 installs with the ISO attached.
   Phase 2 boots the installed disk *alone*, ISO detached, on its own
   bootloader — and boots it a second time. The live ISO carries every
   kernel driver; the installed initrd carries only the list in
   `modules/boot.nix`. Booting only from the medium hides exactly the
   failures this skill exists to catch (a stage-1 that cannot see its
   own disk drops to an emergency shell nobody can log into).
2. **The installer wipes disks.** After the firmware menu (30 s, then
   autodetect — unattended), it formats every whole, non-removable,
   unmounted disk over 1 GiB it finds. Snapshot or copy-on-write the
   virtual disk first, and list what is attached before you start power
   on: only sacrificial virtual disks, never a host `/dev/sd*`, never
   the ISO as a fixed disk.
3. **TPM state is part of the machine.** An emulated TPM must be the
   *same* state at install and at every later boot (same swtpm state
   directory, same libvirt domain, same VBox/VMware VM). Deleting or
   resetting it between phases makes the sealed key unreachable by
   design — that is a different machine, and its failure proves
   nothing about LosOS.
4. **Worst case means one axis degraded at a time.** Start from the
   best-case cell and degrade a single axis (firmware, acceleration,
   TPM, disk controller, NIC, resources, network). An
   everything-hostile VM (TCG + BIOS + no TPM + IDE + offline + 2 GiB)
   is a diagnostic smoke cell only: when it fails, it cannot say why.
5. **Classify honestly.** `PASS`, `FAIL` (LosOS), `HOST-BLOCKED` (the
   hypervisor gate failed: no `/dev/kvm`, `vboxdrv` unloaded, no
   libvirt system daemon) and `EXPECTED-FAIL` (documented behaviour:
   offline with the plain ISO, Secure Boot firmware without the LosOS
   certificate enrolled). Never quietly change the cell to make it
   pass — a session libvirt domain is not a system one, and
   `accel=kvm:tcg` falling back to TCG is not a KVM pass.
6. **Absences that are the design are not failures.** No SSH (port 22
   closed), no login shell, and HTTP 403 when you `curl` from inside
   the guest over loopback (the LAN-only guard denies loopback sources
   on purpose) are LosOS working as built. Probe from the host over a
   NAT port-forward or the LAN IP, where the source address is a LAN
   one and the guard admits it.

## Workflow

### 1. Pick the artefact and record it

| Artefact | Network needed | Proves |
|---|---|---|
| Plain installer ISO (`nixosConfigurations.iso…isoImage`) | Yes — clones the flake and builds/substitutes ~5.8 GiB | The owner's install path |
| Closure ISO (`nix build .#losos-disk-iso`) | No — carries closure + mirror | Offline install, *from the commit it was built from* |
| Demo QCOW2 (`.#losos-disk-qcow2`) | No (preinstalled) | Web surface smoke only; label every result DEMO |

Record ISO path, `sha256sum`, and `git rev-parse HEAD` of the tree it
was built from. A closure ISO built from another commit installs
something else, slowly, while looking identical. Pin a copy of the
ISO outside any `nix build` output: never point a hypervisor at a
`result` symlink — every build repoints it, and a VM that boots a
stale initrd path instead of an ISO looks exactly like a LosOS
failure. (On the reference host: `~/vm/losos/losos-installer-full.iso`,
reflink-copied, sha256 recorded in `~/vm/losos/README-hypervisors.md`.)

### 2. Preflight the host

```sh
.agents/skills/losos-vm-testing/scripts/preflight.sh /path/to/installer.iso
```

It reports per hypervisor: usable, or the exact gate that blocks it
(KVM actually openable, OVMF files, `swtpm`, libvirt system/session
reachability and networks, `vboxdrv` loaded, `vmrun` and running VMs,
free disk, ports 8080/8443). Fix `HOST-BLOCKED` gates on the host
(loading a kernel module or starting a daemon is the user's call if
it needs a password) or record the cell as blocked. Do not discover
a missing daemon mid-install.

One host-class gate deserves its own check before any of this: on
machines whose virtualisation extensions are claimed by exactly one
kernel module stack at a time (`kvm_amd` vs `vboxdrv` vs VMware's
`vmmon` on the reference host, switched with `hypervisor-switch
status|kvm|virtualbox|vmware`), modules can co-load but only one
hypervisor can *power on* a VM. A second hypervisor's start failing
with a VT-x/AMD-V error is that gate, not LosOS. Switch deliberately,
stop the other hypervisor's guests first, and name the switch in the
report. The switcher refuses to unload modules under a running
guest, which is the correct behaviour to rely on.

### 3. Pick a cell

From [references/matrix.md](references/matrix.md): one best-case and
one worst-case cell per hypervisor (QEMU, libvirt, VirtualBox,
VMware), plus single-axis cells. Note the cell ID in everything you
write down: `QEMU-BEST-UEFI-TPM`, `VMWARE-WORST-LSILOGIC`, …

### 4. Install (phase 1)

Commands per hypervisor are in
[references/commands.md](references/commands.md); QEMU has a runner:

```sh
scripts/run-qemu.sh --mode best  --phase install --iso <iso> --workdir <dir>
scripts/run-qemu.sh --mode worst --phase install --iso <iso> --workdir <dir>
scripts/run-qemu.sh --mode X     --phase disk    --workdir <dir>   # phase 2 + 3
```

Watch the firmware menu: the choice must match the firmware that
actually booted the medium (a BIOS-booted stick refuses a UEFI target
*before* touching any disk). Note the unlock line the installer
prints — TPM-sealed, or the keyfile warning — that is a result, not
noise. Pre-seed the target disk with a marker partition/file where
the hypervisor allows it, and confirm afterwards that it is gone:
that is your proof the wipe hit the disk you meant.

Budget: KVM installs take minutes to tens of minutes (plain ISO over
a network, building the parts no cache has). TCG takes ~40 minutes
for the install and as long again for first boot (the
`losos-iso-install` test allows 4 h). Do not declare a hang inside
budget, and do not shrink the budget to fit a demo.

### 5. Boot the disk alone, twice (phases 2 and 3)

Detach the ISO, keep *everything else* identical — TPM state, NVRAM
file, disk controller, firmware. Boot once to the console banner /
splash panel showing the IP and `<host>.local`, reboot, and boot
again. The second boot is what catches impermanence gaps, TPM-state
drift and ESP/NVRAM mistakes that appear only when the tmpfs root is
rebuilt and `/persist` is re-unlocked.

### 6. Probe from the host

```sh
scripts/probe-box.sh http://127.0.0.1:8080 https://127.0.0.1:8443
```

Expected on a PASS: HTTP 80 answers the setup wizard / admin pages
(the first page is the wizard, whose first step is trusting the box's
certificate), HTTPS 443 serves with the box's self-signed cert,
`/setup/state.json` returns the box name and fingerprint, port 22 is
closed. Capture a screenshot of the installed box's console at the
same moment — screen and HTTP together are the manual-run evidence.

### 7. Report

Per cell, one block. No block, no claim.

```text
cell:        QEMU-BEST-UEFI-TPM
artefact:    <iso path> sha256:<…> built from <git rev>
host:        <hypervisor version, KVM yes/no, kernel>
result:      PASS | FAIL | HOST-BLOCKED | EXPECTED-FAIL
unlock:      tpm | keyfile (warning shown)
evidence:    <serial log, screenshot, probe output paths>
notes:       <deviations from the appliance, e.g. keyfile mode, demo image>
```

## What "best" and "worst" mean here

| Axis | Best case | Worst case (one at a time) |
|---|---|---|
| Firmware | UEFI (OVMF / libvirt efi / VBox efi / VMware efi), Secure Boot off for the installed box | Legacy BIOS (SeaBIOS/GRUB path — supported for VM testing) |
| Acceleration | KVM / hardware virtualisation, pinned by an explicit accel setting | TCG software emulation, with the time budget to match |
| TPM | Emulated TPM 2.0, same state for every boot | No TPM → keyfile in initrd on ESP (works, inherently insecure, label it) |
| Disk | virtio / PVSCSI / NVMe / SATA-AHCI | IDE, or VMware's default LSI Logic parallel (`mptspi`) |
| NIC | virtio-net / vmxnet3, NAT or bridged with DHCP+DNS | e1000, or host-only/NAT without a route the installer can clone from |
| Resources | ≥4 vCPU, ≥8 GiB RAM, ≥40 GiB disk (installer minimum 4 GiB / 40 GiB) | 2 vCPU / 2 GiB / small disk — expect slowness, watch OOM and closure space |

Hypervisor defaults are *not* best case: libvirt defaults to a
`pc-i440fx` machine with an `e1000` NIC, VMware's wizard defaults to
LSI Logic parallel + `e1000`, VirtualBox defaults to BIOS + IDE.
Set the devices deliberately, in both phases.

## Rationalizations to reject

| Excuse | Why it fails |
|---|---|
| "It booted from the ISO" | The ISO has every driver; the installed initrd is the test. Detach and boot twice. |
| "TCG/KVM fallback will do" | The cell said KVM. A silent fallback changes the cell and hides perf failures. |
| "No TPM in this VM, whatever" | Then it installed in keyfile mode. Say so; the TPM cell is still untested. |
| "Offline failed, LosOS is broken" | The plain ISO clones the flake at install time. Offline is only a cell for the closure ISO. |
| "curl inside the guest gets 403" | Loopback is denied by design (`lanOnly`). Probe from the host. |
| "vmrun/VBoxManage cannot see the guest" | The appliance ships no VMware Tools / guest additions. Read the IP off the console or the DHCP lease. |
| "Secure Boot refused the stick" | Firmware without the LosOS cert enrolled refuses signed media. That is EXPECTED-FAIL, and the installed box needs Secure Boot off anyway. |
| "It worked on the demo qcow2" | The demo has no FDE, TPM, LVM or tmpfs root. It cannot reproduce install or impermanence bugs. |

## Target audience

- **New to the repo**: follow commands.md top to bottom for one
  hypervisor; do not improvise the device list.
- **Familiar**: pick the worst-axis cell your change touches (a boot
  module change owes a VMware controller cell and a QEMU virtio cell).
- **Experienced**: still boot the disk alone, twice, and still write
  the cell block.

## Post-run checklist

- [ ] Artefact (path, sha256, git rev) and DEMO labelling recorded?
- [ ] Preflight run; HOST-BLOCKED gates named, not worked around silently?
- [ ] Phase 1 (install) kept separate from phase 2/3 (disk alone, twice)?
- [ ] TPM state identical in every boot of a TPM cell; firmware mode matches the boot that installed it?
- [ ] Marker disk confirmed wiped (or multi-disk pooling confirmed)?
- [ ] HTTP 80/443 probed from the host, SSH confirmed closed, screenshot + serial log saved?
- [ ] Result classified PASS / FAIL / HOST-BLOCKED / EXPECTED-FAIL, per cell, with evidence paths?
- [ ] Snapshots/COW disks and TPM state kept or deleted *deliberately* (deleting TPM state after a TPM install bricks that VM's unlock)?
