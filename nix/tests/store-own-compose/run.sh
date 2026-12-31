# The run of nix/tests/store-own-compose.nix. $listed is the Store's list.
set -euo pipefail

work=$(mktemp -d)
state="$work/store"
stacks="$work/stacks"
mkdir -p "$state/installed" "$work"/{quadlets,units,traefik,apps}
export LOSOS_STORE_DIR="$state" LOSOS_STORE_STACKS_DIR="$stacks"
export LOSOS_STORE_QUADLET_DIR="$work/quadlets" LOSOS_STORE_UNIT_DIR="$work/units"
export LOSOS_STORE_DATA_DIR="$work/data" LOSOS_STORE_TRAEFIK_DIR="$work/traefik"
export LOSOS_STORE_SOCKET_DIR="$work/run" LOSOS_APPS_DIR="$work/apps"
export LOSOS_STORE_DRY_RUN=1 LOSOS_STORE_TRUST_UID
LOSOS_STORE_TRUST_UID=$(id -u)
umask 022

fail() {
  echo "FAIL: $*" >&2
  exit 1
}
# What runs, or is about to: the parts the two versions must agree on. A
# secret's name ends in a hash, and its target may be written as a path.
service_of() {
  jq -S '.services.service
    | { image, user, command, healthcheck, networks, cap_drop,
        environment: (.environment | del(.LOSOS_STORE_ID, .LOSOS_STORE_KIND)),
        volumes: [.volumes[] | { source, target }],
        secrets: [(.secrets // [])[] | .target | split("/") | last] }' \
    "$stacks/store-$1/next/stack.json"
}
# id, then a jq program for its record.
change() {
  jq "$2" "$state/installed/$1.json" > "$work/record"
  mv "$work/record" "$state/installed/$1.json"
}
report() { jq -r "$2" "$state/deploys/$1.json"; }

count=$(jq length "$listed")
for ((i = 0; i < count; i++)); do
  jq --argjson i "$i" '.[$i] | {
      id: "svc-\($i)", kind: "service", name, source: "dockerhub", target: "box",
      installRef: "\(.image):latest",
      values: { port: (20000 + $i), frontPort: (30000 + $i), TOKEN: "a$b: 'x' #1", NUM: 5 }
    }' "$listed" > "$state/installed/svc-$i.json"
done
jq -s '{ installed: ., shares: [] }' "$state"/installed/*.json > "$state/store.json"

echo "=== the Store's version of $count services ==="
losos-store-sync
for ((i = 0; i < count; i++)); do
  service_of "svc-$i" > "$work/stores-$i"
  own="$state/sources/svc-$i/source"
  mkdir -p "$own"
  cp -r "$stacks/store-svc-$i/stores/." "$own"
  change "svc-$i" '.compose = { revision: "a", storesPort: .values.port }'
done

echo "=== the same, from the Compose files ==="
losos-store-sync
for ((i = 0; i < count; i++)); do
  [[ ! -e "$state/deploys/svc-$i.json" ]] || fail "svc-$i: $(report "svc-$i" .message)"
  service_of "svc-$i" | diff "$work/stores-$i" - || fail "svc-$i is not the same service"
done

echo "=== one is changed ==="
own="$state/sources/svc-0/source"
compose() {
  yq -i "$1" "$own/compose.yaml"
  change svc-0 ".compose.revision = \"$2\""
  losos-store-sync
}
image() { jq -r .services.service.image "$stacks/store-svc-0/next/stack.json"; }
compose '.services.service.image = "docker.io/library/nginx:1.27" | .x-losos.port = 23456' b
[[ $(image) == docker.io/library/nginx:1.27 ]] || fail "the change is not in the stack"
jq -e '.http.services[].loadBalancer.servers == [{ url: "http://127.0.0.1:23456" }]' \
  "$stacks/store-svc-0/next/route" > /dev/null || fail "the route has another port"

echo "=== the box refuses one ==="
compose '.services.service.privileged = true | .services.service.image = "evil:1"' c
[[ $(report svc-0 .phase) == failed ]] || fail "a refusal is not reported"
report svc-0 .message | grep -q privileged || fail "the reason is not said: $(report svc-0 .message)"
[[ $(image) == docker.io/library/nginx:1.27 ]] || fail "a refused file took the place of the last one"

echo "=== a port of another service ==="
compose 'del(.services.service.privileged) | .x-losos.port = 20001' d
[[ $(report svc-0 .phase) == failed ]] || fail "two services have one port"
report svc-0 .message | grep -q 20001 || fail "the reason is not said: $(report svc-0 .message)"

echo "=== back to the Store's ==="
rm -r "$state/sources/svc-0"
change svc-0 'del(.compose)'
losos-store-sync
service_of svc-0 | diff "$work/stores-0" - || fail "it is not the Store's again"
echo "own Compose files: PASS, $count services"
