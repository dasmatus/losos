# pasta as rootlesskit calls it for an account's Docker (modules/docker.nix),
# with two changes to what it carries by itself.
#
# Out of the namespace: pasta opens on the box whatever port the daemon's
# namespace listens on, loopback ones included, and every TCP port as UDP
# too. The account's one-box Swarm (modules/stacks/docker.sh) is for that
# daemon alone, and its gossip and overlay ports, 7946 and 4789, are ones the
# mesh's Swarm needs on the box, so none of them leaves the namespace. The
# mesh's own daemon (docker-mesh) is the one whose Swarm the LAN reaches.
#
# Into it: pasta also opens the box's own loopback ports inside. An app could
# then reach lososd there, and the mesh's 7946 would take the place of the
# account's. Nothing in a container needs them, so none goes in.
{ pkgs, account }:
let
  own = if account == "mesh" then "" else ",~2471-2473,~4789,~7946";
in
pkgs.writeShellScriptBin "pasta" ''
  words=()
  for word in "$@"; do
    case "$word" in
      --tcp-ports=auto) words+=("--tcp-ports=auto${own}" --tcp-ns=none) ;;
      --udp-ports=auto) words+=("--udp-ports=auto${own}" --udp-ns=none) ;;
      *) words+=("$word") ;;
    esac
  done
  exec ${pkgs.passt}/bin/pasta "''${words[@]}"
''
