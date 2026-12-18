# One installed appliance as a NixOS test node: the `install` module list
# with only what a test VM cannot provide swapped out (disko/LUKS, a TPM and
# GPU, NetworkManager). Used by boot-units.nix and edgeless-mesh.nix.
{ self }:

let
  # Keep the appliance's tmpfs/impermanence model. Only /nix is removed from
  # the persisted set because qemu-vm.nix supplies that store over virtiofs.
  lososPersistence = (import ../../modules/impermanence.nix).losos.common.impermanence;
  persistedDirs = builtins.filter (d: d != "/nix") lososPersistence.directories;

in
name:
{ lib, pkgs, ... }:
{
  imports = self.nixosConfigurations.install._module.args.modules ++ [
    (import ./virtiofs.nix pkgs)
  ];

  # defaults.nix takes the flake as an argument, as it does on the box.
  _module.args.self = self;
  losos.hostName = lib.mkForce name;

  # Under TCG the whole appliance can take udev past the driver's five
  # minutes for the serial port, and the test shell needs that port.
  # The same for a start: Synapse alone took over five minutes there.
  systemd.settings.Manager = {
    DefaultDeviceTimeoutSec = lib.mkForce 1200;
    DefaultTimeoutStartSec = lib.mkForce 1800;
  };

  # VM-only adaptations. All cloud, daemon, identity, TLS, nginx,
  # hardening and persistence modules above stay in force.
  losos.tpm.enable = false;
  losos.gpu.enable = lib.mkForce false;
  networking.networkmanager.enable = lib.mkForce false;
  disko.enableConfig = false;
  boot.initrd.luks.devices = lib.mkForce { };
  boot.initrd.secrets = lib.mkForce { };

  environment.persistence."/persist" = lib.mkForce {
    inherit (lososPersistence) hideMounts files;
    directories = persistedDirs;
  };

  virtualisation = {
    memorySize = 4096;
    cores = 2;
    # qemu-img grows these qcow2 disks on demand.
    diskSize = 8192;
    # Vlan 77 also lets the optional presenter demo attach vde-tap77
    # without colliding with a typical 192.168.1.0/24 home network.
    vlans = [ 77 ];
    fileSystems."/" = lib.mkForce {
      device = "tmpfs";
      fsType = "tmpfs";
      options = [ "mode=755" ];
    };
    fileSystems."/persist" = lib.mkForce {
      device = "/dev/vda";
      fsType = "ext4";
      neededForBoot = true;
    };
  };

  # disko formats the real /persist with ext4's encrypt feature. Keep
  # fscrypt's real lock/unlock units working on the plain VM disk too.
  boot.initrd.systemd.initrdBin = [ pkgs.e2fsprogs ];
  boot.initrd.systemd.services.losos-test-persist = {
    description = "Give /persist the encrypt feature";
    wantedBy = [ "initrd.target" ];
    after = [ "dev-vda.device" ];
    requires = [ "dev-vda.device" ];
    before = [
      "sysroot-persist.mount"
      "systemd-fsck@dev-vda.service"
    ];
    unitConfig.DefaultDependencies = false;
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    script = ''
      if ! features=$(tune2fs -l /dev/vda 2>/dev/null); then
        mkfs.ext4 -q -O encrypt /dev/vda
      else
        case "$features" in
          *"Filesystem features:"*" encrypt"*) ;;
          *) tune2fs -O encrypt /dev/vda ;;
        esac
      fi
    '';
  };

  # nixos-install creates this source on hardware. A fresh test disk needs
  # it before impermanence's early /var bind mount.
  boot.initrd.systemd.services.losos-test-persist-dirs = {
    description = "Seed /persist for the appliance's early bind mounts";
    wantedBy = [ "initrd.target" ];
    requires = [ "sysroot-persist.mount" ];
    after = [ "sysroot-persist.mount" ];
    before = [ "sysroot-var.mount" ];
    unitConfig.DefaultDependencies = false;
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    script = "mkdir -p /sysroot/persist/var";
  };
}
