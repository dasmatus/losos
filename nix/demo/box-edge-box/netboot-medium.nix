# The image a box of netboot.nix offers: the installer of
# `nixosConfigurations.netboot` (flake.nix) with the test's shell in it. The
# repository it clones is on the test's router, which has no Internet.
{
  pkgs,
  lososPkgs,
  common,
  flakeUrl,
}:
let
  system = import (pkgs.path + "/nixos/lib/eval-config.nix") {
    inherit (pkgs.stdenv.hostPlatform) system;
    modules = [
      common.nixosModules.disko
      ../../../modules/options.nix
      ../../../modules/disko.nix
      ../../../modules/installer.nix
      common.nixosModules.branding
      ../../../modules/branding.nix
      (
        { modulesPath, lib, ... }:
        {
          imports = [
            "${modulesPath}/installer/netboot/netboot.nix"
            "${modulesPath}/testing/test-instrumentation.nix"
          ];
          losos.installer.package = lososPkgs.losos-ctl;
          losos.installer.autorun = true;
          losos.installer.bundledFlakeUrl = flakeUrl;
          losos.autoprovision.medium = true;
          disko.enableConfig = false;
          netboot.squashfsCompression = "zstd -Xcompression-level 1";
          boot.kernelParams = lib.mkAfter [ "loglevel=4" ];
          boot.initrd.availableKernelModules = [ "virtio_pci" "virtio_net" "virtio_blk" ];
          documentation.enable = false;
        }
      )
    ];
  };
  inherit (system) config;
in
pkgs.linkFarm "losos-netboot" [
  {
    name = "bzImage";
    path = "${config.system.build.kernel}/${config.system.boot.loader.kernelFile}";
  }
  {
    name = "initrd";
    path = "${config.system.build.netbootRamdisk}/initrd";
  }
  {
    name = "cmdline";
    path = pkgs.writeText "cmdline" "init=${config.system.build.toplevel}/init ${toString config.boot.kernelParams}";
  }
]
