# The machine nix/tests/t3code.nix runs in the place of Debian: the small
# guest of the rented machines' test, and beside it what the unit of
# modules/t3code/worker.nix says on the console once it takes agents, with
# the time and the name systemd puts before it.
#
# The guest shows its cloud-init document on port 80, the worker's port, so
# the test can read the secret the way a machine gets it.
{ pkgs }:
import ../swarm-machines/guest.nix {
  inherit pkgs;
  also = pkgs.writeScript "t3-worker" ''
    #!/bin/sh
    say() { echo "[   42.123456] losos-t3code[812]: $*"; }
    [ "$(head -c 4 /dev/vdc)" = hsqs ] && echo "guest: has its tools"
    grep -q t3code.service /seed/user-data && echo "guest: has its cloud-init"
    for near in 192.168.1.1:22 192.168.1.254:80 192.168.1.254:443; do
      echo "guest: $near is $(QUERY_STRING=$near /reach | tail -n 1)"
    done
    until wget -q -O /dev/null http://127.0.0.1/; do sleep 1; done
    say "listening on 0.0.0.0:80"
  '';
}
