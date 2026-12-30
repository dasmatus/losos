# The change that takes this box out of its Swarm, done while everything it
# needs still runs. A switch stops the changed units one by one in no useful
# order, so docker-mesh could be gone before losos-swarm-drain had moved the
# box's services and left the Swarm (swarm-leave.sh). It would also start
# docker-mesh again only because it ran before.
#
# So the system without a Swarm stops both first, in order. Nothing in here
# may fail the switch. After `nixos-rebuild boot` the shutdown does the same.
{ config, lib, ... }:
{
  config = lib.mkIf (config.losos.docker.enable && !config.lososInternal.swarmSide.live) {
    system.preSwitchChecks.losos-swarm-off = ''
      if [ -e /etc/losos/swarm-side ]; then
        case "''${2:-}" in
        switch | test)
          systemctl stop losos-swarm-drain.service || true
          systemctl stop losos-docker-mesh.service || true
          ;;
        esac
      fi
    '';
  };
}
