# Swarm networking for the rootless daemons (modules/docker.nix): overlay
# networks, the routing mesh and service addresses.
#
# Docker does the bookkeeping itself: the VXLAN devices, the DNS names, the
# marks on published ports. Two parts it cannot do without root, and lososd's
# swarmnet plugin (backend/plugins/swarmnet) with the units here does them:
#
#   load balancing   Docker programs IPVS, whose netlink wants the box's own
#                    CAP_NET_ADMIN, not a user namespace's. The plugin asks
#                    Docker which tasks stand behind each service and writes
#                    the same balancing as an nftables table per sandbox.
#   the data path    VXLAN between boxes goes through a WireGuard device made
#                    on the host and moved into the daemon's namespace
#                    (swarm-link.nix), so it is encrypted without ESP, which
#                    pasta does not carry. The plugin finds the peers.
#
# losos-swarm-net@<account> puts both in place. It runs as docker-<account>
# inside the daemon's own namespaces: root there, nobody on the box. Each
# daemon starts it anew once it is up, because its namespaces are new too.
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
      pkgs.gnused
      pkgs.iproute2
      pkgs.iptables
      pkgs.nftables
      pkgs.procps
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
    # load a module. xt_ipvs and ip_vs do no work here, but without them
    # Docker gives up before it marks a published port.
    boot.kernelModules = [
      "br_netfilter"
      "ip_vs"
      "ip_vs_rr"
      "iptable_filter"
      "iptable_mangle"
      "iptable_nat"
      "nf_nat"
      "nft_chain_nat"
      "nft_ct"
      "nft_masq"
      "nft_nat"
      "nft_numgen"
      "vxlan"
      "xt_addrtype"
      "xt_ipvs"
      "xt_mark"
      "xt_MASQUERADE"
      "xt_nat"
      "xt_REDIRECT"
    ];

    systemd.tmpfiles.rules = [
      "d ${dir} 0755 root root - -"
      "d ${dir}/plan 0755 root root - -"
      "d ${dir}/seen 0755 root root - -"
    ];

    systemd.services."losos-swarm-net@" = {
      description = "Swarm load balancing and data path of the %i Docker";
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
