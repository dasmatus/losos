# The `krun` runtime of a per-account Docker daemon (modules/docker.nix):
# crun, which picks its krun handler from the name it is called by, with
# two things around it.
#
# Exec: crun's krun handler starts containers and refuses `exec`, and a
# health check is an exec, so Docker would call every service with one
# unhealthy and stop it. Plain crun does it instead: the check runs in the
# container's namespaces, beside its virtual machine, with the container's
# files. It reaches the service by its port, which the machine opens in that
# network namespace; a Unix socket made inside the machine it cannot reach.
#
# Size: a store service is one vCPU and 512 MiB at most, for a two-core
# 4 GiB box; anything else gets crun's own defaults. A Swarm service cannot
# carry the annotations that say so, so they are written here.
{ pkgs }:
let
  named = pkgs.runCommand "losos-krun-crun" { } ''
    mkdir -p $out/bin
    ln -s ${pkgs.crun}/bin/crun $out/bin/krun
  '';
in
pkgs.writeShellScriptBin "krun" ''
  bundle= previous= action=
  for word in "$@"; do
    case "$previous" in
      --bundle | -b) bundle=$word ;;
    esac
    case "$word" in
      exec) exec ${pkgs.crun}/bin/crun "$@" ;;
      create | run) action=$word ;;
      --bundle=*) bundle=''${word#--bundle=} ;;
    esac
    previous=$word
  done
  if [ -n "$action" ] && [ -f "$bundle/config.json" ]; then
    if ${pkgs.jq}/bin/jq '
      if (.process.env // []) | index("LOSOS_STORE_KIND=service") then
        .annotations = { "krun.cpus": "1", "krun.ram_mib": "512" } + (.annotations // {})
      else . end' "$bundle/config.json" > "$bundle/config.json.losos"; then
      ${pkgs.coreutils}/bin/mv -f "$bundle/config.json.losos" "$bundle/config.json"
    fi
  fi
  exec ${named}/bin/krun "$@"
''
