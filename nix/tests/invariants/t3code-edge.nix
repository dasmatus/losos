# ../invariants.nix for an edge that hosts T3 Code
# (losos.edgeGateway.t3code); ./t3code.nix has the boxes. True, or a throw
# that says what is lost.
{ lib, self, must }:

let
  edge =
    t3code:
    (self.nixosConfigurations.edge-demo.extendModules {
      modules = [
        {
          losos.edgeGateway = {
            lan.openEnrolment = lib.mkForce false;
            tenants = lib.genAttrs [ "den" "attic" ] (id: {
              hostname = "${id}.example.test";
              tokenFile = "/var/secrets/${id}";
            });
            t3code = lib.mkForce t3code;
          };
        }
      ];
    }).config;
  serve = config: config.systemd.services.losos-registrar.serviceConfig.ExecStart;
  hosts = edge {
    enable = true;
    boxes = [
      "den"
      "attic"
    ];
  };
  broken = config: lib.any (check: !check.assertion && lib.hasInfix "t3code" check.message) config.assertions;
in
assert must (
  lib.hasInfix "\"--t3code-boxes\" \"den,attic\"" (serve hosts)
  && lib.hasInfix "\"--t3code-socket\" \"/run/losos-t3code/door.sock\"" (serve hosts)
) "the registrar is not told of T3 Code's boxes: ${serve hosts}";
assert import ./t3code-edge-sandbox.nix {
  inherit lib must;
  config = hosts;
  without = edge { enable = false; };
};
assert must (!(broken hosts)) "an edge with two listed boxes may not host T3 Code";
assert must (broken (edge { enable = true; }))
  "an edge hosts T3 Code with no box to run agents on";
assert must (broken (edge { enable = true; boxes = [ "stranger" ]; }))
  "an edge takes a T3 Code box that is none of its tenants";
assert must (!(lib.hasInfix "t3code" (serve (edge { enable = false; }))))
  "an edge with T3 Code off still opens its door";
true
