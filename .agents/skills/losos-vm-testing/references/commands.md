# Commands — install phase and disk-only phase, per hypervisor

Conventions: `$ISO` is the installer ISO (plain or closure, labelled),
`$W` is a fresh per-cell work directory that holds the disk, NVRAM,
TPM state and logs. One work directory per cell; never reuse a TPM
state dir or OVMF_VARS across cells. Sizes are starting points from
the matrix, not constants of nature.

Every hypervisor follows the same rhythm:

1. Create the empty disk (and, for a wipe-check, write a marker).
2. Power on with ISO attached; answer the firmware menu to match the
   firmware that booted (or let 30 s autodetect — deliberately).
3. Wait for the installer's “done” screen. Power off cleanly.
4. Detach/eject the ISO. Change nothing else.
5. Boot the disk alone; probe from the host; reboot; boot again.

---

## 1. QEMU (raw)

The runner script encodes both cells below; expand it by hand when a
cell needs a device the script does not model.

```sh
# scripts/run-qemu.sh --mode best --phase install --iso "$ISO" --workdir "$W"
# scripts/run-qemu.sh --mode best --phase disk    --workdir "$W"   # ISO gone, all else identical
# scripts/run-qemu.sh --mode worst --phase install --iso "$ISO" --workdir "$W"
# scripts/run-qemu.sh --mode worst --phase disk    --workdir "$W"
# add --dry-run to print the command without running it
```

Best case, spelled out:

```sh
mkdir -p "$W/tpm"
qemu-img create -f qcow2 "$W/disk.qcow2" 64G
cp /usr/share/edk2-ovmf/x64/OVMF_VARS.4m.fd "$W/OVMF_VARS.fd"   # per-VM NVRAM; the master stays pristine
swtpm socket --tpmstate dir="$W/tpm" --ctrl type=unixio,path="$W/tpm/sock" \
  --tpm2 --daemon
qemu-system-x86_64 \
  -machine q35,accel=kvm -cpu host -m 8192 -smp 4 \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/usr/share/edk2-ovmf/x64/OVMF_CODE.4m.fd \
  -drive if=pflash,format=raw,unit=1,file="$W/OVMF_VARS.fd" \
  -chardev socket,id=chrtpm,path="$W/tpm/sock" \
  -tpmdev emulator,id=tpm0,chardev=chrtpm -device tpm-tis,tpmdev=tpm0 \
  -drive file="$W/disk.qcow2",if=virtio,format=qcow2 \
  -drive file="$ISO",media=cdrom,readonly=on \
  -nic user,model=virtio-net-pci,hostfwd=tcp::8080-:80,hostfwd=tcp::8443-:443 \
  -serial file:"$W/serial-install.log"
# phase 2: same command minus the cdrom -drive line. TPM socket env is
# still needed: restart swtpm on the same state dir if it died with the
# phase-1 QEMU, and keep the same OVMF_VARS.fd.
```

Notes:

- Firmware paths differ by distro (also try
  `/usr/share/OVMF/x64/OVMF_*.4m.fd`, `/usr/share/edk2-ovmf/x64/…`,
  or a Nix store `OVMF.fd` pair — the closure runner in
  `nix/disk-images.nix` is the in-repo example). `preflight.sh`
  lists what it found. Secure Boot firmware is
  `OVMF_CODE.secboot.*`; use it only for the Secure Boot cell.
- `accel=kvm` (best) fails loud without KVM. `accel=kvm:tcg` would
  silently become a TCG run; that is a different cell, name it.
- User-mode networking puts the host at `10.0.2.2` as seen by the
  guest, which the LAN-only guard admits (10/8). Loopback inside the
  guest is denied by design — probe the host forwards instead.
- `-serial file:` captures the console but not the graphical splash.
  For screenshots use a window/VNC display, or the monitor:
  `screendump <file.ppm>` over `-monitor unix:…` / QMP. Screenshot +
  serial log together are the evidence pair.
- BIOS worst case: drop the pflash drives and swtpm, use
  `-machine pc,accel=tcg -cpu max -m 2048 -smp 2`, IDE disk
  (`if=ide`), `model=e1000`. SeaBIOS boots the stick as BIOS, so the
  installer takes GRUB; answer the menu accordingly.

## 2. libvirt (virt-install / virsh)

Defaults are not best case: plain `virt-install` picks a
`pc-i440fx` machine and an `e1000` NIC. Set every axis.

Best case (pick a URI and *name it in the report*):

```sh
virt-install \
  --connect qemu:///system \
  --name losos-best --machine q35 \
  --memory 8192 --vcpus 4 --cpu host \
  --os-variant none \
  --disk path="$W/disk.qcow2",size=64,format=qcow2,bus=virtio \
  --cdrom "$ISO" \
  --network network=default,model=virtio \
  --tpm backend.type=emulator,backend.version=2.0,model=tpm-crb \
  --boot uefi
```

