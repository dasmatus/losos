# Brings an account's Docker to the ports plugin of this build, or to none
# (modules/docker/ports.nix). It runs after every start of the daemon.
{
  pkgs,
  lib,
  # The plugin's folder for an account (nix/docker-ports-plugin.nix).
  plugin,
  # The accounts whose ports open.
  open,
  # The node this box is in an edge's Swarm, as mesh-join.nix wrote it.
  edgeNode,
}:
account:
let
  context = plugin account;
  wanted = lib.optionalString (lib.elem account open) (
    "losos/ports:" + builtins.substring 0 32 (baseNameOf (builtins.unsafeDiscardStringContext context))
  );
in
pkgs.writeShellScript "losos-docker-ports-plugin" ''
  set -eu
  export DOCKER_HOST=unix:///run/losos-docker/${account}/docker.sock
  ${import ./wait.nix pkgs}
  wanted=${wanted}
  # A box whose tunnel is off is still in the Swarm it joined over it.
  node=$(docker info --format '{{.Swarm.NodeID}}')
  if [ -n "$node" ] && [ "$node" = "$(cat ${edgeNode} 2>/dev/null)" ]; then
    echo "this Docker is in an edge's Swarm: no port of it opens"
    wanted=
  fi
  found=
  plugins=$(docker plugin ls --no-trunc --format '{{.Name}} {{.Enabled}}')
  while read -r name enabled; do
    case "$name" in
      "$wanted") found=$enabled ;;
      losos/ports:*) docker plugin rm --force "$name" ;;
    esac
  done <<<"$plugins"
  [ -n "$wanted" ] || exit 0
  [ -n "$found" ] || docker plugin create "$wanted" ${lib.optionalString (wanted != "") context}
  [ "$found" = true ] || docker plugin enable "$wanted"
''
