# Evaluation-time check that the retired losos.proxy.* (box tunnel) and
# losos.edge.* (server) names still evaluate to losos.edgeGateway.*, with a
# deprecation warning. No VM: `nix flake check --no-build` turns red if an
# alias is dropped. Canonical names are what the rest of the tree uses;
# this file is the only one that still writes the old spellings on purpose.
{
  pkgs,
  lib,
  # install with losos.proxy.* set (the box's former tunnel options).
  box,
  # nixosModules.edge with losos.edge.* set (the former server options).
  edge,
}:

let
  must = cond: msg: if cond then true else throw "nix/tests/edge-gateway-rename.nix: ${msg}";
  warned = cfg: needle: lib.any (w: lib.hasInfix needle w) (cfg.warnings or [ ]);
in
assert must box.losos.edgeGateway.tunnel.enable
  "losos.proxy.enable did not set losos.edgeGateway.tunnel.enable";
assert must (box.losos.edgeGateway.registrarUrl == "http://gw.test:8443")
  "losos.proxy.registrarUrl did not set losos.edgeGateway.registrarUrl (${box.losos.edgeGateway.registrarUrl})";
assert must (box.losos.edgeGateway.tunnelEndpoint == "gw.test:2333")
  "losos.proxy.edgeTunnelEndpoint did not set losos.edgeGateway.tunnelEndpoint (${box.losos.edgeGateway.tunnelEndpoint})";
assert must (
  box.losos.edgeGateway.hostname == "box.example.test"
) "losos.proxy.hostname did not set losos.edgeGateway.hostname (${box.losos.edgeGateway.hostname})";
assert must (warned box "proxy.enable")
  "setting losos.proxy.enable produced no deprecation warning";
assert must edge.losos.edgeGateway.enable "losos.edge.enable did not set losos.edgeGateway.enable";
assert must (edge.losos.edgeGateway.publicDomain == "acme.test")
  "losos.edge.publicDomain did not set losos.edgeGateway.publicDomain (${edge.losos.edgeGateway.publicDomain})";
assert must (edge.losos.edgeGateway.registrar.bansFile == "/tmp/edge-bans.json")
  "losos.edge.bansFile did not set losos.edgeGateway.registrar.bansFile (${edge.losos.edgeGateway.registrar.bansFile})";
assert must edge.losos.edgeGateway.appliance.enable
  "losos.edge.gateway.enable did not set losos.edgeGateway.appliance.enable";
assert must (
  warned edge "edge.enable" || warned edge "edge.publicDomain"
) "setting losos.edge.* produced no deprecation warning";

pkgs.runCommand "losos-edge-gateway-rename" { } ''
  echo "old losos.proxy.* and losos.edge.* names still evaluate" > $out
''
