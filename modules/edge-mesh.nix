# The edge's half of the Swarm mesh (`losos.edgeGateway.cluster.enable`),
# imported by modules/edge.nix. The edge runs the mesh's own rootless
# daemon, docker-mesh (modules/docker.nix), as the Swarm's manager:
#
#   losos-mesh-swarm   starts the Swarm on the edge's LAN address and
#                      writes the worker join token the registrar hands to
#                      enrolled boxes over /cluster/join. The Swarm locks
#                      at rest; its key is sealed here (docker/edge-lock.nix).
#   losos-mesh-window  every minute, labels each enrolled box's node
#                      losos.window=open or closed by its compute window.
#
# The window is enforced here, not on the box, because a Swarm worker cannot
# change its own node: only a manager can. So the comparison runs on the
# edge's clock, in the zone the box sent with its window (a VPS runs UTC, the
# box Europe/Berlin; evaluating in the edge's zone slid the window an hour at
# each DST change once already). A box's node is found by the engine label
# losos.node, which docker-mesh carries on every box. Work that keeps to the
# window is placed with node.labels.losos.window==open, and Swarm stops it
# when the label turns closed; a service that runs around the clock (a
# rented machine) has no such constraint, so the node stays active. Fail
# closed: a window that cannot be read or does not hold means closed, so a
# bad file costs the mesh capacity rather than handing a stranger's work to
# a box in the middle of its owner's working day. A drained node is labelled
# all the same.
# The file's shape is edge/registrar/src/window.rs's.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.edgeGateway;
  on = cfg.enable && cfg.cluster.enable;
  token = toString cfg.cluster.agentTokenFile;
  docker = {
    DOCKER_HOST = "unix:///run/losos-docker/mesh/docker.sock";
  };
  needs = [ "losos-docker-mesh.service" ];
  atRest = import ./docker/edge-lock.nix { inherit pkgs; };
  window = pkgs.writeShellScript "losos-mesh-window" ''
    set -euo pipefail
    # The daemon may have restarted since the last minute.
    ${atRest.unlock}
    windows=/var/lib/losos-registrar/compute-windows.json
    in_window() {
      local now s e tz="$3"
      case "$1" in [0-9][0-9]:[0-9][0-9]) ;; *) return 1 ;; esac
      case "$2" in [0-9][0-9]:[0-9][0-9]) ;; *) return 1 ;; esac
      [ -n "$tz" ] || tz=UTC
      # Per node, because the zone is per node.
      now=$(( 10#$(TZ="$tz" date +%H) * 60 + 10#$(TZ="$tz" date +%M) ))
      s=$(( 10#''${1%%:*} * 60 + 10#''${1##*:} ))
      e=$(( 10#''${2%%:*} * 60 + 10#''${2##*:} ))
      if [ "$s" -le "$e" ]; then
        [ "$now" -ge "$s" ] && [ "$now" -lt "$e" ]
      else
        [ "$now" -ge "$s" ] || [ "$now" -lt "$e" ]
      fi
    }
    nodes=$(docker node ls -q)
    [ -n "$nodes" ] || exit 0
    # node id, its losos.node engine label, its losos.window node label
    # shellcheck disable=SC2086
    docker node inspect $nodes --format \
      '{{.ID}}|{{index .Description.Engine.Labels "losos.node"}}|{{index .Spec.Labels "losos.window"}}' \
      > /run/losos-mesh-window/nodes
    # No file, or one that cannot be read, opens nothing.
    jq -r '.nodes[] | [ .node_name, (.share_compute | tostring),
        (.window_start // "-"), (.window_end // "-"), (.tz // "UTC"),
        ((.idle // false) | tostring) ] | @tsv' "$windows" \
      > /run/losos-mesh-window/rows || : > /run/losos-mesh-window/rows
    # Every node, so one whose tenant is gone from the file closes too.
    while IFS='|' read -r id label now; do
      [ -n "$label" ] || continue
      want=closed
      while IFS=$'\t' read -r name share start end tz idle; do
        # Sharing on, inside the hours the owner gave, and not in use.
        if [ "$name" = "$label" ] && [ "$share" = true ] && [ "$idle" = true ] \
          && in_window "$start" "$end" "$tz"; then
          want=open
        fi
      done < /run/losos-mesh-window/rows
      if [ "$now" != "$want" ]; then
        docker node update --label-add "losos.window=$want" "$id" >/dev/null
        echo "$label: $want"
      fi
    done < /run/losos-mesh-window/nodes
    # Last, so that a key that cannot be sealed yet holds up no label.
    ${atRest.lock}
  '';
in
{
  imports = [ ./edge-open-swarm.nix ];

  config = lib.mkIf on {
    losos.docker.enable = true;
    losos.docker.mesh = true;
    # An edge has no LAN of its owner's: its tenants and its provider's other
    # customers have private addresses too.
    losos.docker.openPorts = lib.mkDefault false;

    systemd.services.losos-mesh-swarm = {
      description = "losos mesh swarm — initialise Docker Swarm and write the worker join token";
      wantedBy = [ "multi-user.target" ];
      after = needs;
      requires = needs;
      environment = docker;
      path = [
        config.systemd.package
        pkgs.coreutils
        pkgs.docker-client
        pkgs.gnugrep
      ];
      script = ''
        set -eu
        set -o pipefail
        ${import ./docker/wait.nix pkgs}
        ${atRest.unlock}
        state=$(docker info --format '{{.Swarm.LocalNodeState}}')
        if [ "$state" != "active" ]; then
          ${config.lososInternal.meshAddress}
          docker swarm init \
            --advertise-addr "$address" \
            --listen-addr 0.0.0.0:2377
        fi
        ${atRest.lock}
        if ! docker network inspect losos-mesh >/dev/null 2>&1; then
          docker network create --driver overlay --opt encrypted --attachable losos-mesh
        fi
        install -d -m 0700 ${lib.escapeShellArg (builtins.dirOf token)}
        umask 077
        docker swarm join-token -q worker > ${lib.escapeShellArg token}.tmp
        mv ${lib.escapeShellArg token}.tmp ${lib.escapeShellArg token}
        chmod 0600 ${lib.escapeShellArg token}
      '';
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        # A gateway may be up before its network is.
        Restart = "on-failure";
        RestartSec = 10;
        UMask = "0077";
        PrivateTmp = true;
        NoNewPrivileges = true;
      };
    };

    systemd.services.losos-mesh-window = {
      description = "losos mesh window — label each box's node open or closed by its compute window";
      after = [ "losos-mesh-swarm.service" ];
      requires = [ "losos-mesh-swarm.service" ];
      environment = docker;
      path = [
        config.systemd.package
        pkgs.coreutils
        pkgs.docker-client
        pkgs.jq
      ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = window;
        RuntimeDirectory = "losos-mesh-window";
        RuntimeDirectoryMode = "0700";
        UMask = "0077";
        NoNewPrivileges = true;
      };
    };
    systemd.timers.losos-mesh-window = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "1min";
        OnUnitActiveSec = "1min";
      };
    };
  };
}
