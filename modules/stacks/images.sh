# losos-stack, part two (modules/stacks.nix): the images of a stack.

# Every image of a stack on the box before its services start, so a wrong
# name or no way out is said as that, and not as a task that never runs. One
# the app wants fresh is fetched again, and the one on the box does if it
# cannot be. What came as an archive is never looked for elsewhere.
have_images() {
  local archive image platform pull try loaded=""
  while read -r archive; do
    [[ -n "$archive" ]] || continue
    loaded+=$(docker load --input "$archive" | sed -n 's/^Loaded image: //p')$'\n'
  done < "$1/archives.txt"
  while read -r image platform pull; do
    [[ -n "$image" ]] || continue
    [[ "$platform" != - ]] || platform=""
    if docker image inspect "$image" > /dev/null 2>&1; then
      [[ "$pull" == fresh ]] || continue
      ! grep -Fxq -- "$image" <<< "$loaded" || continue
      fetch || say "$image could not be fetched again, so the one on the box is used"
      continue
    fi
    for try in 1 2 3; do
      fetch && continue 2
      sleep $((try * 5))
    done
    say "The image $image could not be fetched."
    return 1
  done < "$1/images.txt"
}
fetch() {
  say "fetching $image"
  docker pull --quiet ${platform:+--platform "$platform"} "$image" > /dev/null
}

# A tag can hold another image tomorrow. Each service gets a tag of the box's
# own that says what the image is, so going back starts the image that ran.
pin_images() {
  local file="$1/stack.json" image id pin
  while read -r image; do
    [[ "$image" != losos-held:* ]] || continue
    id=$(docker image inspect --format '{{.Id}}' "$image") || continue
    id=${id#sha256:}
    pin="losos-held:$name.${id:0:16}"
    docker image tag "$image" "$pin"
    jq --arg from "$image" --arg to "$pin" \
      '.services |= map_values(if .image == $from then .image = $to else . end)' "$file" > "$file.tmp"
    mv "$file.tmp" "$file"
  done < <(jq -r '.services[].image' "$file" | sort -u)
}

# The box's own tags of this stack that the working version does not use.
unpin_images() {
  local pin
  while read -r pin; do
    grep -Fq "\"$pin\"" "$root/current/stack.json" 2> /dev/null \
      || docker image rm "$pin" > /dev/null 2>&1 || true
  done < <(docker image ls --format '{{.Repository}}:{{.Tag}}' --filter "reference=losos-held:$name.*")
}
