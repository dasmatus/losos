# The script of losos-mesh-join (modules/cluster.nix): ask the edge for the
# Swarm's worker token, join, and tell the edge which node this box is. The
# edge places rented machines on that node alone, so it asks again whenever
# the node id, or what the box has to say, has changed.
{
  lib,
  pkgs,
  registrar,
  # `losos-registrar join` and its flags, and the same in a file.
  args,
  argsFile,
  token,
  stamp,
  manager,
}:
let
  tokenFile = lib.escapeShellArg token;
  stampFile = lib.escapeShellArg stamp;
in
''
  set -eu
  umask 077
  install -d -m 0700 ${lib.escapeShellArg (builtins.dirOf token)}
  ${import ./wait.nix pkgs}

  enrol() {
    node=$(docker info --format '{{.Swarm.NodeID}}')
    said="$(cat ${argsFile}) $node"
    # -s, not -e: a zero-byte token must re-join rather than lock the
    # box out of the mesh forever.
    if [ -s ${tokenFile} ] && [ "$(cat ${stampFile} 2>/dev/null)" = "$said" ]; then
      echo "mesh join: token held and enrolment unchanged"
      return
    fi
    ${registrar}/bin/losos-registrar ${args} ''${node:+--node-id "$node"}
    echo "$said" > ${stampFile}
  }

  # Which node this box is in the edge's Swarm: ports-plugin.nix opens no port
  # of it, also once the tunnel is off and this unit is gone.
  keep() {
    docker info --format '{{.Swarm.NodeID}}' > /var/lib/losos-edge-node.new
    chmod 0644 /var/lib/losos-edge-node.new
    mv /var/lib/losos-edge-node.new /var/lib/losos-edge-node
  }

  enrol
  if [ "$(docker info --format '{{.Swarm.LocalNodeState}}')" = active ]; then
    keep
    echo "mesh join: already in a Swarm; not re-joining"
    exit 0
  fi
  if ! docker swarm join --data-path-addr "$(cat /run/losos-swarm-net/address)" --token "$(cat ${tokenFile})" ${lib.escapeShellArg manager}; then
    # The edge may have a new Swarm: ask for its token on the next try.
    rm -f ${stampFile}
    exit 1
  fi
  keep
  enrol
''
