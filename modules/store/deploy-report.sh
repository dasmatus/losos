# How the start of a store install went, for the Store's page: read by the
# `services` plugin (backend/plugins/services), written by losos-store-sync
# and by losos-store-stack@ (modules/store/deploy.nix).

# file, phase, message
report_deploy() {
  jq -n --arg phase "$2" --arg message "${3:-}" \
    '{ phase: $phase, message: (if $message == "" then null else $message end) }' > "$1.tmp"
  chmod 0644 "$1.tmp"
  mv -f "$1.tmp" "$1"
}
