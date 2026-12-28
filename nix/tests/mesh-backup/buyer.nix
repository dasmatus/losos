# mattbox, the buyer: lososd and the backup units, laid out like the real box
# (tmpfs root, /persist), with the market relay pointed at the edge.
{
  common,
  lososPkgs,
  edgeUrl,
  token,
  tls,
}:
{ lib, pkgs, ... }:
let
  lososPersistence = (import ../../../modules/impermanence.nix).losos.common.impermanence;
  persistedDirs = builtins.filter (dir: dir != "/nix") lososPersistence.directories;
in
{
  imports = [
    common.nixosModules.impermanence
    ../../../modules/options.nix
    ../../../modules/configuration.nix
    ../../../modules/daemon.nix
    ../../../modules/fscrypt.nix
    ../../../modules/backup.nix
  ];

  environment.persistence."/persist" = {
    inherit (lososPersistence) hideMounts files;
    directories = persistedDirs;
  };

  losos.hostName = "mattbox";
  losos.backend.package = lososPkgs.losos-ctl;
  losos.sharingMyStorage = true;
  losos.tpm.enable = false;
  losos.gpu.enable = false;
  networking.networkmanager.enable = lib.mkForce false;
  losos.mdns.enable = lib.mkForce false;

  # The market relay's three settings, which modules/daemon.nix sets
  # from losos.proxy.* on a box behind an edge. The tunnel itself is not
  # what this test is about.
  systemd.services.lososd.environment = {
    LOSOS_REGISTRAR_URL = edgeUrl;
    LOSOS_APPLIANCE_ID = "mattbox";
    LOSOS_PROXY_TOKEN_FILE = "/var/secrets/losos-proxy-token";
  };
  systemd.tmpfiles.rules = [
    "d /var/secrets 0700 root root - -"
    "f /var/secrets/losos-proxy-token 0600 root root - ${token}"
  ];
  security.pki.certificateFiles = [ "${tls}/ca.pem" ];

  environment.systemPackages = [
    pkgs.jq
    pkgs.sqlite
  ];

  virtualisation = {
    memorySize = 2048;
    cores = 2;
    diskSize = 4096;
    fileSystems."/" = lib.mkForce {
      device = "tmpfs";
      fsType = "tmpfs";
      options = [ "mode=755" ];
    };
    fileSystems."/persist" = {
      device = "/dev/vda";
      fsType = "ext4";
      neededForBoot = true;
    };
  };

  # What disko and the installer do on a real box (see erase.nix): ext4
  # with the encrypt feature fscrypt needs, and the directories
  # impermanence binds from.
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
  boot.initrd.systemd.services.losos-test-persist-dirs = {
    description = "Seed /persist with the dirs nixos-install would have made";
    wantedBy = [ "initrd.target" ];
    requires = [ "sysroot-persist.mount" ];
    after = [ "sysroot-persist.mount" ];
    before = [ "sysroot-var.mount" ];
    unitConfig.DefaultDependencies = false;
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    script = "mkdir -p /sysroot/persist/var /sysroot/persist/etc/keys";
  };
}
