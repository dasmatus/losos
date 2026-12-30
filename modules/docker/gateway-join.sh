# The script of losos-swarm-gateway (gateway-join.nix). It runs every minute
# and is finished at once on a box that is where it belongs.
set -euo pipefail
url=${LOSOS_SWARM_GATEWAY_URL:-}
mark=/var/lib/losos-edge-node
# Which Swarm that node belongs to: the start of its token, which names the
# Swarm's authority and is no secret.
swarm_mark=/var/lib/losos-edge-swarm
# The address this box joined with.
own_mark=/var/lib/losos-edge-own-address
reply=$RUNTIME_DIRECTORY/reply

say() {
  [ "$(cat "$ANSWER" 2>/dev/null)" = "$1" ] && return
  install -d -m 0755 "$(dirname "$ANSWER")"
  printf '%s\n' "$1" >"$ANSWER.new"
  chmod 0644 "$ANSWER.new"
  mv "$ANSWER.new" "$ANSWER"
}
swarm() { docker info --format "{{.Swarm.$1}}"; }
# Whether the Swarm this box is in is a gateway's: noted when it joined.
theirs() {
  local node
  node=$(swarm NodeID)
  [ -n "$node" ] && [ "$node" = "$(cat "$mark" 2>/dev/null)" ]
}
# No gateway takes this box in now, which does not end a Swarm it is in.
settle() {
  if theirs; then say here; else say none; fi
  exit 0
}
# This box's own Swarm has no other node and no service.
alone() {
  local nodes services
  nodes=$(docker node ls -q 2>/dev/null) || return 1
  services=$(docker service ls -q 2>/dev/null) || return 1
  [ "$(wc -w <<<"$nodes")" -eq 1 ] && [ -z "$services" ]
}
keep() {
  swarm NodeID >"$mark.new"
  chmod 0644 "$mark.new"
  mv "$mark.new" "$mark"
  # An edge decides what its Swarm publishes, so the box opens none of it
  # (ports-plugin.nix).
  systemctl try-restart losos-docker-ports-plugin-mesh.service || true
}

[ -n "$url" ] || settle

# The secret the box registers with, made here if it never used an edge.
if [ ! -s "$TOKEN_FILE" ]; then
  install -d -m 0700 "$(dirname "$TOKEN_FILE")"
  head -c 32 /dev/urandom | od -An -vtx1 | tr -d ' \n' >"$TOKEN_FILE.new"
  sync "$TOKEN_FILE.new"
  mv "$TOKEN_FILE.new" "$TOKEN_FILE"
fi
code=$(
  jq -n --arg box "$BOX" --arg hostname "$HOSTNAME" --rawfile token "$TOKEN_FILE" \
    '{ appliance_id: $box, hostname: $hostname, token: ($token | sub("\\s+$"; "")) }' |
    curl -sS --max-time 20 -o "$reply" -w '%{http_code}' --json @- "$url/cluster/lan"
) || code=000
case "$code" in
200) ;;
# It has no Swarm for its network, or not for this box.
403 | 404) settle ;;
*)
  echo "$url does not hand out its Swarm yet (HTTP $code); asking again"
  if theirs; then say here; fi
  exit 0
  ;;
esac
address=$(jq -r .server_addr "$reply")
token=$(jq -r .token "$reply")
rm -f "$reply"
# This box's address on the gateway's network. Left to itself, Docker tells the
# others the one it has inside its own namespace, which nobody can reach.
own=$(ip -j route get "${address%:*}" 2>/dev/null | jq -r '.[0].prefsrc // empty') || own=

case "$(swarm LocalNodeState)" in
active)
  # Read first: `grep -q` ends early, and the broken pipe would count as no
  # match.
  managers=$(docker info --format '{{range .Swarm.RemoteManagers}}{{println .Addr}}{{end}}')
  if [ "$(cat "$swarm_mark" 2>/dev/null)" = "$(cut -d- -f1-3 <<<"$token")" ] &&
    { [ -z "$own" ] || [ "$(cat "$own_mark" 2>/dev/null)" = "$own" ]; } &&
    { theirs || grep -Fxq "$address" <<<"$managers"; }; then
    follow "$managers" "$address"
    theirs || keep
    say here
    exit 0
  fi
  if theirs; then
    echo "the gateway has a new Swarm, or this box a new address: joining again"
  elif ! alone; then
    # The boxes' own Swarm is in use. It stays.
    say none
    exit 0
  fi
  # First, or lososd starts a Swarm between the leave and the join.
  say here
  docker swarm leave --force
  ;;
error) docker swarm leave --force ;;
# lososd is opening it, or a join is under way.
locked | pending) exit 0 ;;
esac

# First, so a power cut after the join does not leave a Swarm nobody knows.
cut -d- -f1-3 <<<"$token" >"$swarm_mark"
printf '%s\n' "$own" >"$own_mark"
docker swarm join --data-path-addr "$(cat /run/losos-swarm-net/address)" \
  ${own:+--advertise-addr "$own"} --token "$token" "$address"
keep
say here
echo "joined the Swarm of $url as a worker"
