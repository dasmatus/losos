# Which of hivemind and the mesh's Swarm this box runs, in one place, for
# the modules that start them. "Share with this network's edge gateways"
# (losos.sharingLocally) turns both on:
#
#   a gateway answers    the gateway manages the Swarm and the box joins it as
#                        a worker (gateway-join.nix).
#   none does            the paired boxes form a Swarm of their own and are
#                        its managers (backend/src/docker/hive.rs).
#
# Being in an edge's mesh (losos.cluster.enable) turns the Swarm on as well,
# and there the edge manages it (modules/cluster.nix). Imported by
# options-docker.nix.
{ config, lib, ... }:
let
  inherit (config) losos;
  side = config.lososInternal.swarmSide;
  hive = losos.hivemind.enable && losos.hivemind.package != null;
  # The boxes of a network tell each other apart by name, and lososd refuses
  # the switch on a box that still has a stock one (edge-core's mesh_name.rs).
  named = !lib.elem losos.hostName [
    ""
    "losos"
    "mattbox"
  ];
  internal =
    description: default:
    lib.mkOption {
      inherit default description;
      type = lib.types.bool;
      internal = true;
      readOnly = true;
    };
in
{
  options.lososInternal.swarmSide = {
    hivemind = internal "hivemind runs: this box shares something, or takes the mesh's configuration." (
      hive
      && (
        losos.sharingLocally
        || losos.sharingMyStorage
        || losos.cluster.enable
        || losos.autoprovision.enable
      )
    );
    live = internal "This box takes part in a Swarm, so docker-mesh runs from boot." (
      losos.docker.enable && (losos.cluster.enable || side.local)
    );
    local = internal "The Swarm is the one of this box's own network, not an edge's mesh." (
      losos.docker.enable
      && losos.backend.package != null
      && losos.sharingLocally
      && named
      && !(losos.cluster.enable && losos.edgeGateway.tunnel.enable)
    );
    paired = internal "Paired boxes hand each other the Swarm's keys over hivemind." (
      side.hivemind
      && losos.backend.package != null
      && (side.local || (losos.autoprovision.enable && losos.cluster.enable))
    );
    box = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      internal = true;
      readOnly = true;
      default =
        if losos.autoprovision.enable then
          losos.autoprovision.box
        else if side.paired then
          builtins.substring 0 32 (lib.toLower losos.hostName)
        else
          null;
      description = "The name paired boxes know this one by in the Swarm.";
    };
  };

  config = {
    systemd.services.lososd = lib.mkIf side.paired {
      environment = {
        # The control socket modules/hivemind.nix gives losos-hivemind.
        LOSOS_SWARM_HIVEMIND = "/run/losos-hivemind/control.sock";
        LOSOS_SWARM_BOX = side.box;
        # Its node's losos.sharing label: shared work goes only where it is 1.
        LOSOS_SWARM_SHARING = if losos.sharingMyStorage || losos.sharingLocally then "1" else "0";
      };
    };

    # In the system, so that a rebuild which takes this box out of its Swarm
    # can be told from a shutdown (swarm-drain.nix).
    environment.etc."losos/swarm-side" = lib.mkIf side.live { text = "on\n"; };
  };
}
