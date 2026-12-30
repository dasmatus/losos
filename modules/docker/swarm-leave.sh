# The end of losos-swarm-drain (modules/swarm-drain.nix): leave the Swarm if
# the system this box is about to run has none. Any other stop is a shutdown
# or a change of the unit, and the box keeps its place.
next=${LOSOS_NEXT_SYSTEM:-/nix/var/nix/profiles/system}
if [ ! -e "$next/etc" ] || [ -e "$next/etc/losos/swarm-side" ]; then
  exit 0
fi
ask() { timeout 30 docker "$@"; }
if [ "$(ask info --format '{{.Swarm.LocalNodeState}}')" != active ]; then
  exit 0
fi
if [ "$(ask info --format '{{.Swarm.ControlAvailable}}')" = true ]; then
  managers=$(ask node ls --filter role=manager --format '{{.Self}} {{.ManagerStatus}}') || managers=
  if ! grep -Eq '^false (Leader|Reachable)$' <<<"$managers"; then
    # Nobody else could go on with this Swarm. Its services and secrets are
    # on this box alone: losos-swarm-move sets them aside, and brings them
    # back when the owner turns sharing on again.
    install -d -m 0755 /var/lib/losos
    touch /var/lib/losos/swarm-aside
    echo "the last manager: this box's Swarm is set aside with its services"
    exit 0
  fi
  ask node demote "$(ask info --format '{{.Swarm.NodeID}}')"
  for _ in $(seq 30); do
    [ "$(ask info --format '{{.Swarm.ControlAvailable}}')" = false ] && break
    sleep 1
  done
fi
ask swarm leave || ask swarm leave --force
rm -f /var/lib/losos-edge-node
echo "left the Swarm: the other boxes go on without this one"
