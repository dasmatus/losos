# The medium of ../installer-edge.nix. Its module stack is edge-unlock.nix's,
# since the flavor's subject is exactly what that stack realizes: an installer
# whose target is written for the TPM path and whose boot opens through the
# edge. `tangEdge` turns the autorun from the plain installer into the
# edge-prefilled one; the chip (`tpm`) is the only thing that varies.
{
  self,
  offlineFlake,
  edgeUrl,
  tpm,
}:
{ lib, pkgs, ... }:
let
  lososPkgs = self.packages.${pkgs.stdenv.hostPlatform.system};
  formatScript = import ./format-script.nix { inherit self edgeUrl; };
in
{
  imports = [
    # The system the clone evaluates, as in iso-install.nix: too many
    # inodes for virtiofsd's default descriptor limit.
    (import ../virtiofs.nix pkgs)
    self.inputs.common.nixosModules.disko
    ../../../modules/options.nix
    ../../../modules/disko.nix
    ../../../modules/boot.nix
    ../../../modules/network-unlock.nix
    ../../../modules/installer.nix
  ];

  losos.installer.package = lososPkgs.losos-ctl;
  losos.targetDrives = [ "/dev/vdb" ];
  losos.installer.autorun = true;
  losos.installer.tangEdge = true;
  # The medium's edge, which the prefilled `--tang-edge` with no
  # address asks.
  losos.edgeGateway.registrarUrl = edgeUrl;

  disko.enableConfig = false;
  boot.loader.efi.canTouchEfiVariables = lib.mkForce false;
  system.switch.enable = true;

  services.lvm.enable = true;
  environment.systemPackages = with pkgs; [
    clevis
    cryptsetup
    lvm2
    util-linux
  ];

  nix.settings = {
    experimental-features = [
      "nix-command"
      "flakes"
    ];
    substituters = lib.mkForce [ ];
    always-allow-substitutes = true;
  };
  # disko asks for <nixpkgs>, which the real medium names too.
  nix.nixPath = [ "nixpkgs=${self.inputs.nixpkgs}" ];

  virtualisation = {
    # Evaluating the clone disko runs against takes a few GiB, as
    # iso-install.nix says for the same reason.
    memorySize = 6144;
    cores = 2;
    useBootLoader = true;
    useEFIBoot = true;
    # The chip when there is one, and the disk the flavor binds to it and
    # to the edge. The root is a separate drive detection skips
    # (edge-unlock.nix).
    tpm.enable = tpm;
    emptyDiskImages = [ 4096 ];
    # The clone, its checkout and the copy Nix reads take about 3 GB. The
    # boot loader's image is only as big as its files, so the root grows
    # into the rest of the disk at boot.
    diskSize = 24 * 1024;
    fileSystems."/".autoResize = true;
  };
  boot.growPartition = true;

  virtualisation.additionalPaths = [
    formatScript
  ]
  ++ offlineFlake.inputSources;

  losos.installer = {
    inherit (offlineFlake.installer) bundledFlakeUrl speedrun;
  };
}
