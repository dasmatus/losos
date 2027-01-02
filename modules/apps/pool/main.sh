# losos-app-pool, part four (modules/apps/pool.nix): what it can be asked.
umask 022
install -d -m 0700 "$state"
mkdir -p "$run"

# Do `$2` with app `$1`, alone: whoever installs or changes the app holds
# the same lock, and is waited for unless `$3` says otherwise.
alone() {
  use_app "$1" || return
  exec 6> "$run/$key.lock"
  # shellcheck disable=SC2086
  flock ${3:-} 6 || { exec 6>&-; return 0; }
  local done=0
  "$2" || done=1
  exec 6>&-
  return "$done"
}
marked() {
  local one
  for one in "$state"/*/phase; do
    [[ ! -e "$one" ]] || basename "$(dirname "$one")"
  done
}
# The owner's apps and store services that work.
running() {
  local one
  for one in "$stacks"/*/current/stack.json; do
    one=$(dirname "$(dirname "$one")")
    [[ "$(cat "$one/account" 2> /dev/null)" != notshared ]] || basename "$one"
  done
}
leave() {
  mountpoint -q "$path" || return 0
  lift
  let_go || true
}

action=${1:?what to do}
case "$action" in
  # The caller holds the lock.
  prepare) use_app "$2" && prepare ;;
  rest) use_app "$2" && rest ;;
  # An app that is being installed holds its lock and waits for Docker, which
  # waits for these two. What they leave out, `tend` mends.
  early) alone "$2" early "-w 20" ;;
  # At boot, before Docker starts the apps. What takes longer is `tend`'s.
  mount)
    for one in $(marked); do
      timeout 120 "$0" early "$one" &
    done
    wait
    ;;
  unmount)
    for one in $(marked); do alone "$one" leave "-w 20"; done
    ;;
  tend)
    while true; do
      for one in $(marked); do alone "$one" mend -n || true; done
      if ((SECONDS >= ${next:-0})); then
        for one in $(running); do alone "$one" move -n || true; done
        next=$((SECONDS + 600))
      fi
      sleep 60
    done
    ;;
  # The box is about to run a system with no pool, or to take the recovery
  # code in file `$2`, which its volumes would not open with.
  home)
    if [[ -n "${2:-}" && "$(< "$2")" == "$(cat "$codeFile" 2> /dev/null)" ]]; then exit 0; fi
    touch "$run/stay-home"
    left=0
    for one in $(marked); do alone "$one" home || left=1; done
    if ((left)); then
      rm -f "$run/stay-home"
      say "Not every app's files could be brought back to this box."
      exit 1
    fi
    ;;
  out) rm -f "$run/stay-home" ;;
  *) say "unknown action $action"; exit 2 ;;
esac
