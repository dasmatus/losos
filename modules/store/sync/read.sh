# losos-store-sync, part one (modules/store/sync.nix): which records there
# are, and which of them may be believed. sync.nix sets the paths and limits.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
log() { printf 'losos-store-sync: %s\n' "$*" >&2; }

# A record that is not run says why where the Store's page looks for it. $1
# is a clean id by now, never a path.
refuse() {
  log "refusing $1: $2"
  report_deploy "$state/deploys/$1.json" failed "The box does not run this: $2"
}

# A service's stack, off its account's Docker.
take_down() {
  [[ "$dry" == 1 ]] && return 0
  systemctl stop "losos-store-stack@${1#store-}.service" || true
  hold_files "$1"
  losos-stack down "$(< "$stacks/$1/account")" "$1" || log "$1 did not stop"
  losos-app-pool rest "$1" || true
}

# A record is trusted only while root owns it and neither its group nor
# anybody else can write it. This is the line an unprivileged install cannot
# cross: a file in a world-writable directory never becomes a root-started
# unit, whatever it says.
trusted() {
  local path="$1" owner mode
  if [[ ! -e "$path" || -L "$path" ]]; then
    log "refusing $path: missing or a symlink"
    return 1
  fi
  owner=$(stat -c %u "$path")
  mode=$(stat -c %a "$path")
  if [[ "$owner" != "$trustUid" ]]; then
    log "refusing $path: owned by uid $owner, not uid $trustUid"
    return 1
  fi
  if (( (8#$mode & 022) != 0 )); then
    log "refusing $path: mode $mode is group/other writable"
    return 1
  fi
}

mkdir -p "$qdir" "$udir" "$stacks" "$state/deploys" "$state/credentials" "$state/mcp" "$state/services" "$state/launchers"
registriesJson=$(jq -nc --arg r "$registries" '$r | split(" ") | map(select(. != ""))')

# The ids come from every shape lososd may write: `store.json` with an
# `installed` array, the registry's `installed.json` with `items`, and one
# file per install under `installed/`. The per-install file is always the
# source of the record's contents.
ids=""
if [[ -e "$state/store.json" ]]; then
  trusted "$state" || exit 0
  trusted "$state/installed" || exit 0
  trusted "$state/store.json" || exit 0
  ids=$(jq -r '(.installed // []) | .[] | (.id // .) | tostring' "$state/store.json" 2>/dev/null) || {
    log "store.json is not valid JSON; nothing is generated"
    exit 0
  }
fi
if [[ -e "$state/installed.json" ]] && trusted "$state/installed.json"; then
  ids="$ids
$(jq -r '((.items // .) | .[]) | (.id // .itemId // .) | tostring' "$state/installed.json" 2>/dev/null || true)"
fi
if [[ -d "$state/installed" ]]; then
  ids="$ids
$(find "$state/installed" -maxdepth 1 -type f -name '*.json' -printf '%f\n' | sed 's/\.json$//')"
fi
ids=$(printf '%s\n' "$ids" | sed '/^$/d' | sort -u)
