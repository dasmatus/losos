# losos-store-sync, part three (modules/store/sync.nix): every record as a
# Podman quadlet (an MCP server) or a stack (a service).
expected=() changed=() waiting=() renewed=()
# The account's data root; only an account open on this box has one.
root_of() {
  jq -e --arg account "$1" 'index($account) != null' <<< "$accounts" > /dev/null || return 1
  if [[ "$1" == notshared ]]; then echo "$dataDir"; else echo "$homeRoot/$1/data/store"; fi
}

for id in $ids; do
  # Never use a record name as a path or a unit name before it is clean.
  [[ "$id" =~ ^[a-z0-9][a-z0-9_-]{0,47}$ ]] || {
    log "refusing id $id: not a store id"
    continue
  }
  record="$state/installed/$id.json"
  trusted "$record" || continue

  # One jq program (store/record.jq) decides whether the record may run
  # at all, and as which open account; it returns a normalised object.
  if ! jq -e --arg id "$id" --argjson registries "$registriesJson" \
    --argjson mcpFrom "$mcpFrom" --argjson mcpTo "$mcpTo" \
    --argjson appsFrom "$appsFrom" --argjson appsTo "$appsTo" --argjson accounts "$accounts" \
    --arg npm "$npmImage" --arg pip "$pipImage" --arg cargo "$cargoImage" \
    -f "$recordJq" "$record" > "$tmp/$id.json" 2> "$tmp/$id.err"; then
    refuse "$id" "$(tail -n 1 "$tmp/$id.err" | sed -E 's/^jq: error[^:]*: //')"
    continue
  fi

  kind=$(jq -r .kind "$tmp/$id.json")
  runAs=$(jq -r .runAs "$tmp/$id.json")
  data=$(root_of "$runAs") || {
    refuse "$id" "$runAs is not open"
    continue
  }
  # The data volume is this install's own folder under the unprivileged
  # account's persisted data domain; no record can name a host path.
  if [[ -L "$data/$id" ]]; then
    refuse "$id" "its data folder is a link"
    continue
  fi
  if [[ "$dry" != 1 && "$kind" == service && "$runAs" == notshared ]]; then
    # Its files may be in the pool. They do not move until it is written.
    hold_files "store-$id"
    losos-app-pool prepare "store-$id" || {
      log "$id stays as it is: its files are on boxes that do not answer"
      expected+=("store-$id")
      continue
    }
  fi
  if [[ "$dry" == 1 ]]; then
    install -d -m 0700 "$data/$id"
  else
    install -d -o "$runAs" -g "$runAs" -m 0700 "$data"
    [[ -d "$data/$id" ]] || install -d -o "$runAs" -g "$runAs" -m 0700 "$data/$id"
  fi

  socket=""
  if [[ "$kind" == service ]]; then
    unit="losos-store-stack@$id" file="store-$id" manifestDir="$state/services"
    held="$stacks/$file"
    # Moved to another account: the old one's copy goes first.
    if [[ -e "$held/account" && "$(< "$held/account")" != "$runAs" ]]; then
      take_down "$file"
    fi
    own=""
    if [[ "$(jq -r .own "$tmp/$id.json")" == true ]]; then
      own="$state/sources/$id/source"
      if ! trusted "$own/compose.yaml"; then
        report_deploy "$state/deploys/$id.json" failed "The Compose file of this service is gone."
        expected+=("$file")
        continue
      fi
    fi
    # What the box refuses leaves the version that runs.
    if ! said=$(losos-store-service-stack "$tmp/$id.json" "$runAs" "$data/$id" "$held" \
      "$traefikDir/losos-store-$id.yml" "$own" 2> "$tmp/$id.err"); then
      cat "$tmp/$id.err" >&2
      report_deploy "$state/deploys/$id.json" failed "$(tail -n 1 "$tmp/$id.err" | cut -c 1-400)"
      expected+=("$file")
      continue
    fi
    printf '%s\n' "$runAs" > "$held/account"
    case "$said" in
      changed) changed+=("$unit.service") ;;
      waiting) waiting+=("$unit.service") ;;
      # It runs already, whatever was asked for in between.
      *) report_deploy "$state/deploys/$id.json" running ;;
    esac
    # Its values are in the stack and Swarm's secrets; an older box kept
    # them here.
    rm -rf "$state/credentials/$id"
  else
    unit="losos-store-mcp-$id" file="losos-store-mcp-$id.container" manifestDir="$state/mcp"
    said=$(mcp_sum)
    mcp_unit
    [[ $(mcp_sum) == "$said" ]] || renewed+=("$unit.service")
  fi
  expected+=("$file")

  # Discovery manifest: no values, no secrets.
  jq -c --arg unit "$unit.service" --arg container "${file%.container}" --arg slug "${id//_/-}" \
    --arg socket "$socket" --arg socat "$socat" -f "$manifestJq" "$tmp/$id.json" > "$tmp/$id.manifest.tmp"
  chmod 0644 "$tmp/$id.manifest.tmp"
  mv -f "$tmp/$id.manifest.tmp" "$manifestDir/$id.json"
done
