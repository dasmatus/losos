# losos-stack, part three (modules/stacks.nix): up, down and tidy. The last
# line on stderr is the one the owner reads.

# The stack that works: its file without what its secrets hold, and nothing
# left of the one before that nothing uses any more.
keep() {
  local old="" image kind known
  [[ -e "$root/current/images.txt" ]] && old=$(cut -d' ' -f1 "$root/current/images.txt")
  rm -rf "$root/kept"
  mkdir -m 0700 "$root/kept"
  jq '(.secrets, .configs) |= ((. // {}) | map_values({ external: true, name }))' \
    "$root/next/stack.json" > "$root/kept/stack.json"
  cp "$root/next/images.txt" "$root/next/archives.txt" "$root/kept/"
  [[ ! -e "$root/next/asked" ]] || cp "$root/next/asked" "$root/kept/"
  rm -rf "$root/current"
  mv "$root/kept" "$root/current"
  rm -rf "$root/next"
  for kind in secret config; do
    known=$(jq -r ".${kind}s[].name" "$root/current/stack.json")
    docker "$kind" ls --filter "label=com.docker.stack.namespace=$name" --format '{{.Name}}' \
      | while read -r one; do
        grep -Fxq -- "$one" <<< "$known" || docker "$kind" rm "$one" > /dev/null || true
      done
  done
  # Images only the old one used; Docker keeps any that is still in use.
  for image in $old; do
    grep -Fq "$image " "$root/current/images.txt" || docker image rm "$image" > /dev/null 2>&1 || true
  done
  docker image prune --force > /dev/null || true
  # Folders of mounted files no stack names.
  local files="/var/lib/losos-stacks/$account/${name#app-}" version
  if [[ "$name" == app-* && -d "$files" ]]; then
    for version in "$files"/*; do
      grep -Fq "$version" "$root/current/stack.json" || rm -rf "$version"
    done
  fi
}

up() {
  if [[ ! -e "$root/next/stack.json" ]]; then
    [[ -e "$root/current/stack.json" ]] || { say "there is no stack $name"; return 3; }
    say "$name is unchanged"
    return 0
  fi
  use_account "$account" || { say "This account is closed on the box now."; return 1; }
  own_swarm || return 1
  have_images "$root/next" || return 1
  settle_order "$root/next"
  if send "$root/next"; then
    keep
    return 0
  fi
  explain
  # A service may listen on a port neither its file nor its image names. Its
  # new copy could then never start beside the old one: once more in turn.
  if [[ -e "$root/current" ]] && grep -Fq '"start-first"' "$root/next/stack.json"; then
    say "once more, stopping each old copy first"
    stop_first "$root/next/stack.json" ""
    if send "$root/next"; then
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
  rm -rf "$root/next"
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
  [[ "$name" != app-* ]] || rm -rf "/var/lib/losos-stacks/$account/${name#app-}"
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
  # Tidy's: the old account's copy of a stack that may run on another now.
  clear) down ;;
  *) say "unknown action $action"; exit 2 ;;
esac
