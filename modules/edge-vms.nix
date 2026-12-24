# Virtual machines on the mesh, edge side (losos.edgeGateway.vms).
#
# The registrar (edge/registrar's vms.rs and server/vm.rs) keeps the image
# catalogue, buyers' uploads and the orders; modules/edge.nix passes it the
# shape of a replica. Nothing starts a machine yet, so the registrar refuses
# new machine listings and orders (market/machines.rs).
{
  config,
  lib,
  ...
}:
let
  cfg = config.losos.edgeGateway;
  inherit (cfg) vms;
in
{
  config = lib.mkIf (cfg.enable && vms.enable) {
    assertions = [
      {
        assertion = cfg.market.enable && cfg.cluster.enable;
        message = ''
          losos.edgeGateway.vms.enable requires losos.edgeGateway.market.enable and
          losos.edgeGateway.cluster.enable: machines are sold on the market and run
          on the mesh.
        '';
      }
    ];
  };
}
