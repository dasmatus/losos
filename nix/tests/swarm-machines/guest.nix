# A guest small enough to boot in software: Linux and busybox on one FAT
# disk, started by SYSLINUX. It shows what a renter's machine would:
#
#   /            "boot N": how often this disk was started
#   /user-data   what cloud-init was given, read from the CIDATA disk
#   /cgi-bin/reach?ADDRESS:PORT   "open" or "closed", as seen from inside
#
# Its power button works, so a clean stop can be told from a kill. `also`
# is a script that runs beside all this (../t3code/guest.nix).
{
  pkgs,
  also ? null,
}:
let
  inherit (pkgs) lib;
  kernel = pkgs.linuxPackages.kernel;
  drivers = [
    "virtio_pci"
    "virtio_blk"
    "virtio_net"
    "af_packet"
    "vfat"
    "nls_cp437"
    "nls_iso8859_1"
    "button"
    "evdev"
  ];
  modules = pkgs.makeModulesClosure {
    kernel = lib.getOutput "modules" kernel;
    firmware = pkgs.emptyDirectory;
    allowMissing = true;
    rootModules = drivers;
  };

  reach = pkgs.writeScript "reach" ''
    #!/bin/sh
    printf 'Content-Type: text/plain\r\n\r\n'
    if nc -w 4 "''${QUERY_STRING%:*}" "''${QUERY_STRING##*:}" </dev/null >/dev/null 2>&1
    then echo open; else echo closed; fi
  '';

  lease = pkgs.writeScript "lease" ''
    #!/bin/sh
    [ "$1" = bound ] || exit 0
    ifconfig "$interface" "$ip" netmask "$subnet"
    route add default gw "$router"
    echo "nameserver $dns" > /etc/resolv.conf
  '';

  off = pkgs.writeScript "off" ''
    #!/bin/sh
    echo "guest: switching off" > /dev/ttyS0
    umount /disk
    poweroff -f
  '';

  init = pkgs.writeScript "init" ''
    #!/bin/sh
    mkdir -p /proc /sys /dev /etc /disk /seed /www/cgi-bin
    mount -t proc proc /proc
    mount -t sysfs sys /sys
    mount -t devtmpfs dev /dev
    exec >/dev/ttyS0 2>&1
    for module in ${toString drivers}; do
      modprobe "$module"
    done
    sleep 2
    mount -t vfat /dev/vda1 /disk
    mount -t vfat -o ro /dev/vdb /seed
    boot=$(( $(cat /disk/boots 2>/dev/null || echo 0) + 1 ))
    echo "$boot" > /disk/boots
    sync
    echo "boot $boot" > /www/index.html
    cp /seed/user-data /www/user-data
    cp /reach /www/cgi-bin/reach
    ifconfig lo up
    ifconfig eth0 up
    udhcpc -i eth0 -s /lease -q
    acpid -d -c /acpi &
    echo "guest: boot $boot is up"
    ${lib.optionalString (also != null) "/also &\n"}exec httpd -f -p 80 -h /www
  '';

  initrd = pkgs.makeInitrdNG {
    compressor = "gzip";
    # Left out, callPackage hands over the package of that name.
    symlinks = { };
    contents = lib.mapAttrsToList (target: source: { inherit source target; }) {
      "/init" = init;
      ${if also == null then null else "/also"} = also;
      "/lease" = lease;
      "/reach" = reach;
      "/acpi/PWRF/00000080" = off;
      "/bin" = "${pkgs.pkgsStatic.busybox}/bin";
      "/sbin" = "${pkgs.pkgsStatic.busybox}/bin";
      "/lib/modules" = "${modules}/lib/modules";
      "/etc/hosts" = pkgs.writeText "hosts" "127.0.0.1 localhost\n";
    };
  };

  config = pkgs.writeText "syslinux.cfg" ''
    DEFAULT guest
    LABEL guest
      LINUX /linux
      INITRD /initrd
      APPEND console=ttyS0 panic=5 mitigations=off init_on_alloc=0 quiet loglevel=4
  '';
in
pkgs.runCommand "machine-guest.qcow2"
  {
    nativeBuildInputs = with pkgs; [
      dosfstools
      mtools
      qemu-utils
      syslinux
      util-linux
    ];
  }
  ''
    truncate -s 128M disk.raw
    echo '2048,,c,*' | sfdisk disk.raw
    dd if=${pkgs.syslinux}/share/syslinux/mbr.bin of=disk.raw conv=notrunc
    truncate -s 127M part.raw
    mkfs.vfat -h 2048 -n GUEST part.raw
    mcopy -i part.raw ${kernel}/bzImage ::linux
    mcopy -i part.raw ${initrd}/initrd ::initrd
    mcopy -i part.raw ${config} ::syslinux.cfg
    syslinux --install part.raw
    dd if=part.raw of=disk.raw bs=512 seek=2048 conv=notrunc
    qemu-img convert -c -O qcow2 disk.raw $out
  ''
