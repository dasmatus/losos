# What Swarm networking adds to a daemon's unit (modules/docker.nix):
#
#   /var/lib/docker   Docker writes each overlay container's DNS files under
#                     this path whatever its data root is, so the unit sees a
#                     folder of the daemon's own there.
#   the data path     a Swarm keeps the address it was started with. A box
#                     whose Swarm is older than its key, or whose key is new,
#                     gets the address its key makes before Docker reads it.
#   the namespaces    are new at every start, so what lives in them
#                     (swarm-link.nix, swarm-net.nix) is bound to the daemon
#                     and wanted by it: down with it, and started again.
#
# No ExecStartPre or ExecStartPost on purpose. They make the unit's .control
# cgroup, and the kernel kills whatever starts in a cgroup that was killed
# before. The daemon's ExecStopPost (user-manager.nix), which ends the
# containers a killed daemon leaves, would die there.
{
  config,
  lib,
  pkgs,
}:
account:
let
  state = "/var/lib/losos-docker/${account}";
  mesh = config.lososInternal.swarmNet.enable && account == config.lososInternal.swarmNet.account;

  address = pkgs.writeShellScript "losos-swarm-address" ''
    file=${state}/data/swarm/docker-state.json
    [ -s "$file" ] && [ -s /run/losos-swarm-net/address ] || exit 0
    ${pkgs.jq}/bin/jq --arg at "$(</run/losos-swarm-net/address)" '.DataPathAddr = $at' "$file" \
      >"$file.new" && ${pkgs.coreutils}/bin/mv "$file.new" "$file"
  '';
in
{
  before = lib.optionalString mesh "${address}";
  wants = lib.optionals mesh [
    "losos-swarm-net@${account}.service"
    "losos-swarm-link.service"
  ];
  serviceConfig = {
    StateDirectory = [
      "losos-docker/${account}"
      "losos-docker/${account}/net"
    ];
    BindPaths = [ "${state}/net:/var/lib/docker" ];
  };
}
