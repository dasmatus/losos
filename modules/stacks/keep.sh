# losos-stack, part four (modules/stacks.nix): what is asked for, and what is
# kept of the version that works.

# What is asked for moves to `work`, so a later request never changes the
# files this deploy reads. One cut short is taken up again. Whoever writes
# `next` for a running deploy holds the same lock.
take_next() {
  exec 8> "$held/.lock"
  flock 8
  [[ -e "$root/current" || ! -e "$root/kept" ]] || mv "$root/kept" "$root/current"
  if [[ -e "$root/next/stack.json" ]]; then
    rm -rf "$root/work"
    mv "$root/next" "$root/work"
  fi
  exec 8>&-
  # A save cut short may have left the route behind the version it belongs to.
  open_route
  [[ -e "$root/work/stack.json" ]]
}

# The route to a store service's port, from the version that works. One that
# failed is never `current`, so its route never replaces the old one.
open_route() {
  local file
  [[ -e "$root/current/route-file" ]] || return 0
  file=$(< "$root/current/route-file")
  if [[ -s "$root/current/route" ]]; then
    install -m 0644 "$root/current/route" "$file.tmp"
    mv -f "$file.tmp" "$file"
  else
    rm -f "$file"
  fi
}

# The stack that works: its file without what its secrets hold, and nothing
# left of the one before that nothing uses any more.
keep() {
  local old="" image kind known part
  [[ -e "$root/current/images.txt" ]] && old=$(cut -d' ' -f1 "$root/current/images.txt")
  rm -rf "$root/kept" "$root/keeping"
  mkdir -m 0700 "$root/keeping"
  jq '(.secrets, .configs) |= ((. // {}) | map_values({ external: true, name }))' \
    "$root/work/stack.json" > "$root/keeping/stack.json"
  cp "$root/work/images.txt" "$root/work/port" "$root/keeping/"
  for part in asked route route-file; do
    [[ ! -e "$root/work/$part" ]] || cp "$root/work/$part" "$root/keeping/"
  done
  # Whole before the old one goes: `take_next` finishes a move cut short.
  mv "$root/keeping" "$root/kept"
  rm -rf "$root/old"
  [[ ! -e "$root/current" ]] || mv "$root/current" "$root/old"
  mv "$root/kept" "$root/current"
  open_route
  rm -rf "$root/old" "$root/work"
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
  unpin_images
  docker image prune --force > /dev/null || true
  # Folders of mounted files no stack names.
  local files version
  files=$(mounted_files)
  [[ -d "$files" ]] || return 0
  for version in "$files"/*; do
    grep -Fq "$version" "$root/current/stack.json" || rm -rf "$version"
  done
}

# Where the files a stack mounts are (backend/apps-core/src/compose/place.rs).
mounted_files() {
  local place=${name#app-}
  [[ "$name" == app-* ]] || place="$name.files"
  printf '%s\n' "/var/lib/losos-stacks/$account/$place"
}
