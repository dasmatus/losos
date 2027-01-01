# The hardware half of the edge gateway on a PC (modules/edge-gateway.nix is
# the gateway itself): a box's disks and boot loader, and every driver.
#
# The system names no disk. It finds the boot partition by its label and the
# volume by its group, and the one name a BIOS loader needs is a link the
# installer makes (`PointDrives` in backend/src/installer.rs).
{ lib, modulesPath, ... }:

{
  imports = [
    (modulesPath + "/profiles/all-hardware.nix")
    ../../modules/boot.nix
    ../../modules/branding.nix
    ../../modules/disko.nix
    ./disks.nix
    ./firmware.nix
  ];

  losos.edgeGateway.appliance.enable = true;
  networking.hostName = "losos-edge";
  system.stateVersion = "26.11";

  # Drivers that load a file before they work: most Wi-Fi, some network cards.
  hardware.enableRedistributableFirmware = true;

  networking.useDHCP = lib.mkDefault true;

  # Nobody has a shell here to read a manual or evaluate nixpkgs in, and
  # every copy of the medium would carry both (GitHub takes 2 GiB a file).
  documentation.enable = false;
  nixpkgs.flake.setNixPath = false;
  nixpkgs.flake.setFlakeRegistry = false;

  # A laptop with its lid shut is a fine gateway.
  services.logind.settings.Login.HandleLidSwitch = "ignore";
}
