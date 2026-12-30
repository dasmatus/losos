# Evaluation-time checks of the edgeless target (losos.edgeless,
# modules/edgeless.nix, handbook/docs/in-depth/edgeless.md). No VM, like
# nix/tests/invariants.nix: `nix flake check --no-build` turns red the moment
# the edgeless box would start needing an edge again, at zero build cost.
# The two-box mDNS walk is nix/tests/edgeless-mesh.nix.
{
  pkgs,
  lib,
  # nixosConfigurations.install-edgeless, .install, .iso-edgeless and .iso.
  edgeless,
  stock,
  iso,
  stockIso,
  # Those two systems with modules added.
  extendEdgeless,
  extendStock,
  # nixosConfigurations.edge-gateway.
  gateway,
}:

let
  must = cond: msg: if cond then true else throw "nix/tests/edgeless-eval.nix: ${msg}";
  l = edgeless.losos;
  services = edgeless.systemd.services;
  env = services.lososd.environment;
  # install-edgeless with the disk sealed to an edge's Tang key.
  edgeTang =
    (extendEdgeless {
      modules = [
        {
          losos.tpm.enable = lib.mkForce true;
          losos.tpm.tang = [
            {
              url = "https://register.example/tang/box";
              thumbprint = "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk";
              edge = true;
            }
          ];
        }
      ];
    }).config;
  failing = c: builtins.filter (a: !a.assertion) c.assertions;
in
assert must l.edgeless "install-edgeless does not set losos.edgeless";
assert must (
  !l.edgeGateway.tunnel.enable
) "install-edgeless runs the tunnel (losos.edgeGateway.tunnel.enable)";
assert must (
  !l.cluster.enable
) "install-edgeless joins the edge's mesh cluster (losos.cluster.enable)";
assert must (!l.cluster.shareCompute) "install-edgeless shares compute with the edge's cluster";
assert must (
  !l.sharingMyStorage
) "install-edgeless shares storage through the edge (losos.sharingMyStorage)";
assert must (
  !l.sharingLocally
) "install-edgeless shares with its network before anyone asked (losos.sharingLocally)";
assert must (!l.inference.lend.enable) "install-edgeless lends inference to an edge";
assert must l.cloud.mesh.enable
  "install-edgeless has the box-to-box link off (losos.cloud.mesh.enable)";
assert must (lib.hasSuffix ".local" l.cloud.mesh.name)
  "install-edgeless is not reached at <name>.local (losos.cloud.mesh.name = ${l.cloud.mesh.name})";
assert must l.cloud.mesh.selfSigned
  "install-edgeless refuses other boxes' self-signed certificates";
assert must l.mdns.enable "install-edgeless has mDNS off: nobody could find it";
assert must (lib.any (lib.hasInfix "_losos._tcp") (
  lib.attrValues l.mdns.services
)) "install-edgeless does not advertise _losos._tcp";
assert must (
  (env.LOSOS_EDGELESS or null) == "1"
) "lososd on install-edgeless is not told LOSOS_EDGELESS=1, so it would probe the edge";
assert must (
  !(services ? losos-tunnel-client)
  && !(services ? losos-registrar-announce)
  && !(services ? losos-mesh-join)
  && !(services ? losos-mesh-swarm)
) "install-edgeless still runs a unit that dials the edge";
assert must (failing edgeless == [ ]) "install-edgeless has failing assertions";
assert must (lib.any (a: lib.hasInfix "losos.edgeless" a.message) (
  failing edgeTang
)) "install-edgeless with an edge Tang key evaluates without the edgeless assertion firing";
assert import ./sharing-eval.nix {
  inherit
    lib
    must
    extendStock
    extendEdgeless
    gateway
    ;
};
# The stock box is untouched.
assert must (!stock.losos.edgeless) "the stock install is edgeless";
assert must (
  !(stock.systemd.services.lososd.environment ? LOSOS_EDGELESS)
) "lososd on the stock install is told LOSOS_EDGELESS";
# The media.
assert must (
  iso.losos.installer.edgeless && !iso.losos.installer.tangEdge
) "iso-edgeless is not the edgeless medium";
assert must (
  iso.isoImage.volumeID == "LOSOS_EDGELESS"
) "iso-edgeless's volume label is ${iso.isoImage.volumeID}";
assert must (
  iso.image.baseName == "losos-installer-edgeless"
) "iso-edgeless's file name is ${iso.image.baseName}";
assert must (failing iso == [ ]) "iso-edgeless has failing assertions";
assert must (!stockIso.losos.installer.edgeless) "the stock iso is the edgeless medium";
# Neither stick names a registrar: the box finds an edge over mDNS.
# iso-edge is the one medium that wraps LOSOS_REGISTRAR_URL, and only
# when the build names that edge (LOSOS_EDGE_URL / tangEdge).
assert must (
  let
    wrapped =
      iso:
      builtins.filter (p: (p.meta.mainProgram or "") == "losos-install") iso.environment.systemPackages;
    names = p: p.buildCommand or "";
  in
  !lib.any (p: lib.hasInfix "LOSOS_REGISTRAR_URL" (names p)) (wrapped iso ++ wrapped stockIso)
) "the stock or edgeless installer wraps LOSOS_REGISTRAR_URL, so it prefills an edge host";

pkgs.runCommand "losos-edgeless-eval" { } ''
  echo "edgeless target checks hold" > $out
''
