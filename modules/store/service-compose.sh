# The Compose file of a store service, for losos-store-sync
# (modules/store/service-stack.nix): the Store's own, written down so that an
# administrator can start from it, and the stack of one they wrote.

# record, traits, the program that renders it, the stack's folder. A secret's
# file is empty here: its value stays in the record, and lososd fills it in
# for the administrator who opens the file (backend/src/store/service_editor.rs).
stores_compose() {
  local key
  rm -rf "$4/stores.new"
  mkdir -p "$4/stores.new/files"
  jq --argjson traits "$2" -f "$3" "$1" | yq -p json -o yaml > "$4/stores.new/compose.yaml"
  while read -r key; do
    : > "$4/stores.new/files/$key"
  done < <(jq -r '.secrets[]' <<< "$2")
  rm -rf "$4/stores"
  mv "$4/stores.new" "$4/stores"
}

# id, account, data, the stack's folder, the folder of its Compose file, the
# uid of the account's Docker. The port of its page goes to stdout, a refusal
# to stderr.
own_stack() {
  local report="$4/report.json" taken
  taken=$(taken_ports "" "$1")
  if ! losos-app-shape --service="$3" --release="$1" --run-as="$2" \
    --reserved="$reserved" --taken="$taken" --report="$report" --daemon-uid="$6" \
    --source "$5/files" --held "$4/draft" < "$5/compose.yaml" 2> "$4/shape.err"; then
    jq -r 'select(.ok == false).refusal' "$report" 2> /dev/null | grep . >&2 \
      || tail -n 1 "$4/shape.err" >&2
    return 1
  fi
  jq -r '.port // empty' "$report"
}
