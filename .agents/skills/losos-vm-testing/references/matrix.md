# LosOS VM test matrix — best case, worst case, and one axis at a time

A cell is one hypervisor with every axis set deliberately. Start from
a best-case cell and build worst cases by degrading **one** axis.
Two degraded axes are permissible when the second is forced by the
hypervisor (say so in the report); three or more makes the cell a
smoke test whose failures cannot be attributed.

## Axes

| Axis | Best case | Worst case | Failure signature when it bites |
|---|---|---|---|
| Firmware | UEFI: OVMF (QEMU/libvirt), `--firmware efi` (VBox), `firmware = "efi"` (VMware) → systemd-boot | Legacy BIOS → SeaBIOS/GRUB path (`losos.bios`, supported mainly for VM testing) | UEFI target chosen from a BIOS-booted stick → installer refuses *before* touching disks (correct behaviour, not a hang). BIOS target on a UEFI-only firmware → no boot entry at all. |
| Secure Boot | Off for the installed box (its loader is unsigned). For the *medium*: enrolled LosOS cert, or off | Enforcing firmware, cert not enrolled | Firmware shows “Access Denied” (OVMF) or silently skips the stick. Classify EXPECTED-FAIL for the medium, and never “fix” it by leaving SB on for the installed system. |
| Acceleration | KVM / hardware virtualisation, set explicitly (`accel=kvm`, libvirt `type="kvm"`, `--hwvirtex on`) | TCG / software emulation (`accel=tcg`, libvirt `--virt-type qemu`, VBox interpreter) | Install and first boot stretch to ~40 min each; default test timeouts fire first. Slow-but-correct is a PASS with the budget noted. |
| TPM / unlock | Emulated TPM 2.0, **same state dir for install and every boot** → key sealed with `systemd-cryptenroll --tpm2-device=auto`, no PCR binding | No TPM visible (`--no-tpm` semantics) → keyfile baked into initrd on the unencrypted ESP | No-TPM worst still boots everywhere; report must say `unlock: keyfile`. Catastrophic variant: TPM at install, state reset/absent later → unlock prompt on a shell-less box = bricked VM. That is a test-rig error, not a LosOS failure. |
| Disk controller | virtio-blk/scsi (QEMU, libvirt), SATA AHCI/NVMe/virtio-scsi (VBox), PVSCSI/NVMe (VMware) | IDE (QEMU/VBox), VMware LSI Logic parallel (`lsilogic` → `mptspi`), LSI SAS (`lsilogicsas` → `mpt3sas`) | The classic: ISO installs fine (live medium has all drivers), first disk-only boot stalls in stage 1 waiting for `/dev/persist-vg/persist` and falls into the locked emergency shell. `modules/boot.nix` lists virtio, ahci, nvme, `mptspi`, `mpt3sas`, `vmw_pvscsi`; each controller VMware offers deserves one phase-2 boot. |
| NIC | virtio-net / vmxnet3; NAT with DHCP+DNS, or bridged to the LAN | e1000 (fine driver-wise, slower); NAT/host-only with no DNS or no egress | Installer stalls at “waiting for network”/clone step. With the plain ISO that is EXPECTED-FAIL offline; with the closure ISO it must not happen. |
| Resources | ≥4 vCPU, ≥8 GiB RAM, ≥40 GiB disk (minimum from `docs/vm/losos.conf`: 4 GiB / 40 GiB) | 2 vCPU, 2 GiB, 20 GiB disk | Evaluation and `nixos-install` need several GiB and ~6 GiB of closure; watch for OOM kills in the serial log and for the store filling `/persist` (90 % of the VG by default, reserve via Settings → Storage). |
| Console | Graphical console + serial log file | Headless serial-only | The splash is a framebuffer app; serial-only still gets the tty1 text banner (address + steps as text). A firmware-menu answer needs a keyboard — unattended runs rely on the 30 s autodetect, which is also the destructive path: be sure the right disks are attached *before* power-on. |
| Disks attached | One empty virtual disk (≥40 GiB best case) | Smaller disk; or 2–3 empty disks pooled by LVM (the `losos-install-lvm` claim) | Multi-disk cell must show all disks pooled into `persist-vg` (storage pane / installer result), ESP on the first drive only. A removable medium must never be a candidate: detection takes whole, non-removable, unmounted disks >1 GiB. |
| Clock | Host time synced | Host clock far off, or VM started just before 00:07 | The appliance reboots daily at 00:07 (`Persistent=true`) and auto-upgrades at 03:00. A “mystery reboot” during a long TCG install is the timer, not instability. Note wall-clock in the report. |

## The eight cells

### QEMU-BEST-UEFI-TPM (raw `qemu-system-x86_64`)

q35, KVM pinned (`accel=kvm`, fails loud without `/dev/kvm`), OVMF
pflash with a *per-VM copy* of the VARS file, swtpm 2.0 socket with a
persistent state dir, virtio disk, virtio-net user networking with
host forwards 8080→80 and 8443→443, 4 vCPU / 8 GiB / 64 GiB.
`scripts/run-qemu.sh --mode best`. Expected: installer picks UEFI +
TPM, disk-only boots twice unattended, wizard answers on
`http://127.0.0.1:8080`.

### QEMU-WORST-BIOS-TCG-NOTPM (raw QEMU)

`pc` machine, SeaBIOS, `accel=tcg` stated out loud, IDE disk, e1000,
no TPM, 2 vCPU / 2–4 GiB. `scripts/run-qemu.sh --mode worst`.
Expected: GRUB/BIOS + keyfile unlock, install completes inside a
multi-hour budget, HTTP answers on the forward. This is four axes
degraded — treat it as the diagnostic smoke cell; attribute failures
by re-running with single axes restored (its `--mode worst` is a
starting point, not a diagnosis).