(Validate your exact flags with `--dry-run --print-xml` first; the
result should show `machine="q35"`, `<os firmware="efi">`, virtio
target/model and the emulator TPM. `--boot uefi` is the spelling on
virt-install 5.x. `tpm-crb` is the model the proven `losos-kvm`
domain on the reference host uses; `tpm-tis` also enrols fine.)

Two things the dry run will not tell you:

- **System guests cannot read your home.** `qemu:///system` runs QEMU
  as `libvirt-qemu`; an ISO and disk under `~/` fail with permission
  errors that look like a broken install. Put them in
  `/var/lib/libvirt/images/` (the reference host keeps a second ISO
  copy there for exactly this), or use the session URI and name it.
- **Pin the firmware instead of trusting autoselection** when it
  matters: the proven domain sets `<loader>/usr/share/edk2/x64/OVMF_CODE.4m.fd</loader>`
  (non-SecureBoot) with a per-domain `<nvram>` cloned from
  `OVMF_VARS.4m.fd` under `/var/lib/libvirt/qemu/nvram/`. Autoselected
  firmware is fine for a smoke cell; pinned firmware is reproducible.

Phase 2/3 (ISO out, everything else untouched):

```sh
virsh -c qemu:///system shutdown losos-best   # ACPI; if the guest ignores it, virsh destroy after install is done
virsh -c qemu:///system domblklist --details losos-best   # find the cdrom device name
virsh -c qemu:///system change-media losos-best <cdrom-dev> --eject
virsh -c qemu:///system start losos-best
virsh -c qemu:///system console losos-best    # Ctrl-] to detach; log with --stream via virtlogd or script(1)
```

Guest address: `virsh -c <uri> net-dhcp-leases default` on NAT, or
the LAN IP on a bridged network (only bridged resolves `.local`).
There are no port-forwards in libvirt NAT — probe the guest IP
directly. Snapshots: `virsh snapshot-create-as losos-best pre-install`
needs a qcow2 disk (internal snapshots) — take it in phase 1, before
first power-on if you want the empty-disk state back.

Worst case: same skeleton with `--virt-type qemu` (TCG),
`--disk bus=ide`, `--network network=default,model=e1000`, no
`--tpm`, and BIOS boot (omit `--boot uefi`; `--machine pc` optional).
Session URI (`qemu:///session`) works without the system daemon but
has no networks until a `default` network is defined for it — check
`virsh -c qemu:///session net-list --all` in preflight, or the guest
boots with no address and the installer waits forever.

## 3. VirtualBox (VBoxManage)

Gate first: `lsmod | grep vboxdrv`. If the module is not loaded, no
VBox command will start a VM (`sudo /sbin/vboxconfig` rebuilds it for
the running kernel; that is a host fix, possibly needing a password
and possibly failing on a custom kernel — HOST-BLOCKED until it
loads). Version on the reference host: 7.2.x, no extension pack
(check `VBoxManage list extpacks`; USB 3 and some NIC types need it,
SATA/NVMe/virtio-scsi storage controllers do not).

Best case:

```sh
VBoxManage createvm --name losos-best --ostype Linux26_64 --basefolder "$W" --register
VBoxManage modifyvm losos-best \
  --firmware efi --chipset ich9 --firmware-boot-menu messageandmenu \
  --tpm-type 2.0 \
  --memory 8192 --cpus 4 \
  --hwvirtex on --nested-hw-virt off --nested-paging on \
  --usb-ohci on --usb-ehci off --usb-xhci off \
  --boot1 dvd --boot2 disk
VBoxManage storagectl losos-best --name SATA --add sata --controller IntelAhci --bootable on
VBoxManage createmedium disk --filename "$W/disk.vdi" --size 65536 --format VDI
VBoxManage storageattach losos-best --storagectl SATA --port 0 --device 0 --type hdd --medium "$W/disk.vdi"
VBoxManage storageattach losos-best --storagectl SATA --port 1 --device 0 --type dvddrive --medium "$ISO"
VBoxManage modifyvm losos-best \
  --nic1 nat --nictype1 virtio \
  --natpf1 "web,tcp,,8080,,80" \
  --natpf1 "webs,tcp,,8443,,443"
VBoxManage startvm losos-best
# phase 2/3:
VBoxManage controlvm losos-best poweroff        # after install completes
VBoxManage storageattach losos-best --storagectl SATA --port 1 --device 0 --type dvddrive --medium emptydrive
VBoxManage modifyvm losos-best --boot1 disk --boot2 none
VBoxManage startvm losos-best
VBoxManage controlvm losos-best screenshotpng "$W/console.png"
VBoxManage snapshot losos-best take pre-install   # take BEFORE first power-on on the empty disk
```

Notes:

- `--tpm-type` accepts `none | 1.2 | 2.0 | host | swtpm` (7.2). The
  built-in `2.0` TPM (libtpms-backed) keeps its state in the VM
  folder; unregistering/deleting the VM deletes it. Changing
  `--tpm-type` after install changes the machine the key was sealed
  to. If your version rejects `2.0`, the VM installs in keyfile mode
  — that is a different cell; say so instead of accepting it silently.
