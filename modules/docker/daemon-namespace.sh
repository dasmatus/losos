# Shell for root, read by swarm-link.nix and gateway-join.nix: finds the
# namespace of the Docker daemon in `$unit`.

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
