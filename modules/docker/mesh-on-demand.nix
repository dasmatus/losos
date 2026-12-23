# docker-mesh on a box that is not in the mesh at boot (modules/docker.nix).
# lososd starts it the first time someone starts or joins a Swarm on the
# LAN (backend/src/docker/wake.rs); from then on this path unit starts it at
# every boot while the Swarm's state is on disk. Leaving the Swarm removes
# the state, so the daemon stays off after the next boot.
#
# The Swarm's ports (2377 for managers, 7946 for gossip) open only while the
# daemon runs: losos-docker-mesh-ports, bound to it, fills the chain
# losos-mesh-in and empties it again, and a firewall reload refills it while
# that unit is up. Not ExecStartPre on the daemon itself: a control process
# there would leave the unit's .control cgroup behind, and everything that
# starts in it later, the ExecStopPost that ends leftover containers too,
# is killed.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.docker;
  onDemand = cfg.enable && !(cfg.mesh || config.losos.cluster.enable);
  open = pkgs.writeShellScript "losos-mesh-ports-open" ''
    for t in ${pkgs.iptables}/bin/iptables ${pkgs.iptables}/bin/ip6tables; do
      $t -w -F losos-mesh-in 2>/dev/null || continue
      $t -w -A losos-mesh-in -p tcp -m multiport --dports 2377,7946 -j nixos-fw-accept
      $t -w -A losos-mesh-in -p udp --dport 7946 -j nixos-fw-accept
    done
  '';
  close = pkgs.writeShellScript "losos-mesh-ports-close" ''
    ${pkgs.iptables}/bin/iptables -w -F losos-mesh-in 2>/dev/null || true
    ${pkgs.iptables}/bin/ip6tables -w -F losos-mesh-in 2>/dev/null || true
  '';
in
{
  config = lib.mkIf onDemand {
    systemd.paths.losos-docker-mesh = {
      wantedBy = [ "multi-user.target" ];
      # The mesh's own Swarm is set aside first (swarm-move.nix).
      after = [ "losos-swarm-move.service" ];
      pathConfig.PathExists = "/var/lib/losos-docker/mesh/data/swarm/docker-state.json";
    };
    systemd.services.losos-docker-mesh.wants = [ "losos-docker-mesh-ports.service" ];
    systemd.services.losos-docker-mesh-ports = {
      description = "The Swarm ports of docker-mesh, open while it runs";
      bindsTo = [ "losos-docker-mesh.service" ];
      after = [
        "losos-docker-mesh.service"
        "firewall.service"
      ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = open;
        ExecStop = close;
      };
    };
    systemd.services.lososd.environment.LOSOS_DOCKER_MESH_ON_DEMAND = "1";
    networking.firewall.extraCommands = ''
      ip46tables -w -N losos-mesh-in 2>/dev/null || ip46tables -w -F losos-mesh-in
      ip46tables -w -D nixos-fw -j losos-mesh-in 2>/dev/null || true
      ip46tables -w -I nixos-fw -j losos-mesh-in
      if systemctl is-active --quiet losos-docker-mesh-ports.service; then ${open}; fi
    '';
    networking.firewall.extraStopCommands = ''
      ip46tables -w -D nixos-fw -j losos-mesh-in 2>/dev/null || true
    '';
  };
}
