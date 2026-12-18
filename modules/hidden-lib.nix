# Tor and I2P for a box (modules/hidden-services.nix) and for an edge
# (modules/edge-hidden.nix): the places and ports the two share.
#
# The daemons and `losos-hidden-sync` are losos-project/common's
# hidden-services module (losos.common.hiddenServices). Each side hands it a
# list of services,
#
#   [ { "id": "front", "http": 8480, "https": 8443 }, ... ]
#
# a box its own front door, an edge one per box it routes, which changes
# while it runs. The sync turns it into a torrc fragment and an i2pd tunnels
# file under /var/lib/losos-hidden, reloads the daemon whose file changed,
# and collects the addresses the daemons made into
# /var/lib/losos-hidden/addresses.json:
#
#   { "front": { "tor": "<56>.onion", "i2p": "<52>.b32.i2p" } }
#
# Each service gets port 80 and port 443 on its address, delivered to
# 127.0.0.1:<http> and 127.0.0.1:<https>. The keys stay when a service leaves
# the list (/var/lib/tor/onion/losos-<id>, /var/lib/i2pd/losos-<id>.dat), so
# a box that comes back gets the address it had. /var is persisted whole
# (modules/impermanence.nix), so the addresses outlive a reboot too.
#
# Neither daemon opens a port, and neither offers a proxy to the box: Tor's
# SOCKS port is off, and i2pd's web console, HTTP and SOCKS proxies are off,
# since anything on the box (a hostNetwork pod included) could otherwise
# use them. Tor reads the fragment through `%include` of a directory, so a
# VM test can drop a file of its own beside it (nix/tests/hidden-services.nix
# points Tor at a private network that way).
{ lib, ... }:

let
  state = "/var/lib/losos-hidden";
in
rec {
  inherit state;
  addressesFile = "${state}/addresses.json";
  # The addresses an edge made for this box (edge/registrar/src/announce.rs
  # writes them from the heartbeat's answer).
  edgeFile = "${state}/edge.json";

  # The box's front door for what Tor and I2P deliver, on loopback only and
  # on the front vhost only (modules/containers.nix, modules/tls.nix): plain
  # http, and the same after nginx's own TLS (`streamPort`, below), which
  # LosOS Login believes is https (modules/identity.nix, `$losos_proto`).
  # Never port 80: the edge's manage server (modules/proxy.nix) listens
  # there for loopback, and a Tor client chooses its own Host header.
  plainPort = 8480;
  tlsPort = 8481;
  streamPort = 8443;
  # The edge's Traefik entry points for the same (modules/edge-hidden.nix).
  edgePlainPort = 8480;
  edgeTlsPort = 8444;

  # The front vhost's extra listeners, for whichever of the two is on.
  frontListen =
    on:
    lib.optionals on [
      {
        addr = "127.0.0.1";
        port = plainPort;
      }
      {
        addr = "127.0.0.1";
        port = tlsPort;
      }
    ];
}
