# The firewall around rented machines, in docker-mesh's own network
# namespace (modules/docker.nix). A machine is a stranger's computer on this
# box, so it reaches the internet and nothing nearer: not the box, not the
# LAN, not another machine's port.
#
# QEMU carries the guest's connections as sockets of its own process, which
# runs as one uid nothing else has (8006, `User::Guest` in backend/machine),
# so the rules match that uid's traffic on its way out. The rest of the
# mesh's tasks are not touched.
#
# This stands in for dockerd inside rootlesskit's namespaces: it loads the
# rules and becomes dockerd. If the rules do not load, no daemon starts.
#
# DNS is the exception: port 53 of the name server in the namespace's own
# resolv.conf, which is pasta's forwarder. It asks whatever servers the box
# uses at that moment, so the rule holds when the box changes networks.
{ pkgs }:
let
  rules = pkgs.writeText "losos-guests.nft" ''
    table inet losos_guests
    delete table inet losos_guests
    table inet losos_guests {
      set dns4 { type ipv4_addr; }
      set near4 {
        type ipv4_addr; flags interval;
        elements = {
          0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16,
          172.16.0.0/12, 192.0.0.0/24, 192.168.0.0/16, 198.18.0.0/15,
          224.0.0.0/3
        }
      }
      chain out {
        type filter hook output priority filter; policy accept;
        meta skuid 8006 goto guest
      }
      chain guest {
        ct state established,related accept
        ip daddr @dns4 meta l4proto { tcp, udp } th dport 53 accept
        ip daddr @near4 reject
        # Guests have IPv4 alone, and a LAN can have public IPv6 addresses.
        meta nfproto ipv6 reject
      }
    }
  '';
in
pkgs.writeShellScript "losos-dockerd-fenced" ''
  set -eu
  export PATH=${
    pkgs.lib.makeBinPath [
      pkgs.gawk
      pkgs.nftables
    ]
  }:$PATH
  nft -f ${rules}
  names=$(awk '$1 == "nameserver" && $2 ~ /^[0-9.]+$/ { print $2 }' /etc/resolv.conf)
  for name in $names; do
    nft add element inet losos_guests dns4 "{ $name }"
  done
  exec ${pkgs.docker}/bin/dockerd "$@"
''
