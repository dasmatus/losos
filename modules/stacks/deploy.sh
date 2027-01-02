# losos-stack, part six (modules/stacks.nix): up, down and tidy. The last
# line on stderr is the one the owner reads.

up() {
  if ! take_next; then
    [[ -e "$root/current/stack.json" ]] || { say "there is no stack $name"; return 3; }
    say "$name is unchanged"
    return 0
  fi
  use_account "$account" || { say "This account is closed on the box now."; return 1; }
  own_swarm || return 1
  printf '%s\n' "$port" > "$root/work/port"
  # An older build left tags in the version to go back to: held before new
  # images can take them.
  [[ ! -e "$root/current/stack.json" ]] || pin_images "$root/current"
  have_images "$root/work" || return 1
  pin_images "$root/work"
  settle_order "$root/work"
  if send "$root/work"; then
    keep
    return 0
  fi
  explain
  # A service may listen on a port neither its file nor its image names. Its
  # new copy could then never start beside the old one: once more in turn.
  if [[ -e "$root/current" ]] && grep -Fq '"start-first"' "$root/work/stack.json"; then
    say "once more, stopping each old copy first"
    stop_first "$root/work/stack.json" ""
    if send "$root/work"; then
      keep
      return 0
    fi
    explain
  fi
  if [[ -e "$root/current/stack.json" ]]; then
    if send "$root/current"; then
      say "The new version did not work, so the box went back to the one before it."
    else
      say "The new version did not work, and neither did going back to the one before it."
    fi
  else
    docker stack rm "$name" > /dev/null || true
    say "It did not start. Its last words are in the job log."
  fi
  rm -rf "$root/work"
  unpin_images
  return 3
}

down() {
  local image images=""
  [[ ! -e "$root/current/images.txt" ]] || images=$(< "$root/current/images.txt")
  [[ ! -e "$gone/$account.$name" ]] || images=$(< "$gone/$account.$name")
  # A closed account has no daemon to ask, so the name is left for `tidy`.
  if ! use_account "$account"; then
    mkdir -p "$gone"
    printf '%s\n' "$images" > "$gone/$account.$name"
    rm -rf "$root"
    return 0
  fi
  if [[ "$(docker info --format '{{.Swarm.ControlAvailable}}')" == true ]]; then
    docker stack rm "$name" >&2
    local until=$((SECONDS + 180))
    while [[ -n "$(docker ps --all --quiet --filter "label=com.docker.stack.namespace=$name")" ]]; do
      ((SECONDS < until)) || { say "$name did not stop"; return 1; }
      sleep 1
    done
  fi
  while read -r image _; do
    [[ -z "$image" ]] || docker image rm "$image" > /dev/null 2>&1 || true
  done <<< "$images"
  rm -rf "$(mounted_files)"
  root=/nonexistent unpin_images
  rm -f "$gone/$account.$name"
}

gone=/var/lib/losos-stacks/gone
if [[ "$action" == tidy ]]; then
  for left in "$gone"/*; do
    [[ -e "$left" ]] || continue
    left=$(basename "$left")
    systemctl cat "losos-docker-${left%%.*}.service" > /dev/null 2>&1 || continue
    # An app put back on the same account since then stays.
    [[ "$(cat "$held/${left#*.}/account" 2> /dev/null)" == "${left%%.*}" ]] && continue
    "$0" clear "${left%%.*}" "${left#*.}" || true
  done
  exit 0
fi

account=${2:?the account it runs as}
name=${3:?the name of the stack}
port=${4:-}
root="$held/$name"
[[ "$name" =~ ^(app|store)-[a-z0-9][a-z0-9_-]*$ ]] || { say "$name is not the name of a stack"; exit 2; }
DOCKER_CONFIG=$(mktemp -d)
export DOCKER_CONFIG
trap 'rm -rf "$DOCKER_CONFIG"' EXIT
# One at a time with whatever moves the app's files (modules/apps/pool.nix),
# unless the caller holds that lock already.
if [[ -z "${LOSOS_STACK_HELD:-}" && "$action" != clear ]]; then
  mkdir -p /run/losos-app-pool
  exec 7> "/run/losos-app-pool/$name.lock"
  flock 7
fi
case "$action" in
  up)
    # Moved to another account: the old one's copy goes first.
    before=$(cat "$root/account" 2> /dev/null || true)
    if [[ -n "$before" && "$before" != "$account" ]]; then
      "$0" clear "$before" "$name"
      rm -rf "$root/current"
    fi
    mkdir -p "$root"
    echo "$account" > "$root/account"
    rm -f "$gone/$account.$name"
    up
    ;;
  down)
    down
    rm -rf "$root"
    ;;
  halt) halt ;;
  resume) resume ;;
  # Tidy's: the old account's copy of a stack that may run on another now.
  clear) down ;;
  *) say "unknown action $action"; exit 2 ;;
esac
