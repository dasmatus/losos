# The script of losos-storage-pool (storage-pool.nix). It tells the gateway
# that this box shares its storage and hands hivemind the list that comes
# back. A gateway that does not answer changes nothing: the boxes it listed
# still keep each other's copies.
set -euo pipefail
url=${LOSOS_SWARM_GATEWAY_URL:-}
[ -n "$url" ] || exit 0
# losos-swarm-gateway makes the token on a box that never used an edge.
[ -s "$TOKEN_FILE" ] || exit 0
reply=$RUNTIME_DIRECTORY/reply

ask() {
  jq -n --arg box "$BOX" --arg hostname "$HOSTNAME" --rawfile token "$TOKEN_FILE" \
    --argjson member "$1" '{
      appliance_id: $box,
      hostname: $hostname,
      token: ($token | sub("\\s+$"; "")),
      member: $member
    }' |
    curl -sS --max-time 20 -o "$reply" -w '%{http_code}' --json @- "$url/cluster/pool"
}

if [ "${1:-}" = leave ]; then
  code=$(ask null) || code=000
  echo "left the storage pool of $url (HTTP $code)"
  exit 0
fi

# `ok`, then the box's name, its port and its public key.
IFS=$'\t' read -r said name port key < <(losos-hivemind ask card) || true
if [ "$said" != ok ]; then
  echo "hivemind does not answer yet; asking again"
  exit 0
fi
member=$(jq -n --arg name "$name" --argjson port "$port" --arg key "$key" \
  '{ name: $name, port: $port, key: $key }')
code=$(ask "$member") || code=000
case "$code" in
200) ;;
# It has no pool for its network, or not for this box, or is an older one.
403 | 404 | 405) exit 0 ;;
409)
  echo "$url already lists another box as $name: give this box a name of its own" >&2
  exit 1
  ;;
*)
  echo "$url does not list its boxes now (HTTP $code); asking again"
  exit 0
  ;;
esac
jq -r '["pool", .id, (.boxes[] | .name, (.port | tostring), .key)] | @tsv' "$reply" |
  losos-hivemind ask - >/dev/null
