# The network T3 Code has on an edge: a namespace of its own with one wire
# to the edge, and nothing but the internet's IPv4 addresses behind it.
#
# Whoever is signed in to T3 has a shell there, so two filters hold, and no
# process of T3's may change either one:
#
#   on the edge   what comes off the wire is never for the edge itself, on
#                 any address it has, so neither its loopback services, the
#                 tunnels to the boxes nor its open ports are in reach. It
#                 goes on only to a public address, and nobody can start a
#                 connection the other way.
#   inside        the same private networks are shut once more, for the
#                 case that something empties the edge's own rules.
#
# T3's own loopback is its own: T3, the shims and the agents' MCP server
# meet there. The door is a unix socket and needs no network at all.
#
# 198.18.0.0/15 is for bench tests and no network in use, so the wire's
# addresses meet no LAN's.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  gateway = config.losos.edgeGateway;
  name = "losos-t3code";
  wire = "losos-t3";
  closed = lib.concatStringsSep ", " (import ../edge-private-nets.nix);

  # The last rule is for an edge that forwarded nothing before T3 came:
  # turning that on must not make it a router for its neighbours.
  outside = pkgs.writeText "losos-t3code-outside.nft" ''
    table inet ${name} {
      chain input {
        type filter hook input priority filter - 10; policy accept;
        iifname "${wire}" drop
      }
      chain forward {
        type filter hook forward priority filter - 10; policy accept;
        iifname "${wire}" meta nfproto ipv6 drop
        iifname "${wire}" ip daddr { ${closed} } drop
        iifname "${wire}" fib daddr type != unicast drop
        oifname "${wire}" ct state != { established, related } drop
        iifname "${wire}" accept
        oifname "${wire}" accept
        jump others
      }
      chain others { }
      chain postrouting {
        type nat hook postrouting priority srcnat; policy accept;
        iifname "${wire}" masquerade
      }
    }
  '';

  inside = pkgs.writeText "losos-t3code-inside.nft" ''
    table inet ${name} {
      chain output {
        type filter hook output priority filter; policy drop;
        oifname "lo" accept
        ip daddr { ${closed} } reject
        meta nfproto ipv4 accept
        meta nfproto ipv6 reject
      }
      chain input {
        type filter hook input priority filter; policy drop;
        iifname "lo" accept
        ct state established,related accept
      }
    }
  '';

  # Set while this unit is why the edge forwards.
  mark = "/run/${name}-forwards";
  forwards = "/proc/sys/net/ipv4/ip_forward";

  down = pkgs.writeShellScript "losos-t3code-net-down" ''
    if [ -e ${mark} ]; then
      echo 0 >${forwards}
      rm -f ${mark}
    fi
    ip link delete ${wire} 2>/dev/null
    ip netns delete ${name} 2>/dev/null
    nft delete table inet ${name} 2>/dev/null
    exit 0
  '';

  up = pkgs.writeShellScript "losos-t3code-net-up" ''
    set -eu
    ${down}
    nft -f ${outside}
    ip netns add ${name}
    ip netns exec ${name} nft -f ${inside}
    ip link add ${wire} type veth peer name eth0 netns ${name}
    ip address add 198.18.22.1/30 dev ${wire}
    ip link set ${wire} up
    ip -n ${name} link set lo up
    ip -n ${name} address add 198.18.22.2/30 dev eth0
    ip -n ${name} link set eth0 up
    ip -n ${name} route add default via 198.18.22.1
    if [ "$(cat ${forwards})" = 0 ]; then
      nft add rule inet ${name} others drop
      touch ${mark}
      echo 1 >${forwards}
    fi
  '';
in
{
  config = lib.mkIf (gateway.enable && gateway.t3code.enable) {
    # The edge's own DHCP client has no business on the wire.
    networking.dhcpcd.denyInterfaces = [ wire ];

    systemd.services.losos-t3code-net = {
      description = "The network of T3 Code, with the internet and nothing else";
      after = [
        "network-pre.target"
        "nftables.service"
        "firewall.service"
      ];
      # Both may empty the rules when they start again.
      partOf = lib.optional config.networking.nftables.enable "nftables.service";
      path = [
        pkgs.coreutils
        pkgs.iproute2
        pkgs.nftables
      ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = up;
        ExecStop = down;
      };
    };
  };
}
