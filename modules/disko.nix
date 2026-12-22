# Disk layout, written through losos-project/common's disko module
# (losos.common.disko): every drive in losos.targetDrives becomes a GPT disk with one
# LVM physical volume; all PVs feed a single volume group `persist-vg`, whose
# one logical volume `persist` is LUKS-encrypted ext4 mounted at /persist.
# The first drive additionally carries the ESP. The root is a volatile tmpfs,
# rebuilt from the closure every boot; all durable state lives under /persist
# and is bind-mounted back onto the tmpfs root by impermanence.
#
# Pooling drives via LVM (rather than a single disk) means N scavenged disks of
# any size become one logical volume — the "merge them to an array" step the
# installer performs. There is deliberately no RAID level: this is a
# concatenation, so capacity adds up but any single disk failure loses the
# volume; acceptable for a set-and-forget appliance whose data is also
# pooled across the mesh by Hivemind/Docker Swarm.
#
# The volume is always formatted from the random keyfile the installer
# generates at /etc/keys/persist-keyfile, unattended. What differs by
# losos.tpm.enable is how it is opened at boot:
#   true  -> a TPM2 token the installer enrols right after the format
#            (systemd-cryptenroll, backend/src/installer_io.rs); the keyfile
#            stays only inside /persist as the recovery slot
#   false -> the same keyfile, injected into the initrd (boot.nix)
{
  config,
  ...
}:

let
  useTpm = config.losos.tpm.enable;
  # With Tang servers the chip is one of two Clevis pins (network-unlock.nix)
  # and the header carries no systemd TPM2 token for crypttab to use.
  tpmToken = useTpm && config.losos.tpm.tang == [ ];
in
{
  losos.common.disko = {
    enable = true;
    # One disk entry per target drive, `drive0`, `drive1`, ...: each gives
    # the rest of its space to a physical volume of `persist-vg`, and the
    # first also carries the ESP (500M, /boot) and, with losos.bios, the
    # BIOS boot partition GRUB's core image needs.
    disks = config.losos.targetDrives;
    biosBoot = config.losos.bios;
    # Volatile root: rebuilt from the closure on every boot. The setuid
    # wrappers and /dev are mounts of their own.
    tmpfsRoot = {
      enable = true;
      options = [
        "mode=755"
        "nosuid"
        "nodev"
      ];
    };
    # Kernels and GRUB, read by the firmware; nothing runs from it here.
    esp.mountOptions = [
      "umask=0077"
      "nosuid"
      "nodev"
      "noexec"
    ];

    persist = {
      pool = "lvm";
      volumeGroup = "persist-vg";
      # Not 100%FREE, and the missing slice is the feature.
      #
      # The stack below is ext4 inside LUKS inside this LV, which is exactly
      # the arrangement that grows online: lvextend, cryptsetup resize,
      # resize2fs, none of which need /persist unmounted. With every extent
      # already claimed, none of that is reachable: `lvextend` has nothing
      # to take, so the only way to add space is to open the box and add a
      # disk.
      #
      # That matters because /nix *is* /persist here (impermanence binds
      # /persist/nix over /nix), so the store grows with every generation and
      # the 03:00 unattended rebuild is what runs it out of room, on a
      # machine with no shell to notice from. The unallocated remainder is
      # also what an LVM snapshot needs, which is the only cheap rollback
      # this layout can offer.
      #
      # losos.storage.fillPercent = 100 restores the old behaviour.
      inherit (config.losos.storage) fillPercent;

      encryption = {
        enable = true;
        name = "persist"; # -> /dev/mapper/persist
        # Format-time key, in both modes: the keyfile the installer
        # generated. Nothing is ever typed. On the TPM path the installer
        # then enrols the chip from this same file; on the keyfile path the
        # same file unlocks at boot from the initrd.
        passwordFile = "/etc/keys/persist-keyfile";
        allowDiscards = true;
        # How the initrd opens it:
        #   tpm2    -> the enrolled LUKS2 token via tpm2-device=auto. No
        #              initrd secret: /etc/keys/persist-keyfile exists on this
        #              path too (the recovery slot inside /persist), and a
        #              secret would bake it onto the ESP. nix/tests/
        #              invariants.nix asserts the set is empty.
        #   keyFile -> the same file copied into the initrd as
        #              /crypto_keyfile.bin, never as disko's settings.keyFile,
        #              which disko would format with and which never exists
        #              on the installer.
        #   none    -> losos.tpm.tang: the key file is Clevis's output
        #              (modules/network-unlock.nix), so the token goes too.
        # A key file and tpm2-device= must stay exclusive: systemd-cryptsetup
        # given both reads the file as a sealed TPM2 blob, not as a LUKS key,
        # so "keyfile first, chip second" is not expressible.
        unlock =
          if tpmToken then
            "tpm2"
          else if !useTpm then
            "keyFile"
          else
            "none";
      };

      # ext4, not btrfs, and the choice is load-bearing: fscrypt needs a
      # filesystem that implements it, and btrfs does not (the feature is
      # absent from `mkfs.btrfs -O list-all`). The shared data domain is
      # protected by an fscrypt policy that is locked whenever
      # losos.sharingMyStorage is off, so the filesystem has to support it
      # or that whole layer is unavailable. `-O encrypt` must be set at mkfs
      # time; it cannot be enabled later on a mounted filesystem.
      #
      # The trade against btrfs is real and deliberate: this loses
      # transparent zstd compression and data checksums. Since the LVM pool
      # is a plain concatenation with no RAID, those checksums were the only
      # thing that *detected* single-disk corruption. Mesh replication
      # across the mesh now covers that at a different layer.
      format = "ext4";
      extraArgs = [
        "-O"
        "encrypt"
      ];
      mountpoint = "/persist";
      # The bind mounts over it (/nix, /var, the homes) inherit these. Not
      # noexec: the store is on it.
      mountOptions = [
        "noatime"
        "nosuid"
        "nodev"
      ];
    };
  };

  assertions = [
    {
      assertion = config.losos.targetDrives != [ ];
      message = "losos.targetDrives must list at least one block device.";
    }
  ];
}
