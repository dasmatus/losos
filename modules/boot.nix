# Bootloader and initrd. The LUKS unlock method for /persist is decided in
# disko.nix; this module provides the initrd infrastructure both paths need
# (systemd stage 1 + TPM2 support) and the keyfile secret for the keyfile path.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  useTpm = config.losos.tpm.enable;
  bios = config.losos.bios;
in
{
  # GRUB on either firmware. UEFI: GRUB in the ESP, with a firmware boot
  # entry and a copy at the removable path (below). Legacy BIOS
  # (losos.bios): GRUB written to the first target drive, whose BIOS boot
  # partition disko.nix creates. /boot is the same vfat partition either
  # way, which is also where GRUB keeps the environment block that boot
  # assessment counts tries in (modules/boot-assessment.nix): GRUB can
  # write it there, and could not on LUKS or LVM.
  boot.loader.grub = {
    enable = true;
    efiSupport = !bios;
    devices = lib.mkDefault (
      if bios then [ (builtins.head config.losos.targetDrives) ] else [ "nodev" ]
    );
    # Firmware that forgets its boot entries (a cleared CMOS, a board that
    # keeps only the removable path) still finds GRUB at
    # EFI/BOOT/BOOTX64.EFI. grub-install writes its image only when GRUB
    # itself changes, so the copy is refreshed on every install.
    extraInstallCommands = lib.mkIf (!bios) ''
      grub_efi=${config.boot.loader.efi.efiSysMountPoint}/EFI/${config.system.nixos.distroName}-boot/grubx64.efi
      removable=${config.boot.loader.efi.efiSysMountPoint}/EFI/BOOT/BOOTX64.EFI
      if [ -e "$grub_efi" ] && ! ${pkgs.diffutils}/bin/cmp -s "$grub_efi" "$removable"; then
        ${pkgs.coreutils}/bin/mkdir -p "''${removable%/*}"
        ${pkgs.coreutils}/bin/cp "$grub_efi" "$removable.tmp"
        ${pkgs.coreutils}/bin/mv "$removable.tmp" "$removable"
      fi
    '';
  };
  boot.loader.efi.canTouchEfiVariables = !bios;

  # The menu keeps the last five generations (losos.common.updates.generations,
  # set in updates.nix): the ESP is 500 MiB (disko.nix) and every nightly
  # rebuild that lands a new linuxPackages_latest kernel copies a kernel and
  # an initrd into it.

  # Latest upstream kernel. The losos appliance runs on repurposed mini-PCs
  # whose NVMe/Wi-Fi/sleep hardware quirks are fixed fastest in mainline, so
  # track linuxPackages_latest rather than the nixpkgs default LTS. The
  # auto-upgrade flake (updates.nix) advances the system — and nixpkgs with
  # it — so this stays current without manual bumps. Scoped to the appliance
  # (boot.nix is only imported by the `install` system); the installer ISO
  # and the edge VPS keep the nixpkgs default kernel.
  boot.kernelPackages = pkgs.linuxPackages_latest;

  # CPU microcode, loaded before the kernel starts. Several of the side-channel
  # mitigations modules/hardening.nix asks for need newer microcode than an
  # old mini-PC's last BIOS carries. Both, since one image installs on either.
  hardware.cpu.intel.updateMicrocode = true;
  hardware.cpu.amd.updateMicrocode = true;

  # systemd stage 1 is a hard prerequisite for TPM2-based LUKS unlock, and
  # also gives us clean crypttab handling for the keyfile path.
  boot.initrd.systemd.enable = true;
  boot.initrd.systemd.tpm2.enable = useTpm;

  # /persist sits on a LUKS volume that sits on an LVM logical volume
  # (disko.nix pools losos.targetDrives into `persist-vg`). With systemd stage
  # 1 the VG must be activated *before* cryptsetup looks for
  # /dev/persist-vg/persist. `services.lvm.enable` turns on lvm2 at runtime
  # and — because we use systemd initrd — `boot.initrd.services.lvm.enable`
  # defaults true, which adds lvm2 to the initrd and activates VGs early.
  # disko's lvm_vg type only adds kernel modules, not this service, so this
  # line is load-bearing.
  services.lvm.enable = true;

  # dm_mod is the device-mapper base (LVM + LUKS both sit on it); dm-snapshot
  # is pulled in by disko's lvm_vg config but we list it explicitly to be safe.
  # tpm_tis must be in the initrd for the TPM2 token to be readable early.
  #
  # The virtio entries are what lets the *installed* system boot inside a VM.
  # Without them the ISO installs fine (the live medium carries nixpkgs'
  # full installer module set) and the first boot from disk then times out
  # in stage 1 on "waiting for device /dev/persist-vg/persist" and drops to
  # an emergency shell that no one can log in to, because the initrd has no
  # driver for the virtio disk the volume group lives on. Found by recording
  # a real install-and-reboot under QEMU/SeaBIOS; nix/tests/install.nix never
  # sees it because its boot leg stops at GRUB. Real mini-PCs never load
  # these, so they cost nothing there, and a VM is a supported way to try
  # this system without putting a box on a network.
  #
  # The same trap, with VMware. Its default Workstation disk controller is
  # "lsilogic" (LSI Logic Parallel, PCI 1000:0030), whose driver is mptspi;
  # the other two adapters it offers are "lsilogicsas" (1000:0072, mpt3sas)
  # and PVSCSI (15AD:07C0, vmw_pvscsi). None was listed, so a VM installed
  # from the ISO (the live medium has every driver) rebooted into an initrd
  # that could not see its own disk: stage 1 waited for
  # /dev/persist-vg/persist until the device timed out and fell into the
  # locked emergency shell. All three are listed here so every controller
  # VMware offers for a virtual disk is reachable from stage 1, exactly as
  # virtio already was for QEMU.
  boot.initrd.availableKernelModules = lib.optional useTpm "tpm_tis" ++ [
    "dm_mod"
    "dm-snapshot"
    "xhci_pci"
    "ahci"
    "nvme"
    "usb_storage"
    "sd_mod"
    "virtio_pci"
    "virtio_blk"
    "virtio_scsi"
    "mptspi"
    "mpt3sas"
    "vmw_pvscsi"
  ];

  # The keyfile path's initrd secret and the TPM2 path's crypttab token are
  # set in disko.nix (losos.common.disko.persist.encryption.unlock).

  # impermanence bind-mounts from /persist, so /persist must be mounted before
  # the sysroot is populated. losos.common.impermanence marks it too; this
  # line keeps it for the tests that import boot.nix without impermanence.
  fileSystems."/persist".neededForBoot = true;
}
