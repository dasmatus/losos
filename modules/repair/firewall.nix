# What OpenCode's container may reach: the box's name server and https on
# the internet. Not the box, not the LAN, and nothing over IPv6, since a LAN
# can have public IPv6 addresses. Loaded before each start
# (modules/repair.nix): when it does not load, OpenCode does not start.
{ pkgs }:
pkgs.writeText "losos-repair.nft" ''
  table inet losos_repair
  delete table inet losos_repair
  table inet losos_repair {
    chain out {
      type filter hook output priority filter - 1; policy accept;
      meta skuid ${toString (import ./uid.nix)} goto repair
    }
    chain repair {
      ip daddr 127.0.0.53 meta l4proto { tcp, udp } th dport 53 accept
      fib daddr type != unicast reject
      ip daddr {
        0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16,
        172.16.0.0/12, 192.0.0.0/24, 192.168.0.0/16, 198.18.0.0/15,
        224.0.0.0/3
      } reject
      meta nfproto ipv4 tcp dport 443 accept
      reject
    }
  }
''
