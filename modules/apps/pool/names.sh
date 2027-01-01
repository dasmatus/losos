# losos-app-pool, part one (modules/apps/pool.nix): which app it is about,
# what is noted of it, and the volume driver.
state=/var/lib/losos-app-pool
run=/run/losos-app-pool
volumes=/var/lib/losos-volumes/notshared
stacks=/var/lib/losos-stacks/held
say() { echo "losos-app-pool: $*" >&2; }

# The app or store service `$1`, named as its stack is: `app-<release>` or
# `store-<id>`. Its folder on the box is `path`; `old` and `new` are beside
# it while its files move.
use_app() {
  key=$1
  [[ "$key" =~ ^(app|store)-[a-z0-9][a-z0-9_-]*$ ]] || { say "$key is no app"; return 2; }
  case "$key" in
    app-*) parent=$appsRoot ;;
    store-*) parent=$storeRoot ;;
  esac
  path="$parent/${key#*-}"
  old="$parent/.${key#*-}.before-pool"
  new="$parent/.${key#*-}.from-pool"
  mark="$state/$key"
}

# How far the app is, as one word on disk, so that a power cut at any point
# leaves a step that can be taken again:
#
#   new      a volume is being made for an app with no files yet
#   copying  its files are being copied to the volume; the folder counts
#   trying   they are in the volume; the folder is kept as `old`
#   pooled   they are in the volume alone
#   homing   they are being copied back; the volume counts
#   home     they are back; the volume is still to go
#   local    it stays on this box, and `why` says for what reason
phase() { cat "$mark/phase" 2> /dev/null || true; }
set_phase() {
  mkdir -p "$mark"
  printf '%s\n' "$1" > "$mark/phase.new"
  sync "$mark/phase.new"
  mv "$mark/phase.new" "$mark/phase"
  sync "$mark"
}
stay_local() {
  say "$key stays on this box: $1"
  printf '%s\n' "$1" > "$mark/why"
  set_phase 'local'
}

# One call to the volume driver of the owner's Docker, as Docker makes them:
# where the volume is, or how it is (`Get`).
driver() {
  local answer why
  answer=$(curl -sS --max-time 600 --unix-socket /run/losos-volumes/notshared.sock \
    --data-binary "$2" "http://volumes/VolumeDriver.$1") || return 1
  why=$(jq -r '.Err // ""' <<< "$answer")
  [[ -z "$why" ]] || { say "$key: $why"; return 1; }
  jq -r '.Mountpoint // .Volume.Status.state // ""' <<< "$answer"
}
named() { jq -nc --arg name "$(< "$mark/volume")" --arg id box:apps '{ Name: $name, ID: $id }'; }

# The volume's name: every paired box makes one for its own Nextcloud, so it
# holds the box too, in a way a box keeps through a new installation.
name_volume() {
  local code
  code=$(tr -d '[:space:]' 2> /dev/null < "$codeFile") || code=""
  [[ -n "$code" ]] || { say "the box has no recovery code yet"; return 1; }
  mkdir -p "$mark"
  printf 'box-%s.%s\n' "$(printf 'losos-volume-owner-v1:%s' "$code" | sha256sum | cut -c 1-12)" \
    "$key" > "$mark/volume"
}

# How big a new volume may be, in GiB, or nothing when there is no pool with
# three copies, or too little room for `$1` bytes. A volume takes only what
# is written to it, and its size can never change.
room_for() {
  "$volumesBin" survey | jq -r --argjson used "$1" '
    (.room / 1073741824 | floor) as $room
    | if .on and .copies == 3 and $room >= 10 and .room >= 2 * $used
      then ([$room, 1024] | min) else empty end'
}

# How many apps are in the pool. The owner's Docker may have 16 volumes
# mounted, and a few are left for what the owner's files ask for.
pooled() { grep -Lx 'local' "$state"/*/phase 2> /dev/null | wc -l; }
may_pool() {
  [[ "$enabled" == 1 && ! -e "$run/stay-home" && -S /run/losos-volumes/notshared.sock ]] \
    && (($(pooled) < 12))
}
