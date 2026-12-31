# losos-store-sync, part four (modules/store/sync.nix): what has no record any
# more, and the start of what is new.

# Anything whose record went away loses its unit or its stack, its
# credentials and its manifest. A unit is stopped before its file goes.
listed() { printf '%s\n' "${expected[@]}" | grep -Fxq "$1"; }
forget() {
  rm -rf "$state/credentials/${1:?}" "$state/launchers/${1:?}" "$state/sources/${1:?}" \
    "$state/mcp/${1:?}.json" "$state/services/${1:?}.json" \
    "$traefikDir/losos-store-${1:?}.yml"
}
for f in "$qdir"/*.container; do
  [[ -e "$f" ]] || continue
  base=$(basename "$f" .container)
  listed "$base.container" && continue
  [[ "$dry" == 1 ]] || systemctl stop "$base.service" > /dev/null 2>&1 || true
  rm -f "$f"
  forget "${base#losos-store-mcp-}"
done
for held in "$stacks"/store-*/; do
  [[ -e "$held/account" ]] || continue
  name=$(basename "$held")
  listed "$name" && continue
  # Its deploy, which writes the route, stops before the route goes.
  [[ "$dry" == 1 ]] || take_down "$name"
  forget "${name#store-}"
done
# What was said about the start of something that is gone.
for f in "$state/deploys"/*.json; do
  [[ -e "$state/installed/$(basename "$f")" ]] || rm -f "$f"
done
# A unit of its own for each service, from before they were stacks. The
# same record is a stack by now, so only the unit goes.
for f in "$udir"/losos-store-service-*.service; do
  [[ -e "$f" ]] || continue
  [[ "$dry" == 1 ]] || systemctl stop "$(basename "$f")" || true
  rm -f "$f"
done

if [[ "$dry" != 1 ]]; then
  systemctl daemon-reload
  # Only what changed starts again; the rest just has to be up. None is
  # waited for: one that does not start must not hold back the others.
  for unit in "${renewed[@]}"; do
    systemctl restart --no-block "$unit"
  done
  for file in "${expected[@]}"; do
    [[ "$file" == *.container ]] || continue
    systemctl start --no-block "${file%.container}.service"
  done
  # Fetching a service's image can take long, and the next record waits
  # for this script: the deploys go on without it.
  for unit in "${changed[@]}"; do
    systemctl restart --no-block "$unit"
  done
  # One that was cut short goes on; one that is running is left alone.
  for unit in "${waiting[@]}"; do
    systemctl start --no-block "$unit"
  done
fi
printf 'losos-store-sync: %s install(s) written\n' "${#expected[@]}"
