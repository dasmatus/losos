# losos-stack, part one (modules/stacks.nix): the account's Docker and its
# one-box Swarm.
action=${1:?up, down or tidy}
held=/var/lib/losos-stacks/held
say() { echo "losos-stack: $*" >&2; }

# The daemon of an account that is open on this box, up and answering.
use_account() {
  account=$1
  case "$account" in
    notshared) swarm_port=2471 ;;
    shared) swarm_port=2472 ;;
    kindashared) swarm_port=2473 ;;
    *) say "$account runs no stacks"; return 1 ;;
  esac
  export DOCKER_HOST="unix:///run/losos-docker/$account/docker.sock"
  systemctl cat "losos-docker-$account.service" > /dev/null 2>&1 || return 1
  systemctl start "losos-docker-$account.service" || return 1
  local until=$((SECONDS + 600))
  until docker info > /dev/null 2>&1; do
    ((SECONDS < until)) || { say "Docker for $account does not answer"; return 1; }
    sleep 2
  done
}

# The account's own Swarm, made once. It listens on loopback alone: no other
# box joins it, and the mesh's Swarm is another daemon's.
own_swarm() {
  exec 9> "/run/losos-stack-$account.lock"
  flock 9
  local state
  state=$(docker info --format '{{.Swarm.LocalNodeState}}')
  if [[ "$state" == inactive ]]; then
    docker swarm init --listen-addr "127.0.0.1:$swarm_port" \
      --advertise-addr "127.0.0.1:$swarm_port" --task-history-limit 3 > /dev/null
  fi
  local until=$((SECONDS + 120))
  until [[ "$(docker info --format '{{.Swarm.ControlAvailable}}')" == true ]]; do
    ((SECONDS < until)) || { say "the Swarm of $account does not answer"; return 1; }
    sleep 2
  done
  exec 9>&-
}

# Every image of a stack on the box before its services start, so a wrong
# name or no way out is said as that, and not as a task that never runs.
have_images() {
  local archive image platform try
  while read -r archive; do
    [[ -n "$archive" ]] || continue
    docker load --quiet --input "$archive" > /dev/null
  done < "$1/archives.txt"
  while read -r image platform; do
    [[ -n "$image" ]] || continue
    docker image inspect "$image" > /dev/null 2>&1 && continue
    for try in 1 2 3; do
      say "fetching $image"
      docker pull --quiet ${platform:+--platform "$platform"} "$image" > /dev/null && continue 2
      sleep $((try * 5))
    done
    say "The image $image could not be fetched."
    return 1
  done < "$1/images.txt"
}

# Start a service before its old copy stops only when that can work: an image
# that says it listens or keeps data must stop first, whatever its file says.
settle_order() {
  local file="$1/stack.json" svc image
  while read -r svc image; do
    [[ "$(docker image inspect --format '{{len .Config.ExposedPorts}} {{len .Config.Volumes}}' "$image")" == "0 0" ]] \
      || stop_first "$file" "$svc"
  done < <(jq -r '.services | to_entries[]
    | select(.value.deploy.update_config.order == "start-first") | "\(.key) \(.value.image)"' "$file")
}
stop_first() {
  jq --arg svc "$2" '.services |= with_entries(if $svc == "" or .key == $svc then
    .value.deploy.update_config.order = "stop-first"
    | .value.deploy.rollback_config.order = "stop-first" else . end)' "$1" > "$1.tmp"
  mv "$1.tmp" "$1"
}
