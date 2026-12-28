# What the unit of T3 Code on an edge runs (server.nix), as the user
# losos-t3code and inside its sandbox. `run` is the first process there and
# stays, so it also collects what T3's children leave behind.
#
# T3 prints secrets: the sign-in code, the account's address, and at every
# start a code that pairs a new device. So all it says goes to the reader
# (status.nix) and nothing to the journal. T3 keeps logs of its own in
# /var/lib/losos-t3code/.t3/userdata/logs.
#
# `t3 connect link` signs in and stores that for `t3 serve`, which opens the
# way to T3 Connect itself. `t3 connect` alone would install a service of
# systemd's instead. Signed in, `link` ends well at once. A code nobody
# used in ten minutes ends it, and so does a network that is down.
{
  pkgs,
  said,
  t3,
  settings,
}:
let
  # Opened to read as well: without a reader for a moment, T3 must not end.
  tell = "exec 0</dev/null 1<>${said} 2>&1";
  # On a line of its own, whatever T3 left unfinished before it.
  say = "say() { printf '\\nlosos-t3code: %s\\n' \"$1\"; }";
in
{
  run = pkgs.writeShellScript "losos-t3code-run" ''
    set -u
    ${tell}
    ${say}
    child=
    stop() {
      trap "" TERM
      [ -z "$child" ] || kill "$child" 2>/dev/null
      wait
      exit 0
    }
    trap stop TERM INT
    # In the background, so that a signal is not held up by the program.
    do_wait() {
      "$@" &
      child=$!
      wait "$child"
    }

    say starting
    mine=$HOME/.t3/userdata/settings.json
    if [ ! -e "$mine" ]; then
      mkdir -p "''${mine%/*}"
      cp ${settings} "$mine"
      chmod 600 "$mine"
    fi

    until do_wait ${t3} connect link --headless &&
      [[ $(${t3} connect status --json) == *'"authenticated": true'* ]]; do
      say starting
      do_wait sleep 20
    done
    say connected
    do_wait ${t3} serve
    say starting
    # T3 never ends by itself when all is well.
    exit 1
  '';

  # systemd's word on how the unit ended: with `success` somebody stopped
  # it, and it does not come back by itself.
  ended = pkgs.writeShellScript "losos-t3code-ended" ''
    ${tell}
    ${say}
    if [ "''${SERVICE_RESULT:-}" = success ]; then
      say failed
    else
      say starting
    fi
  '';
}
