# losos-swarm-net-apply <account>, inside the daemon's namespaces
# (swarm-net.nix). Puts the plugin's plan in place and writes back which
# boxes the overlays send to. A sandbox is done again when its rules changed
# or when it is a new one under the same name.
account=$1
dir=/run/losos-swarm-net
plan=$dir/plan/$account
seen=$dir/seen/$account
sandboxes=/run/losos-docker/$account/exec/netns
link=losos-swarm
declare -A applied

in_sandbox() { nsenter --net="$sandboxes/$1" "${@:2}"; }

balance() {
  local file name now
  for file in "$plan"/*.nft; do
    name=$(basename "$file" .nft)
    [ -e "$sandboxes/$name" ] || continue
    now=$(stat -L -c %i "$sandboxes/$name"):$(stat -c %i:%Y "$file")
    [ "${applied[$name]:-}" != "$now" ] || continue
    # Answers from the tasks pass through, so the sandbox forwards.
    if in_sandbox "$name" sysctl -qw net.ipv4.ip_forward=1 && in_sandbox "$name" nft -f "$file"; then
      applied[$name]=$now
      echo "balancing in $name"
    fi
  done
}

meet() {
  local have key address at
  [ -r "$plan/peers" ] || return 0
  have=$(wg show "$link" endpoints)
  while read -r key address at; do
    grep -qF "$key" <<<"$have" || echo "peer $address at $at"
    # A peer that is there keeps its session; only its place may change.
    grep -qxF "$key	$at" <<<"$have" ||
      wg set "$link" peer "$key" allowed-ips "$address/128" endpoint "$at"
  done <"$plan/peers"
  while read -r key _; do
    [ -z "$key" ] || grep -qF "$key" "$plan/peers" || wg set "$link" peer "$key" remove
  done <<<"$have"
}

boxes() {
  local sandbox
  for sandbox in "$sandboxes"/1-*; do
    in_sandbox "$(basename "$sandbox")" bridge fdb show | grep -o 'dst fd[0-9a-f:]*' | cut -c5- || true
  done | sort -u >"$seen/boxes.new"
  mv "$seen/boxes.new" "$seen/boxes"
}

# A network made with `--opt encrypted` goes through Docker's own IPsec, which
# takes a joined box's address from the LAN and so never fits this path. All of
# it is WireGuard's already: it goes out unmarked and is let in. Docker puts
# its drop first, so this is put back above it.
first() {
  local table=$1 rule=("$2" "$3" "$link" -p udp -m udp --dport 4789 -j ACCEPT)
  [ "$(ip6tables -t "$table" -S "$2" | sed -n 2p)" != "-A ${rule[*]}" ] || return 0
  ip6tables -t "$table" -D "${rule[@]}" 2>/dev/null || true
  ip6tables -t "$table" -I "${rule[@]}"
}

shopt -s nullglob
while [ -d "$sandboxes" ] || sleep 5; do
  balance
  if ip link show "$link" >/dev/null 2>&1; then
    first mangle OUTPUT -o
    first filter INPUT -i
    boxes
    meet
  fi
  sleep 2
done