- USB EHCI/xHCI need Oracle's Extension Pack (PUEL; install is
  interactive, `VBoxManage list extpacks` shows whether it is there).
  The reference host runs OHCI-only on purpose — TPM 2.0, SATA/NVMe
  and NAT do not need the pack. Nested hardware virtualisation stays
  off unless the cell is specifically about running guests inside
  the LosOS guest.
- Storage controllers you may attach: `--add sata --controller
  IntelAhci`, `--add nvme --controller NVMe`, `--add virtio-scsi
  --controller VirtioSCSI`, `--add scsi --controller LSILogic |
  LSILogicSAS`. Each is a legitimate worst/best variant; keep the
  controller identical between phases.
- NAT gives port forwards (above) but no mDNS: probe
  `http://127.0.0.1:8080`. Bridged (`--nic1 bridged --bridgeadapter1
  <iface>`) gives a LAN address and `.local`, at the cost of the
  host's LAN — name which you used.
- No guest additions in the appliance: no `guestcontrol`, no shared
  folders, no clipboard magic. Screenshot + host-side HTTP only.

## 4. VMware Workstation (vmrun + .vmx)

Edit the `.vmx` only while the VM is powered off; back it up first
(`cp vm.vmx vm.vmx.bak`). `vmrun` cannot reconfigure a running VM,
and editing a running VM's `.vmx` is how a test rig corrupts itself.

Best case (from an existing VM shell or by hand):

```ini
firmware = "efi"
vtpm.present = "TRUE"
scsi0.present = "TRUE"
scsi0.virtualDev = "pvscsi"
ethernet0.present = "TRUE"
ethernet0.virtualDev = "vmxnet3"
ethernet0.connectionType = "nat"
sata0:1.deviceType = "cdrom-image"
sata0:1.fileName = "/absolute/path/to/installer.iso"
sata0:1.present = "TRUE"
```

Enabling a vTPM makes Workstation encrypt the VM. That encrypted VM
is the machine: cloning the files to another host (or stripping the
encryption) does not carry the TPM with it.

```sh
VM="$W/losos.vmx"
# Create the disk in the Workstation GUI so its adapter matches scsi0.virtualDev,
# or: vmware-vdiskmanager -c -s 64GB -a lsilogic -t 0 "$W/disk.vmdk"  (lsilogic cell only)
vmrun -T ws snapshot "$VM" pre-install   # VM must be off; needs a disk type the controller accepts
vmrun -T ws start "$VM" nogui
vmrun -T ws captureScreen "$VM" "$W/console-install.png"        # where supported
vmrun -T ws stop "$VM" hard                                     # only after install prints done; soft needs Tools (absent)
# phase 2: power off, then in the .vmx set  sata0:1.present = "FALSE"  (keep the ISO line for phase 1 re-runs)
vmrun -T ws start "$VM" nogui
```

Notes:

- Controller spellings for `scsi0.virtualDev`: `lsilogic` (parallel,
  worst-case trap), `lsilogicsas` (SAS), `pvscsi` (best), plus NVMe
  as a separate `nvme0` device. The installed initrd must see the
  disk in phase 2 — that is the cell.
- NIC spellings: `e1000` (wizard default), `vmxnet3` (best),
  `e1000e`. NAT guest addresses come from VMware's DHCP:
  `/etc/vmware/vmnet8/dhcpd/dhcpd.leases`. NAT port-forwards live in
  `/etc/vmware/vmnet8/nat/nat.conf` under `[incomingtcp]` and need a
  vmnet restart to apply — heavier than reading the lease; do
  whichever you document.
- The common rig failure is a stale `sata0:1.fileName` pointing at a
  since-rebuilt `result/…` path. `vmrun start` then fails or boots
  to nothing before LosOS exists. `ls -l` every path in the `.vmx`
  during preflight.
- A VM that is already running (see `vmrun -T ws list`) holds locks
  on its `.vmx`/`.vmdk`. Never edit, snapshot-copy or
  `vmware-vdiskmanager` a locked disk; stop the VM or clone it while
  off.

## Probing (all hypervisors)

```sh
scripts/probe-box.sh http://127.0.0.1:8080 https://127.0.0.1:8443    # NAT forwards
scripts/probe-box.sh http://192.168.122.57 http://192.168.121.20:443 # libvirt NAT / bridged LAN IP (scheme added if missing)
curl -sk http://<addr>/setup/state.json
```

Expected: 80 → wizard/admin (200; JSON at `/setup/state.json`),
443 → same site over the box's self-signed cert (curl `-k`; verify
the fingerprint against `/setup/state.json` if you are being strict),
22 → closed. A 403 on `/` from a host forward means your forward
landed the request on loopback somehow — recheck the network mode
before calling it a LosOS result.
