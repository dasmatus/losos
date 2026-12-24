# The mesh's Swarm used to run on the owner's daemon, docker-notshared. It
# runs on docker-mesh now, and a box that upgrades brings its Swarm along:
# this unit moves Swarm's saved state to the new daemon before that one
# starts. So the box keeps its node, its keys and the join tokens, and an
# edge keeps its services and every box that joined. Their images are pulled
# again, because each daemon has its own store.
#
# Only the mesh's Swarm moves. A Swarm that the owner's daemon has for its
# apps listens on loopback (modules/stacks/docker.sh), and stays. A box that
# has left the mesh, or whose docker-mesh is in a Swarm already, sets the old
# one aside as swarm.old: it would keep the owner's daemon from the apps' own.
#
# A box that leaves the mesh sets docker-mesh's Swarm aside the same way. Off
# the mesh, docker-mesh starts again at boot for any Swarm on disk
# (mesh-on-demand.nix), which would bring the box back into the edge's. Only
# a Swarm lososd started or joined from the LAN's Swarm buttons stays: it
# marks those in its own folder (backend/src/docker/wake.rs), which
# docker-mesh cannot write.
#
# The state is renamed twice around the change of owner, so a box that loses
# power in between goes on where it was. On a running box (a rebuild) the
# owner's daemon is stopped for it and started again with what needs it.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  on = config.losos.docker.mesh || config.losos.cluster.enable;
  old = "losos-docker-notshared.service";
in
{
  config = lib.mkIf config.losos.docker.enable {
    # Off the mesh too, so a start the path unit asks for at boot waits until
    # the mesh's Swarm is set aside. Not on the path unit: paths.target comes
    # before basic.target, and this unit after it.
    systemd.services.losos-docker-mesh = {
      requires = lib.mkIf on [ "losos-swarm-move.service" ];
      after = [ "losos-swarm-move.service" ];
    };
    systemd.services.losos-swarm-move = {
      description = "Move the mesh's Swarm from the owner's Docker to its own";
      wantedBy = [ "multi-user.target" ];
      before = [
        old
        "losos-docker-mesh.service"
      ];
      path = [
        pkgs.coreutils
        pkgs.jq
        pkgs.procps
        config.systemd.package
      ];
      script = ''
        set -eu
        from=/var/lib/losos-docker/notshared/data/swarm
        mesh=/var/lib/losos-docker/mesh
        to=$mesh/data/swarm
        stopped=
        # Not waited for: they come after this unit.
        # shellcheck disable=SC2086
        trap '[ -z "$stopped" ] || systemctl start --no-block $stopped' EXIT
        if jq -e '.ListenAddr | startswith("127.0.0.1:") | not' "$from/docker-state.json" >/dev/null 2>&1; then
          if systemctl -q is-active ${old}; then
            for unit in $(systemctl show ${old} -P RequiredBy -P BoundBy); do
              if systemctl -q is-active "$unit"; then stopped="$stopped $unit"; fi
            done
            stopped="${old} $stopped"
            systemctl stop ${old}
          fi
          if ${lib.boolToString on} && ! [ -s "$to/docker-state.json" ]; then
            install -d -o docker-mesh -g docker-mesh -m 0700 "$mesh" "$mesh/data"
            mv -T "$from" "$to.moving"
          else
            rm -rf "$from.old"
            mv -T "$from" "$from.old"
            echo "the owner's Docker has left the mesh's old Swarm"
          fi
        fi
        if ${lib.boolToString on} && [ -e "$to.moving" ]; then
          chown -R docker-mesh:docker-mesh "$to.moving"
          # What a docker-mesh without a Swarm left there.
          rm -rf "$to"
          mv -T "$to.moving" "$to"
          echo "the mesh's Swarm runs on docker-mesh from now on"
        fi
        lan=/var/lib/losos/swarm-lan
        if ${lib.boolToString on}; then
          rm -f "$lan"
        elif [ -s "$to/docker-state.json" ] && ! [ -e "$lan" ]; then
          # docker-mesh owns $mesh/data: nothing of its may run while root
          # moves the folder, its user manager and containers included, and
          # no link may lead root out of it. A stop, not a kill, which would
          # leave a failed unit and fail the switch.
          manager="user@$(id -u docker-mesh).service"
          systemctl stop losos-docker-mesh.path losos-docker-mesh.service "$manager" || true
          pkill -KILL -u docker-mesh || true
          # A link there is docker-mesh's doing: remove the link itself,
          # which leaves nothing for the path unit to start the daemon on.
          for part in "$mesh" "$mesh/data" "$to"; do
            if [ -L "$part" ]; then
              rm -f "$part"
              echo "removed a link docker-mesh left at $part" >&2
            fi
          done
          if [ -d "$to" ] && [ "$(realpath -e "$to")" = "$to" ]; then
            rm -rf "$to.old"
            mv -T "$to" "$to.old"
            echo "docker-mesh has left the mesh's Swarm"
          fi
          systemctl start --no-block "$manager" losos-docker-mesh.path || true
        fi
      '';
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        UMask = "0077";
      };
    };
  };
}
