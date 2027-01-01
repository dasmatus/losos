# losos-stack, part five (modules/stacks.nix): a stack that stands still
# while its files move (modules/apps/pool.nix).

# Every service at no copies, and no container left that has a file open.
halt() {
  local id until=$((SECONDS + 180))
  use_account "$account" || return 1
  for id in $(services); do
    docker service scale --detach "$id=0" > /dev/null
  done
  while [[ -n "$(docker ps --quiet --filter "label=com.docker.stack.namespace=$name")" ]]; do
    ((SECONDS < until)) || { say "$name did not stop"; return 1; }
    sleep 1
  done
}

# The version that works, deployed again: its file says how many copies.
resume() {
  [[ -e "$root/current/stack.json" ]] || return 0
  use_account "$account" && own_swarm || return 1
  send "$root/current" || { explain; return 1; }
}
