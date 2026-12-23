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
  [[ -e "$root/work/stack.json" ]]
}

# The route to a store service's port, now that the service works. A version
# that failed never gets here, so its route never replaces the old one.
open_route() {
  local file
  [[ -e "$root/work/route-file" ]] || return 0
  file=$(< "$root/work/route-file")
  if [[ -s "$root/work/route" ]]; then
    install -m 0644 "$root/work/route" "$file.tmp"
    mv -f "$file.tmp" "$file"
  else
    rm -f "$file"
  fi
}

# The stack that works: its file without what its secrets hold, and nothing
# left of the one before that nothing uses any more.
keep() {
  local old="" image kind known
  [[ -e "$root/current/images.txt" ]] && old=$(cut -d' ' -f1 "$root/current/images.txt")
  open_route
  rm -rf "$root/kept" "$root/keeping"
  mkdir -m 0700 "$root/keeping"
  jq '(.secrets, .configs) |= ((. // {}) | map_values({ external: true, name }))' \
    "$root/work/stack.json" > "$root/keeping/stack.json"
  cp "$root/work/images.txt" "$root/work/port" "$root/keeping/"
  [[ ! -e "$root/work/asked" ]] || cp "$root/work/asked" "$root/keeping/"
  # Whole before the old one goes: `take_next` finishes a move cut short.
  mv "$root/keeping" "$root/kept"
  rm -rf "$root/old"
  [[ ! -e "$root/current" ]] || mv "$root/current" "$root/old"
  mv "$root/kept" "$root/current"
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
  local files="/var/lib/losos-stacks/$account/${name#app-}" version
  if [[ "$name" == app-* && -d "$files" ]]; then
    for version in "$files"/*; do
      grep -Fq "$version" "$root/current/stack.json" || rm -rf "$version"
    done
  fi
}
