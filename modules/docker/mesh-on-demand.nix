# docker-mesh on a box that is not in the mesh at boot (modules/docker.nix).
# lososd starts it the first time someone starts or joins a Swarm on the
# LAN (backend/src/docker/wake.rs); from then on this path unit starts it at
# every boot while the Swarm's state is on disk. Leaving the Swarm removes
# the state, so the daemon stays off after the next boot.
{ config, lib, ... }:
let
  cfg = config.losos.docker;
  onDemand = cfg.enable && !(cfg.mesh || config.losos.cluster.enable);
in
{
  config = lib.mkIf onDemand {
    systemd.paths.losos-docker-mesh = {
      wantedBy = [ "multi-user.target" ];
      pathConfig.PathExists = "/var/lib/losos-docker/mesh/data/swarm/docker-state.json";
    };
    systemd.services.lososd.environment.LOSOS_DOCKER_MESH_ON_DEMAND = "1";
  };
}
