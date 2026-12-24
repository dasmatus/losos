# losos-swarm-net-apply <account>, inside the daemon's namespaces
# (swarm-net.nix). Gives the data path the plugin's peers and writes back
# which boxes the overlays send to.
account=$1
dir=/run/losos-swarm-net
plan=$dir/plan/$account
seen=$dir/seen/$account
sandboxes=/run/losos-docker/$account/exec/netns
link=losos-swarm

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
  for sandbox in "$sandboxes"/overlay/*; do
    nsenter --net="$sandbox" bridge fdb show | grep -o 'dst fd[0-9a-f:]*' | cut -c5- || true
  done | sort -u >"$seen/boxes.new"
  mv "$seen/boxes.new" "$seen/boxes"
}

# A network made with `--opt encrypted` goes through Docker's own IPsec, which
# takes a joined box's address from the LAN and so never fits this path. All of
# it is WireGuard's already, so what goes through the device passes Docker's
# rules by. They still drop what comes in any other way, and send what leaves
# another way to IPsec.
plain() {
  passes enc-out oifname
  passes enc-in iifname
}

passes() {
  local rules
  rules=$(nft list chain ip6 docker-overlay "$1" 2>/dev/null) || return 0
  grep -qF "\"$link\"" <<<"$rules" ||
    nft insert rule ip6 docker-overlay "$1" "$2" "$link" accept
}

shopt -s nullglob
while [ -d "$sandboxes" ] || sleep 5; do
  if ip link show "$link" >/dev/null 2>&1; then
    plain
    boxes
    meet
  fi
  sleep 2
done
