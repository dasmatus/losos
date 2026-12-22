# The installer medium on a Ventoy stick.
#
# Imported by the `iso` system only. Ventoy starts an ISO that lies as a file
# on its stick: it shows the firmware a virtual CD made of the file's sectors,
# and our loader starts from that as from a real one. The virtual CD ends with
# the firmware, though, so the kernel sees a stick with an exFAT partition and
# nothing labelled `LOSOS_INSTALLER`, and stage 1 waits for it forever.
#
# For most distributions Ventoy adds its own hook to the initrd on the way in.
# That still works here under BIOS, where the initrd is a file. Under UEFI it
# is a section of the signed UKI (modules/secure-boot.nix), out of Ventoy's
# reach, so the medium looks for itself: Ventoy leaves the EFI variable
# `VentoyOsParam`, which names the disk, the partition and the file. Stage 1
# mounts that partition read-only and puts a loop device on the ISO, and udev
# finds its label as it would a stick's. Nothing here is trusted: the system
# image is still checked against the signed hash before it is mounted.
#
# The installer wipes every fixed disk that has nothing mounted on it, and a
# USB SSD does not call itself removable, so the stick must look like it is in
# use. Under UEFI the mounted partition sees to that. Under BIOS Ventoy's hook
# maps the ISO with the device mapper and then deletes the device nodes, and
# lsblk skips a device without a node. `losos-ventoy-in-use` puts them
# back before the installer looks. nix/tests/ventoy.nix boots both.
{ config, pkgs, ... }:

let
  variable = "/sys/firmware/efi/efivars/VentoyOsParam-77772020-2e77-6576-6e74-6f792e6e6574";
in
{
  # Every filesystem Ventoy can start an ISO from, and the names in them.
  boot.initrd.availableKernelModules = [
    "exfat"
    "ntfs3"
    "ext4"
    "xfs"
    "udf"
    "vfat"
    "nls_cp437"
    "nls_iso8859-1"
    "nls_utf8"
  ];

  boot.initrd.systemd.services.losos-ventoy = {
    description = "Find the installer's ISO on the Ventoy stick";
    wantedBy = [ "initrd.target" ];
    wants = [ "systemd-udevd.service" ];
    after = [
      "systemd-modules-load.service"
      "systemd-udevd.service"
    ];
    before = [ "initrd-switch-root.target" ];
    unitConfig = {
      DefaultDependencies = false;
      ConditionPathExists = variable;
    };
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    path = [
      pkgs.coreutils
      # The builds the initrd already carries.
      config.boot.initrd.systemd.package.kmod
      config.boot.initrd.systemd.package.util-linux
    ];
    script = ''
      variable=${variable}
      ${builtins.readFile ./ventoy/find-iso.sh}
    '';
  };

  # Ends at once when Ventoy mapped nothing, so on every other boot of the
  # medium. The installer does not start while the stick looks unused.
  systemd.services.losos-ventoy-in-use = {
    description = "Show the Ventoy stick as in use";
    requiredBy = [ "losos-installer.service" ];
    wantedBy = [ "multi-user.target" ];
    before = [ "losos-installer.service" ];
    after = [ "systemd-udev-trigger.service" ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    path = [
      pkgs.lvm2.bin
      pkgs.util-linux
      config.systemd.package
    ];
    script = ''
      dmsetup info ventoy >/dev/null 2>&1 || exit 0
      for _ in {1..30}; do
        # udev removes the nodes once more while it goes through the devices.
        udevadm settle || true
        dmsetup mknodes
        if lsblk --noheadings --raw --output MOUNTPOINTS | grep -qx /iso; then exit 0; fi
        sleep 1
      done
      echo "LosOS: cannot tell the Ventoy stick from the disks to install on; write the ISO straight to a stick" \
        | tee /dev/console
      exit 1
    '';
  };
}
