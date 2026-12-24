# The mesh Swarm locks at rest (Docker's autolock). A Swarm manager keeps the
# whole Swarm on disk: its services, its secrets and the authority that signs
# every node's certificate. With autolock that copy is encrypted, and a
# restarted daemon answers "locked" until it is given the key.
#
# lososd does both halves (backend/src/docker/lock.rs): it turns autolock on
# wherever docker-mesh is a manager, seals the key Docker made as the
# credential below, and gives it back after every restart of the daemon. An
# edge runs no lososd; modules/edge-mesh.nix does the same there with
# edge-lock.nix. Imported by options-docker.nix.
#
# On outside the mesh too: docker-mesh starts there on demand
# (mesh-on-demand.nix), and a box that turned the mesh off may still have a
# locked Swarm on its disk.
{ config, lib, ... }:
let
  on = config.losos.docker.enable && config.losos.backend.package != null;
in
{
  config = lib.mkIf on {
    systemd.services.lososd.environment.LOSOS_SWARM_LOCK = "1";

    # No `format`: Docker makes the key, so the boot unit must not. Not
    # rotatable: every manager of the Swarm would have to be up to hear of it.
    losos.credentials.entries.swarm-unlock-key = {
      app = "mesh";
      description = "Opens this box's copy of the mesh's Docker Swarm, which is encrypted on disk, after a restart.";
    };
  };
}
