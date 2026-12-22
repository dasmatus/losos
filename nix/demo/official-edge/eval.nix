# Evaluation-time checks of the demo's edge: the iso-demo medium names it,
# the stock medium and box do not, and the two scripts people pipe from curl
# carry the address in ./url.nix. No VM; nix/tests/demo-edge.nix boots it.
{ pkgs, self }:

let
  inherit (pkgs) lib;
  must = cond: msg: if cond then true else throw "nix/demo/official-edge/eval.nix: ${msg}";
  systems = self.nixosConfigurations;
  url = import ./url.nix;
  medium = systems.iso-demo.config;
  credentials = c: c.systemd.services.losos-installer.serviceConfig.SetCredential or [ ];
  named = c: builtins.filter (lib.hasPrefix "losos.edge-url:") (credentials c);
  failing = c: builtins.filter (a: !a.assertion) c.assertions;
  box = systems.install.config;
  onBox =
    module: (systems.install.extendModules { modules = [ module ]; }).config.systemd.services;
in
assert must (named medium == [ "losos.edge-url:${url}" ]) "iso-demo does not name ${url}";
assert must (medium.isoImage.volumeID == "LOSOS_DEMO") "iso-demo has another volume label";
assert must (medium.image.baseName == "losos-installer-demo") "iso-demo has another file name";
assert must (failing medium == [ ]) "iso-demo has failing assertions";
assert must (named systems.iso.config == [ ]) "the stock medium names an edge";
assert must (box.losos.edgeGateway.registrarUrl == null) "the stock box names an edge";
assert must (
  box.systemd.services.losos-edge-from-host.unitConfig.ConditionCredential == "losos.edge-url"
) "the stock box looks for its host's edge without the credential";
assert must (
  !(onBox { losos.edgeless = true; } ? losos-edge-from-host)
) "an edgeless box takes an edge from its host";
assert must (
  !(onBox { losos.edgeGateway.registrarUrl = "https://own.test"; } ? losos-edge-from-host)
) "the host's edge outranks the box's own setting";
assert must (lib.all (script: lib.hasInfix "\"${url}\"" (builtins.readFile script)) [
  ../box-edge-box/bootstrap.ts
  ../edgeless/bootstrap.ts
]) "a bootstrap.ts does not default to ${url}";
pkgs.runCommand "losos-demo-edge-eval" { } "touch $out"
