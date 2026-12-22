# The demo installer medium (nixosConfigurations.iso-demo): `iso` whose
# autorun install names the demo's edge. The installer reads the address
# from its credential `losos.edge-url` (backend/src/install_edge.rs) and
# writes it to the box's install-target.nix as a default for
# losos.edgeGateway.registrarUrl, so every later rebuild keeps it and the
# owner can still change it. A gateway on the LAN still comes first. The
# stock medium names no edge. A distinct label and file name, like iso-edge.
{ lib, ... }:
{
  systemd.services.losos-installer.serviceConfig.SetCredential = [
    "losos.edge-url:${import ./url.nix}"
  ];
  image.baseName = lib.mkForce "losos-installer-demo";
  isoImage.volumeID = lib.mkForce "LOSOS_DEMO";
}
