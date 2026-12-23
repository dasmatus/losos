# Drain this box's Swarm node before it goes down (the 00:07 reboot, an
# erase's reboot, any shutdown), so the mesh moves its tasks first instead
# of finding them dead. Imported by options-docker.nix.
#
# The unit does nothing at start. Stopping it, which systemd does on the way
# down before lososd, hivemind and docker-mesh (it is ordered after them),
# writes /run/losos/swarm-drain. lososd's Swarm pass then offers a drain
# (backend/src/docker/hive/node.rs), a manager sets the node to drain, and
# once no Swarm task runs here lososd writes /run/losos/swarm-drained. The
# stop waits for that, at most two minutes, then lets the box go down
# anyway. Both files are on /run, so the box comes back offering "active".
#
# Only a Swarm the boxes form over hivemind (losos.autoprovision) has a box
# manager to drain the node; in the edge's Swarm the box is a worker and
# cannot, so the unit is not there and a shutdown does not wait.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  on =
    config.losos.cluster.enable
    && config.losos.autoprovision.enable
    && config.losos.backend.package != null;
  wait = pkgs.writeShellScript "losos-swarm-drain" ''
    ${pkgs.coreutils}/bin/install -d -m 0755 /run/losos
    ${pkgs.coreutils}/bin/touch /run/losos/swarm-drain
    for _ in $(${pkgs.coreutils}/bin/seq 110); do
      if [ -e /run/losos/swarm-drained ]; then
        echo "drained: the mesh moved this box's tasks"
        exit 0
      fi
      ${pkgs.coreutils}/bin/sleep 1
    done
    echo "the drain did not finish in time; going down anyway"
  '';
in
{
  config = lib.mkIf on {
    systemd.services.losos-swarm-drain = {
      description = "Drain this box's Swarm node before it goes down";
      wantedBy = [ "multi-user.target" ];
      after = [
        "lososd.service"
        "losos-hivemind.service"
        "losos-docker-mesh.service"
      ];
      wants = [ "lososd.service" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${pkgs.coreutils}/bin/rm -f /run/losos/swarm-drain /run/losos/swarm-drained";
        ExecStop = wait;
        TimeoutStopSec = 120;
      };
    };
  };
}
