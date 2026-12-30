# Shell of losos-swarm-move (swarm-move.nix) that sets docker-mesh's Swarm
# aside on a box that takes part in none, and brings it back. Needs `mesh`
# and `to`, the daemon's folder and the Swarm's in it.
{ lib, on }:
''
  lan=/var/lib/losos/swarm-lan
  aside=/var/lib/losos/swarm-aside
  # docker-mesh owns $mesh/data: nothing of its may run while root moves the
  # folder, its user manager and containers included, and no link may lead
  # root out of it. A stop, not a kill, which would leave a failed unit and
  # fail the switch.
  manager="user@$(id -u docker-mesh).service"
  quiet() {
    systemctl stop "$@" "$manager" || true
    pkill -KILL -u docker-mesh || true
    # A link there is docker-mesh's doing: remove the link itself, which
    # leaves nothing for the path unit to start the daemon on.
    for part in "$mesh" "$mesh/data" "$to" "$to.old"; do
      if [ -L "$part" ]; then
        rm -f "$part"
        echo "removed a link docker-mesh left at $part" >&2
      fi
    done
  }
  real() { [ -d "$1" ] && [ "$(realpath -e "$1")" = "$1" ]; }
  if ${lib.boolToString on}; then
    rm -f "$lan"
    if [ -e "$aside" ] && ! [ -s "$to/docker-state.json" ]; then
      # Not a daemon that waits to start after this unit: a stop would take it
      # off the list for good.
      running=
      ! systemctl -q is-active losos-docker-mesh.service || running=losos-docker-mesh.service
      # shellcheck disable=SC2086
      quiet $running
      if real "$to.old"; then
        rm -rf "$to"
        mv -T "$to.old" "$to"
        echo "this box's Swarm is back with its services"
      fi
      systemctl start --no-block "$manager" losos-docker-mesh.service || true
    fi
    rm -f "$aside"
  elif [ -s "$to/docker-state.json" ] && ! [ -e "$lan" ]; then
    quiet losos-docker-mesh.path losos-docker-mesh.service
    if real "$to"; then
      rm -rf "$to.old"
      mv -T "$to" "$to.old"
      echo "docker-mesh has left the mesh's Swarm"
    fi
    systemctl start --no-block "$manager" losos-docker-mesh.path || true
  fi
''
