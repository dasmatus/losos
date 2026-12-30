# Shell of losos-swarm-gateway (gateway-join.nix), for a gateway that got
# another address. Docker keeps a manager's first address in its Swarm for
# good, `--force-new-cluster` included, and tells it to every box. So this
# box sends what its Docker has for the old address to the new one, inside
# that daemon's own namespace and for the Swarm's ports only.
unit=losos-docker-mesh.service

# follow MANAGERS ADDRESS: the managers Docker knows, one `ip:port` a line,
# and where the gateway is.
follow() {
  local old new=${2%:*}
  daemon_namespace || return 0
  old=$(awk -F: -v new="$new" '$1 ~ /^[0-9.]+$/ && $1 != new { print $1; exit }' <<<"$1")
  {
    echo "table ip losos_gateway"
    echo "delete table ip losos_gateway"
    if [ -n "$old" ]; then
      cat <<NFT
table ip losos_gateway {
  chain output {
    type nat hook output priority -100; policy accept;
    ip daddr $old tcp dport { 2377, 7946 } dnat to $new
    ip daddr $old udp dport 7946 dnat to $new
  }
}
NFT
    fi
  } | nsenter --net=/proc/self/fd/9 nft -f -
  exec 9<&-
}
