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
# A rebuild that takes the box out of its Swarm (the owner turned sharing
# off) stops the unit first of all (docker/swarm-off.nix). Then the box also gives up its place in the Swarm
# (docker/swarm-leave.sh), so the others do not count on it.
#
# Only a Swarm the boxes form over hivemind has a box manager to drain the
# node. In an edge's Swarm the box is a worker and cannot, so there a
# shutdown does not wait.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  side = config.lososInternal.swarmSide;
  leave = pkgs.writeShellApplication {
    name = "losos-swarm-leave";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.docker-client
      pkgs.gnugrep
    ];
    text = builtins.readFile ./docker/swarm-leave.sh;
  };
  wait = pkgs.writeShellScript "losos-swarm-drain" ''
    export DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock
    if [ "$(${pkgs.coreutils}/bin/timeout 20 ${pkgs.docker-client}/bin/docker info \
      --format '{{.Swarm.NodeID}}')" = "$(${pkgs.coreutils}/bin/cat /var/lib/losos-edge-node 2>/dev/null)" ]; then
      exec ${lib.getExe leave}
    fi
    ${pkgs.coreutils}/bin/install -d -m 0755 /run/losos
    ${pkgs.coreutils}/bin/touch /run/losos/swarm-drain
    for _ in $(${pkgs.coreutils}/bin/seq 110); do
      if [ -e /run/losos/swarm-drained ]; then
        echo "drained: the mesh moved this box's tasks"
        exec ${lib.getExe leave}
      fi
      ${pkgs.coreutils}/bin/sleep 1
    done
    echo "the drain did not finish in time; going down anyway"
    exec ${lib.getExe leave}
  '';
in
{
  config = lib.mkIf side.paired {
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
        TimeoutStopSec = 180;
      };
    };
  };
}
