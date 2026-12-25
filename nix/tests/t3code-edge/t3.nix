# T3 Code on the edge of ../t3code-edge.nix: the real program, but for what
# would call T3's own service.
#
# `connect link` says what the real one prints and waits for a file on the
# test's internet host, which stands for the person who types the code in.
# `serve` runs the real server and beside it every script put in ~/jobs,
# as T3's terminal would for whoever is signed in: with T3's rights, from
# inside its sandbox. The output is N.out, the exit code N.code.
{ pkgs, internet }:
let
  real = import ../../t3code.nix { inherit pkgs; };
in
pkgs.writeShellScriptBin "t3" ''
  # What an attack would bring along.
  export PATH=$PATH:${pkgs.util-linux}/bin
  signed=$HOME/.t3/stand-in-signed-in
  case "$*" in
    "connect link --headless")
      [ -e "$signed" ] && exit 0
      echo "T3 Connect"
      echo
      echo "Sign in to T3 Connect. Open on any device:"
      echo "  https://accounts.t3.codes/device?user_code=TCDE-TEST"
      echo "Code: TCDE-TEST"
      echo "Waiting for approval. Expires in 10 min. Ctrl+C cancels."
      until ${pkgs.curl}/bin/curl -fsS -m 5 -o /dev/null http://${internet}/approved; do
        sleep 1
      done 2>/dev/null
      mkdir -p "''${signed%/*}"
      touch "$signed"
      ;;
    "connect status --json")
      echo '{ "authenticated": true }'
      ;;
    serve)
      ${real}/bin/t3 serve &
      server=$!
      trap 'kill $server; wait $server; exit 0' TERM
      mkdir -p ~/jobs
      while sleep 0.2; do
        for job in ~/jobs/*.sh; do
          [ -e "$job" ] || continue
          name=''${job%.sh}
          mv "$job" "$name.run"
          (
            cd || exit
            bash "$name.run" >"$name.out" 2>&1 </dev/null
            echo $? >"$name.new"
            mv "$name.new" "$name.code"
          ) &
        done
      done
      ;;
    *)
      exec ${real}/bin/t3 "$@"
      ;;
  esac
''
