# What the edge gateway's medium changes on the box's: its name, and that it
# asks no network for anything. Nothing on it names a site or holds a key;
# the gateway makes its own at its first boot (modules/edge-gateway.nix).
{
  lib,
  pkgs,
  losos-ctl,
  ...
}:

{
  imports = [ ./firmware.nix ];

  image.baseName = lib.mkForce "losos-edge-gateway-installer";
  isoImage.volumeID = lib.mkForce "LOSOS_GATEWAY";

  # Everything the install copies is on the medium. With a substituter,
  # nixos-install would ask it about each path and wait for a network.
  nix.settings.substituters = lib.mkForce [ ];
  system.installer.channel.enable = false;

  # The medium runs from memory, and a small PC has little.
  zramSwap.enable = true;
  zramSwap.memoryPercent = 100;

  # NixOS's installer image starts an SSH server.
  services.openssh.enable = false;

  # GitHub takes no release file of 2 GiB, and a carried system fills most
  # of that. So the box's own services, which share losos-ctl's package, and
  # what a person would read or evaluate in a shell stay off the medium.
  losos.installer.package = lib.mkForce (
    pkgs.runCommand "losos-ctl-alone" { } ''
      install -Dm755 ${losos-ctl}/bin/losos-ctl $out/bin/losos-ctl
    ''
  );
  documentation.enable = lib.mkForce false;
  documentation.nixos.enable = lib.mkForce false;
  nixpkgs.flake.setNixPath = false;
  nixpkgs.flake.setFlakeRegistry = false;
}
