# Swarm networking for the rootless daemons (modules/docker.nix): overlay
# networks, the routing mesh and service addresses.
#
# Docker does nearly all of it itself: the VXLAN devices, the DNS names, and
# with its nftables backend the load balancing. (Its default, IPVS, wants the
# box's own CAP_NET_ADMIN, which no rootless daemon has.) Left is the data
# path: VXLAN between boxes goes through a WireGuard device made on the host
# and moved into the daemon's namespace (swarm-link.nix), so it is encrypted
# without ESP, which pasta does not carry. lososd's swarmnet plugin
# (backend/plugins/swarmnet) finds the peers.
#
# losos-swarm-net@<account> gives the device its peers. It runs as
# docker-<account> inside the daemon's own namespaces: root there, nobody on
# the box. The mesh's daemon wants it (swarm-unit.nix), since its namespaces
# are new each time.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.docker;
  dir = "/run/losos-swarm-net";

  enter = pkgs.writeShellScript "losos-swarm-net-enter" ''
    set -eu
    state=/run/losos-docker/$1
    # The daemon starts this as it comes up; its namespaces take a moment.
    for _ in $(${pkgs.coreutils}/bin/seq 150); do
      [ -S "$state/docker.sock" ] && break
      ${pkgs.coreutils}/bin/sleep 2
    done
    pid=$(<"$state/rootlesskit/child_pid")
    exec ${pkgs.util-linux}/bin/nsenter -t "$pid" -U --preserve-credentials -m -n \
      ${lib.getExe apply} "$1"
  '';

  apply = pkgs.writeShellApplication {
    name = "losos-swarm-net-apply";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.gnugrep
      pkgs.iproute2
      pkgs.nftables
      pkgs.util-linux
      pkgs.wireguard-tools
    ];
    text = builtins.readFile ./swarm-net.sh;
  };
in
{
  imports = [ ./swarm-link.nix ];

  config = lib.mkIf cfg.enable {
    # Docker's rules and devices need these, and a rootless daemon cannot
    # load a module.
    boot.kernelModules = [
      "br_netfilter"
      "nf_nat"
      "nft_chain_nat"
      "nft_ct"
      "nft_fib"
      "nft_fib_ipv4"
      "nft_fib_ipv6"
      "nft_masq"
      "nft_nat"
      "nft_numgen"
      "nft_redir"
      "nft_reject"
      "nft_reject_ipv4"
      "vxlan"
    ];

    systemd.tmpfiles.rules = [
      "d ${dir} 0755 root root - -"
      "d ${dir}/plan 0755 root root - -"
      "d ${dir}/seen 0755 root root - -"
    ];

    systemd.services."losos-swarm-net@" = {
      description = "Swarm data path of the %i Docker";
      # Gone with the daemon even when it crashes: a process left in the old
      # namespace would keep the data path's port taken.
      bindsTo = [ "losos-docker-%i.service" ];
      after = [ "losos-docker-%i.service" ];
      serviceConfig = {
        ExecStart = "${enter} %i";
        User = "docker-%i";
        Group = "docker-%i";
        # What the boxes on the overlays are, for the plugin.
        RuntimeDirectory = "losos-swarm-net/seen/%i";
        RuntimeDirectoryMode = "0755";
        Restart = "always";
        RestartSec = 5;
        # It joins the daemon's namespaces and so makes none of its own;
        # everything it does there is netlink.
        CapabilityBoundingSet = "";
        NoNewPrivileges = true;
        RestrictAddressFamilies = [
          "AF_NETLINK"
          "AF_UNIX"
        ];
        DevicePolicy = "closed";
        IPAddressDeny = "any";
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        RestrictRealtime = true;
        SystemCallArchitectures = "native";
        MemoryMax = "64M";
        Nice = 5;
      };
    };
  };
}
