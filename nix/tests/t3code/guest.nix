# The machine nix/tests/t3code.nix runs in the place of Debian: the small
# guest of the rented machines' test, and beside it what the unit of
# modules/t3code/guest.nix says on the console, in the words `t3 connect`
# 0.1.17 prints and with the time and the name systemd puts before them.
#
# Whoever would type the code in is the internet host of the test: the
# guest is connected once that host has a file of the machine's name, and
# remembers it on its disk, as T3 Code does.
{ pkgs }:
import ../swarm-machines/guest.nix {
  inherit pkgs;
  also = pkgs.writeScript "t3-connect" ''
    #!/bin/sh
    say() { echo "[   42.123456] losos-t3code[812]: $*"; }
    name=$(sed -n 's/^local-hostname: //p' /seed/meta-data)
    code=TCD''${name##*-}-TEST
    [ "$(head -c 4 /dev/vdc)" = hsqs ] && echo "guest: has its tools"
    grep -q t3code.service /seed/user-data && echo "guest: has its cloud-init"
    if [ ! -e /disk/connected ]; then
      say "Sign in to T3 Connect. Open on any device:"
      say "  https://accounts.t3.codes/device?user_code=$code"
      say "Code: $code"
      say "Waiting for approval. Expires in 10 min. Ctrl+C cancels."
      until wget -q -T 20 -O /dev/null "http://internet.test/approved/$name" 2>/dev/null; do
        sleep 5
      done
      for near in 192.168.1.1:22 192.168.1.254:80 192.168.1.254:443; do
        echo "guest: $near is $(QUERY_STRING=$near /reach | tail -n 1)"
      done
      touch /disk/connected
      sync
    fi
    say "losos-t3code: connected"
  '';
}
