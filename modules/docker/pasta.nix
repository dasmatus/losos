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
  own = if account == "mesh" then ",~2377" else ",~2471-2473,~4789,~7946";
  # pasta looks for new ports once a second. The Swarm dials a new manager
  # back the moment it listens, and refuses it when the port is not open yet,
  # so the managers' port is open from the start.
  managers = if account == "mesh" then "--tcp-ports=2377" else "";
in
pkgs.writeShellScriptBin "pasta" ''
  words=() ruled=0
  for word in "$@"; do
    case "$word" in
      --tcp-ports=auto) words+=("--tcp-ports=auto${own}" ${managers} --tcp-ns=none); ruled=$((ruled + 1)) ;;
      --udp-ports=auto) words+=("--udp-ports=auto${own}" --udp-ns=none); ruled=$((ruled + 1)) ;;
      *) words+=("$word") ;;
    esac
  done
  # A rootlesskit that says it another way must not start without the rules.
  # A lone word is a question, such as --version.
  if [ "$ruled" != 2 ] && [ "$#" -gt 1 ]; then
    echo "losos: pasta was not asked for its ports as modules/docker/pasta.nix expects: $*" >&2
    exit 1
  fi
  exec ${pkgs.passt}/bin/pasta "''${words[@]}"
''
