# ../invariants.nix for the installer media: none of them runs an SSH server,
# which nixpkgs' installation image starts by default. True, or a throw that
# names the medium.
{ lib, must, self }:

let
  media = [
    "iso"
    "iso-edge"
    "iso-edge-gateway"
    "iso-edgeless"
    "iso-demo"
    "netboot"
  ];
  open =
    name:
    let
      inherit (self.nixosConfigurations.${name}) config;
    in
    config.services.openssh.enable || lib.elem 22 config.networking.firewall.allowedTCPPorts;
  exposed = lib.filter open media;
in
assert must (exposed == [ ])
  "these installer media run an SSH server or open port 22: ${toString exposed}";
true