### LIBVIRT-BEST-UEFI-TPM

`--machine q35 --boot uefi`, emulator TPM 2.0 (`tpm-crb`), virtio disk
and NIC, KVM domain type, NAT `default` network or a bridge. libvirt
owns the NVRAM copy and swtpm state per domain; deleting the domain
or its state is deleting the machine's TPM. ISO and disk must be
readable by `libvirt-qemu` on the system URI — under
`/var/lib/libvirt/images/`, not `~/` (the proven `losos-kvm` domain on
the reference host pins `OVMF_CODE.4m.fd` explicitly and keeps both
files there). Expected as QEMU-BEST,
except the guest address is the DHCP lease on the libvirt network (or
the LAN IP if bridged — only bridged gives working mDNS `.local`).
Label the URI in the report: `qemu:///system` and `qemu:///session`
are different hosts for test purposes (different networks, state
locations and permissions). On a host where the system daemon socket
is absent, this cell is HOST-BLOCKED — falling back to a session
domain must be reported as a different, named cell.

### LIBVIRT-WORST-BIOS-TCG-NOTPM

Default machine (`pc-i440fx`), BIOS boot, `--virt-type qemu`, IDE
disk, e1000 NIC, no TPM element. Session URI is acceptable *if named*.
Watch for the session trap: no `default` network defined → guest gets
no DHCP lease → installer waits for network forever. That is
HOST-BLOCKED (rig), not EXPECTED-FAIL (LosOS).

### VBOX-BEST-EFI-TPM2

`--firmware efi --chipset ich9 --tpm-type 2.0`, hardware
virtualisation on, SATA-AHCI (or NVMe/virtio-scsi) system disk, NAT
with port forwards 8080→80 / 8443→443, virtio NIC type. UEFI in
VirtualBox wants ICH9; the TPM state lives with the VM. USB stays
OHCI-only unless the Oracle Extension Pack (PUEL) is installed —
none of TPM/SATA/NAT needs it. Expected as
QEMU-BEST via `http://127.0.0.1:8080`. Gate first:
`VBoxManage --version` succeeding is not enough — `vboxdrv` must be
loaded (`lsmod | grep vboxdrv`); without it every start fails before
LosOS is involved.

### VBOX-WORST-BIOS-NOTPM-IDE

`--firmware bios`, `--tpm-type none`, IDE-attached disk, Intel
PRO/1000 (e1000 class) NIC, host-only networking without DHCP, small
RAM. Expected: BIOS/keyfile install *if* the network cell is made
honest (NAT with forwards, or host-only with a DHCP server) — without
egress the plain ISO cannot clone, which is EXPECTED-FAIL, not a
second worst axis stacked silently.

### VMWARE-BEST-EFI-VTPM-PVSCSI

`.vmx` with `firmware = "efi"`, `vtpm.present = "TRUE"` (Workstation
encrypts the VM when a vTPM is enabled — the encrypted VM is the
test machine; do not copy it around expecting it to unlock
elsewhere), `scsi0.virtualDev = "pvscsi"` (or NVMe), `vmxnet3` NIC,
NAT. Expected: UEFI + TPM install, disk-only boots unattended.

### VMWARE-WORST-EFI-LSILOGIC-E1000 (the known trap)

The wizard defaults: `scsi0.virtualDev = "lsilogic"`, e1000, NAT, no
formatting changes. This cell exists because this exact default
rebooted into a stage 1 that could not see its disk until `mptspi`
joined the initrd. A PASS here (disk detached, booted twice) is the
strongest single VMware result. Variants worth their own cells:
`lsilogicsas` (`mpt3sas`) and BIOS firmware (`firmware = "bios"` →
GRUB + keyfile/TPM per the vTPM). There are no VMware Tools in the
appliance: `vmrun` soft power-off, guest IP queries and file copies
from the guest do not work — use `hard` stops after the install has
finished, read the address off the console screenshot or the VMware
DHCP lease file, and verify the ISO path in the `.vmx` still exists
(a `result/…` symlink that has since been rebuilt to something else
makes the VM “not boot” for reasons unrelated to LosOS).

## Expected-fail cells (run them, label them)

| Cell | Setup | Correct outcome |
|---|---|---|
| `*-OFFLINE-PLAIN` | Plain ISO, no egress/DNS | Installer waits for network, touches no disk. EXPECTED-FAIL for install; PASS for “does not destructively guess”. The closure ISO in the same rig must install. |
| `*-SECUREBOOT-UNCERTIFIED` | SecureBoot-enforcing firmware (OVMF secboot), LosOS cert not enrolled | Medium refused (“Access Denied” / skipped). EXPECTED-FAIL. Enrol `EFI/losos/` cert → boots; installed box still needs Secure Boot off. |
| `*-BIOSSTICK-UEFITARGET` | Medium booted via BIOS, UEFI chosen in the 30 s menu (keys 1/2/3) | Installer refuses before touching any disk. EXPECTED-FAIL. |
| `*-TPMSTATE-RESET` | TPM install, then swtpm state dir wiped / vTPM removed | Unlock cannot happen; recovery-code prompt at console. Rig error by construction — run once to prove the failure looks like this, then never again by accident. |
| `*-SMALLDISK` | Disk below closure needs (≪20 GiB) | Install fails on space, screen says why, no half-bootable disk presented as success. |

## Time budgets (declare before you start)

| Run | KVM | TCG |
|---|---|---|
| Plain ISO install (online) | minutes to ~1 h | ~40 min–4 h |
| Closure ISO install | minutes | tens of minutes |
| First boot of installed disk | minutes | as long again |
| Demo QCOW2 boot | minutes | minutes–tens |

If a cell exceeds its budget, the serial log + last screenshot decide
between “still building” and “hung”: report which, with timestamps.
