# Gateway-local SkyPilot (Phase 3).
#
# When a box acts as a local edge gateway (`losos.edgeGateway.appliance.enable`) and
# kinda-shared capacity should be schedulable, the gateway runs its own
# SkyPilot API server over a gateway-local k3s cluster. Kinda-shared boxes
# join that cluster (not the official edge's rke2 cluster), so the official
# edge never touches kinda-shared capacity.
#
# This is a skeleton for Phase 3; the pinned SkyPilot manifest/artifacts and
# cluster bootstrap details are to be filled in (pin bot may update hashes).
{
  config,
  lib,
  ...
}:
let
  cfg = config.losos.edgeGateway.appliance.skypilot;
  gw = config.losos.edgeGateway.appliance;
in
{
  config = lib.mkIf (config.losos.edgeGateway.enable && gw.enable && cfg.enable) {
    # Gateway-local k3s server for SkyPilot scheduling within this network.
    # Separate from the mesh rke2 cluster; uses k3s because gateways are
    # smaller than the edge VPS.
    services.k3s = {
      enable = true;
      role = "server";
      extraFlags = toString [
        "--write-kubeconfig-mode=0640"
        "--disable=traefik"
        "--disable=servicelb"
        "--disable=local-storage"
      ];
    };

    # Pinned SkyPilot API server manifest for the gateway-local cluster.
    # TODO: fill in real release URL/hash (GH Actions pin bot may update).
    environment.etc."rancher/k3s/server/manifests/skypilot-gateway.yaml".text = ''
      # SkyPilot gateway-local server placeholder.
      # Replace with pinned upstream manifest for the gateway role.
      apiVersion: v1
      kind: Namespace
      metadata:
        name: skypilot
        labels:
          losos.dev/scheduler: gateway-local
          losos.dev/sharing: kinda-shared
    '';

    # Gateway-local scheduling is for kinda-shared (sharingLocally) capacity
    # only; official edge/market must not schedule onto this cluster.
    environment.etc."losos/skypilot-gateway.json".text = builtins.toJSON {
      role = "gateway-local";
      sharing = "kinda-shared";
      marketEligible = false;
      inherit (cfg) port;
    };

    networking.firewall.allowedTCPPorts = [ cfg.port ];
  };
}
