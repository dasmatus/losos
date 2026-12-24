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
#
# A box can also have a public address, and a network of public addresses
# around it. Another machine's port would answer there, so the box's own
# addresses and the networks it is on are refused too (`box4`). They come
# from the box's own routing table, which /proc/1/net shows inside the
# namespace, and are looked at every second while dockerd runs. The kernel
# tells of a change only in the box's own namespace, which is out of reach.
{ pkgs }:
let
  rules = pkgs.writeText "losos-guests.nft" ''
    table inet losos_guests
    delete table inet losos_guests
    table inet losos_guests {
      set dns4 { type ipv4_addr; }
      set box4 { type ipv4_addr; flags interval; auto-merge; }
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
        ip daddr @dns4 meta l4proto { tcp, udp } th dport 53 accept
        # Before the next rule: an address the box gets later also cuts what
        # a guest had open to it. Answers to the box are `reply`, and pass.
        ct direction original ip daddr @box4 reject
        ct state established,related accept
        ip daddr @near4 reject
        # Guests have IPv4 alone, and a LAN can have public IPv6 addresses.
        meta nfproto ipv6 reject
      }
    }
  '';

  # The addresses the box has (`host LOCAL`) and the networks it is on
  # (`link UNICAST`). A default route over a point-to-point link is one of
  # the latter in form only, so nothing wider than a /8 counts.
  near = pkgs.writeText "losos-guests-near.awk" ''
    $(NF - 1) == "|--" { net = $NF }
    $1 ~ /^\/[0-9]+$/ && ($2 " " $3 == "host LOCAL" || $2 " " $3 == "link UNICAST") {
      if (substr($1, 2) + 0 >= 8 && !seen[net $1]++) list = list sep net $1
      if (list != "") sep = ", "
    }
    END {
      if (list == "") exit 1
      print "flush set inet losos_guests box4"
      print "add element inet losos_guests box4 { " list " }"
    }
  '';
in
pkgs.writeShellScript "losos-dockerd-fenced" ''
  set -eu
  export PATH=${
    pkgs.lib.makeBinPath [
      pkgs.coreutils
      pkgs.gawk
      pkgs.nftables
    ]
  }:$PATH
  nft -f ${rules}
  names=$(awk '$1 == "nameserver" && $2 ~ /^[0-9.]+$/ { print $2 }' /etc/resolv.conf)
  for name in $names; do
    nft add element inet losos_guests dns4 "{ $name }"
  done
  # The box's addresses, in one step, so no packet meets an empty set.
  fence_box() { rules=$(awk -f ${near} /proc/1/net/fib_trie) && echo "$rules" | nft -f -; }
  fence_box
  # `$$` is dockerd once this script has become it.
  seen=
  while sleep 1 && kill -0 $$; do
    now=$(</proc/1/net/fib_trie) || now=
    [ "$now" != "$seen" ] || continue
    if fence_box; then
      seen=$now
    else
      echo "the box's addresses could not be read; the last ones stay" >&2
    fi
  done &
  exec ${pkgs.docker}/bin/dockerd "$@"
''
