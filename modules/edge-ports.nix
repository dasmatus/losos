# The edge's loopback port ranges, which must not share a port: one per box
# for the tunnel, one per lending box for the models, one per place of a
# machine or a storage order the market sold, and one per box that runs T3
# Code's agents. The registrar refuses to start on ranges that do; this says
# so while the edge is built.
{ config, lib, ... }:
let
  cfg = config.losos.edgeGateway;
  tunnel = map lib.toInt (lib.splitString "-" cfg.tunnelPortRange);

  # The registrar's own defaults, which modules/edge.nix does not change.
  used =
    lib.optional cfg.vms.enable {
      what = "virtual machines";
      from = 24000;
      to = 24999;
    }
    ++ lib.optional cfg.market.enable {
      what = "storage it sold";
      from = 25000;
      to = 25999;
    }
    ++ lib.optional cfg.t3code.enable {
      what = "machines T3 Code's agents run in";
      from = 26000;
      to = 26999;
    };

  apart =
    range: low: high:
    high < range.from || low > range.to;
in
{
  config = lib.mkIf cfg.enable {
    assertions = map (range: {
      assertion =
        apart range (lib.head tunnel) (lib.last tunnel)
        && (!cfg.inference.enable || apart range cfg.inference.portRange.from cfg.inference.portRange.to);
      message = ''
        losos.edgeGateway.tunnelPortRange and losos.edgeGateway.inference.portRange
        must leave ports ${toString range.from} to ${toString range.to} alone: the edge
        reaches the ${range.what} there.
      '';
    }) used;
  };
}
