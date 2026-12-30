# The files a store service needs before its first start, for losos-store-sync
# (modules/store/service-stack.nix). A file that is there is the owner's.

# record, data, Home Assistant's settings
first_files() {
  local image
  image=$(jq -r '.image | sub("@.*$"; "") | split("/") | last | sub(":.*$"; "")' "$1")
  [[ "$image" == home-assistant && ! -e "$2/configuration.yaml" ]] || return 0
  # It answers nobody behind a proxy it was not told of, so a first start
  # without this is a page that says "400: Bad Request".
  mkdir -p "$2/themes"
  : >> "$2/automations.yaml"
  : >> "$2/scripts.yaml"
  : >> "$2/scenes.yaml"
  cat "$3" > "$2/configuration.yaml"
  chown -R --reference="$2" "$2/themes" "$2"/*.yaml
}
