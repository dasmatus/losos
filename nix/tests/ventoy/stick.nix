# A Ventoy stick with one ISO on it, made with Ventoy's own release and its
# own installer script, as a person would make one.
#
# The stick is filled and thinned out first, so the ISO lands in pieces: a
# file copied to a used stick is rarely in one run of sectors, and stage 1
# (modules/ventoy.nix) has to put the pieces back in order.
{ pkgs, iso }:

let
  # nixpkgs' own ventoy is marked insecure for the binaries it bundles. This
  # is the same release and hash, used only inside the test.
  release = pkgs.fetchurl {
    urls = [
      "https://github.com/ventoy/Ventoy/releases/download/v1.1.19/ventoy-1.1.19-linux.tar.gz"
      "https://downloads.sourceforge.net/project/ventoy/v1.1.19/ventoy-1.1.19-linux.tar.gz"
    ];
    hash = "sha256-fqp3X8Xsrvde6BtfDpjJdlYNuOHUAyGQ6o1wFE2h5Kk=";
  };

  # Start the only ISO by itself instead of waiting at Ventoy's menu.
  settings = pkgs.writeText "ventoy.json" (
    builtins.toJSON { control = [ { VTOY_MENU_TIMEOUT = "10"; } ]; }
  );

  vmTools = pkgs.vmTools.override {
    rootModules = [
      "virtio_pci"
      "virtio_mmio"
      "virtio_blk"
      "virtio_balloon"
      "virtio_rng"
      "ext4"
      "virtiofs"
      "crc32c"
      "exfat"
    ];
  };
in
vmTools.runInLinuxVM (
  pkgs.runCommand "ventoy-stick"
    {
      memSize = 2048;
      nativeBuildInputs = [
        pkgs.parted
        pkgs.util-linux
        pkgs.hexdump
      ];
      preVM = ''
        mkdir -p $out
        diskImage=$out/stick.qcow2
        iso=$(echo ${iso}/iso/*.iso)
        size=$(( $(stat -c %s "$iso") * 2 + 2 * 1024 * 1024 * 1024 ))
        ${pkgs.qemu_test}/bin/qemu-img create -f qcow2 "$diskImage" "$size"
      '';
    }
    ''
      tar -xzf ${release}
      cd ventoy-*
      printf 'y\ny\n' | bash ./Ventoy2Disk.sh -I /dev/vda

      mkdir -p /stick
      mount -t exfat /dev/vda1 /stick
      pads=0
      while truncate -s 96M /stick/pad$pads 2>/dev/null; do pads=$((pads + 1)); done
      for pad in $(seq 0 2 $pads); do rm -f /stick/pad$pad; done
      mkdir /stick/ventoy
      cp ${settings} /stick/ventoy/ventoy.json
      cp ${iso}/iso/*.iso /stick/
      ls -l /stick/*.iso
      umount /stick
    ''
)
