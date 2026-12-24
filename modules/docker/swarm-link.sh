# The losos-swarm-link unit (swarm-link.nix), as root: puts the WireGuard
# device in the namespace of the Docker daemon in `$unit`. ACCOUNT, PORT and
# LINK come from the unit.
unit=losos-docker-$ACCOUNT.service
dir=/run/losos-swarm-net

# The daemon's network namespace, held open on descriptor 9. Its user may
# write whatever it likes under /run/losos-docker, so root takes no process
# number from there. systemd knows the unit's main process, and only a child
# of that one, in a namespace that is not the box's own, is the daemon's.
daemon_namespace() {
  local main child
  main=$(systemctl show --property=MainPID --value "$unit")
  [ "${main:-0}" -gt 1 ] || return 1
  for child in $(cat "/proc/$main"/task/*/children 2>/dev/null); do
    { exec 9<"/proc/$child/ns/net"; } 2>/dev/null || continue
    # Asked with the namespace open already: a number used again in between
    # has another parent.
    if [ "$(stat -L -c %d:%i /proc/self/fd/9)" != "$(stat -L -c %d:%i /proc/1/ns/net)" ] &&
      grep -qx "PPid:[[:space:]]*$main" "/proc/$child/status"; then
      return 0
    fi
  done
  return 1
}

# The file only says that rootlesskit is far enough.
for _ in $(seq 60); do
  [ -s "/run/losos-docker/$ACCOUNT/rootlesskit/child_pid" ] && break
  sleep 1
done
if ! daemon_namespace; then
  echo "$unit has no namespace of its own yet" >&2
  exit 1
fi
namespace=/proc/self/fd/9
inside() { nsenter --net="$namespace" "$@"; }

inside ip link del "$LINK" 2>/dev/null || true
ip link del "$LINK" 2>/dev/null || true
ip link add "$LINK" type wireguard
wg set "$LINK" listen-port "$PORT" private-key <(private)
ip link set "$LINK" netns "$namespace"
# On lo, not on the device: a second address on a device leaves Docker unable
# to choose the one it listens on.
inside ip addr replace "$(<$dir/address)/128" dev lo
# Above the LAN's 1500 on purpose: an overlay made with Docker's default size
# still fits, and WireGuard's own packets are split.
inside ip link set "$LINK" mtu 1600
# The last namespace has the port until the kernel is done with it.
for _ in $(seq 30); do
  inside ip link set "$LINK" up && break
  sleep 1
done
inside ip route replace fd00::/8 dev "$LINK"
