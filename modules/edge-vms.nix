# Virtual machines on the mesh, edge side (losos.edgeGateway.vms).
#
# The edge runs none. Its registrar sells the replicas and makes each one a
# Swarm service on the box that hosts it (edge/registrar/src/machines/),
# through the edge's own docker-mesh daemon, the Swarm's manager
# (modules/edge-mesh.nix). Each machine comes back through its box's tunnel
# to a loopback port here, where Traefik finds it. What the hosting box needs
# is in modules/docker/machines.nix. The registrar's flags are with the rest
# of its flags in modules/edge.nix.
{ config, lib, ... }:
let
  cfg = config.losos.edgeGateway;
  # The registrar's own default for the machines' loopback ports.
  machines = {
    from = 24000;
    to = 24999;
  };
  apart = low: high: high < machines.from || low > machines.to;
  tunnels = map lib.toInt (lib.splitString "-" cfg.tunnelPortRange);
in
{
  config = lib.mkIf (cfg.enable && cfg.vms.enable) {
    assertions = [
      {
        assertion = cfg.market.enable && cfg.cluster.enable;
        message = ''
          losos.edgeGateway.vms.enable requires losos.edgeGateway.market.enable and
          losos.edgeGateway.cluster.enable: machines are sold on the market and run
          on the mesh.
        '';
      }
      {
        assertion =
          apart (lib.head tunnels) (lib.last tunnels)
          && (!cfg.inference.enable || apart cfg.inference.portRange.from cfg.inference.portRange.to);
        message = ''
          losos.edgeGateway.tunnelPortRange and losos.edgeGateway.inference.portRange
          must leave ports 24000 to 24999 alone while losos.edgeGateway.vms.enable
          is on: the edge reaches its virtual machines there.
        '';
      }
    ];
  };
}
