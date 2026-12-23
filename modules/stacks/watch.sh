# losos-stack, part three (modules/stacks.nix): sending a stack to the Swarm
# and seeing how it went. `docker stack deploy` ends well even when Swarm
# rolls the update back, so the services themselves are asked.
services() {
  docker service ls --quiet --filter "label=com.docker.stack.namespace=$name"
}

# Whether Swarm starts the service again however it ended, so that one which
# ends is never done.
always() {
  [[ "$(docker service inspect --format '{{.Spec.TaskTemplate.RestartPolicy.Condition}}' "$1")" == any ]]
}

# Whether every copy the service wants is running now.
complete() {
  local running wanted
  IFS=/ read -r running wanted < <(docker service ls --filter "id=$1" --format '{{.Replicas}}')
  [[ "$running" == "${wanted%% *}" ]]
}

# One word for the whole stack: ok, wait or failed.
state() {
  local ids id word=ok update
  ids=$(services)
  [[ -n "$ids" ]] || { echo wait; return; }
  for id in $ids; do
    update=$(docker service inspect --format '{{with .UpdateStatus}}{{.State}}{{end}}' "$id")
    case "$update" in
      rollback* | paused) echo failed; return ;;
      updating) word='wait' ;;
    esac
    if ! complete "$id"; then
      # A service that runs once and ends has done its work.
      if always "$id" || [[ "$(docker service ps --format '{{.CurrentState}}' "$id" | head -n 1)" != Complete* ]]; then
        word='wait'
      fi
    fi
  done
  echo "$word"
}

# Why a service does not run: Swarm's words, then the service's own.
explain() {
  local id
  for id in $(services); do
    docker service ps --no-trunc --format '{{.Name}}: {{.CurrentState}} {{.Error}}' "$id" | head -n 3 >&2 || true
    timeout 20 docker service logs --raw --tail 20 "$id" >&2 || true
  done
}

# Wait until the stack has run steadily for ten seconds, or has failed.
settled() {
  local start=$SECONDS steady=0
  while ((SECONDS - start < 900)); do
    case "$(state)" in
      failed) return 1 ;;
      ok) steady=$((steady + 1)) ;;
      *) steady=0 ;;
    esac
    ((steady < 5)) || return 0
    # A first start that only ever ends: no copy up, and two ended ones, which
    # is all Swarm keeps beside the next (own_swarm's history limit). One that
    # waited for another service that way may run by now.
    if [[ ! -e "$root/current" ]] && ((SECONDS - start > 240)); then
      local id ends
      for id in $(services); do
        ! complete "$id" || continue
        ends='Failed\|Rejected'
        ! always "$id" || ends+='\|Complete'
        [[ "$(docker service ps --filter desired-state=shutdown --format '{{.CurrentState}}' "$id" \
          | grep -c "^\($ends\)")" -lt 2 ]] || return 1
      done
    fi
    sleep 2
  done
  return 1
}

# The version's own port answers on the box, for an app that has one.
answers() {
  local port
  port=$(< "$1/port")
  [[ -n "$port" ]] || return 0
  local until=$((SECONDS + 300))
  until (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null; do
    ((SECONDS < until)) || { say "nothing answers on port $port"; return 1; }
    sleep 2
  done
}

send() {
  (cd "$1" && docker stack deploy --detach=true --prune --resolve-image never \
    --compose-file stack.json "$name" >&2) && settled && answers "$1"
}
