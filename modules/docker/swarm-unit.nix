# What Swarm networking adds to a daemon's unit (modules/docker.nix):
#
#   /var/lib/docker   Docker writes each overlay container's DNS files under
#                     this path whatever its data root is, so the unit sees a
#                     folder of the daemon's own there.
#   the data path     a Swarm keeps the address it was started with. A box
#                     whose Swarm is older than its key, or whose key is new,
#                     gets the address its key makes before Docker reads it.
#   the namespaces    are new at every start, so what lives in them
#                     (swarm-link.nix, swarm-net.nix) is started again.
{
  config,
  lib,
  pkgs,
}:
account:
let
  state = "/var/lib/losos-docker/${account}";
  systemctl = "${config.systemd.package}/bin/systemctl";
  mesh = config.losos.cluster.enable && account == config.lososInternal.swarmNet.account;

  address = pkgs.writeShellScript "losos-swarm-address" ''
    file=${state}/data/swarm/docker-state.json
    [ -s "$file" ] && [ -s /run/losos-swarm-net/address ] || exit 0
    ${pkgs.jq}/bin/jq --arg at "$(</run/losos-swarm-net/address)" '.DataPathAddr = $at' "$file" \
      >"$file.new" && ${pkgs.coreutils}/bin/mv "$file.new" "$file"
  '';
in
{
  StateDirectory = [
    "losos-docker/${account}"
    "losos-docker/${account}/net"
  ];
  BindPaths = [ "${state}/net:/var/lib/docker" ];
  # Docker says this of every load balancer each time the plugin asks.
  LogFilterPatterns = "~Inconsistent driver and libnetwork state";
  ExecStartPre = lib.mkIf mesh address;
  # As root ("+"), outside the daemon's sandbox.
  ExecStartPost = "+${systemctl} restart --no-block losos-swarm-net@${account}.service ${lib.optionalString mesh "losos-swarm-link.service"}";
}
