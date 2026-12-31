# The ports something else on the box listens on, so that two cannot both
# claim one: `port=name`, with commas between. Read by the job of an app
# (modules/apps/job.nix) and by losos-store-sync.
#
# The app and the store service it asks for, which do not count. $appsDir,
# $storeFile and $builtinTaken say where to look.
taken_ports() {
  local other
  {
    for other in "$appsDir"/*/app.json; do
      [[ -e "$other" ]] || continue
      jq -r --arg me "$1" \
        'select(.release != $me and .appPort != null) | "\(.appPort)=\(.release)"' "$other"
    done
    # A store service's page (backend/store-core/src/page.rs).
    [[ ! -e "$storeFile" ]] || jq -r --arg me "$2" '(.installed // [])[]
      | objects | select(.kind == "service" and .id != $me and (.values.port | type) == "number")
      | "\(.values.port)=\(.name | gsub("[,=]"; " "))"' "$storeFile"
    [[ -z "$builtinTaken" ]] || printf '%s\n' "$builtinTaken"
  } | paste -sd, -
}
