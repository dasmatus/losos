# mDNS and DNS-SD through systemd-resolved: `<hostName>.local` and the
# services in losos.mdns.services, by losos-project/common's mdns module
# (losos.common.mdns), for the box (modules/configuration.nix) and
# for an edge that advertises itself on its LAN (modules/edge.nix).
#
# This used to be Avahi. resolved replaced it because it is the one responder
# a NixOS system already ships, sandboxed by its upstream unit, with no D-Bus
# publishing API for anything else on the machine to announce through, and
# because LosOS Desktop finds boxes through resolved too
# (handbook/docs/in-depth/hardening.md). Avahi is not coming back alongside
# it: two responders on UDP 5353 answer every query twice.
{ config, ... }:

{
  imports = [ "${import ../nix/common.nix}/modules/mdns" ];

  # LLMNR stays off: nothing that talks to a box uses it, and off it is one
  # listener (UDP and TCP 5355) fewer. modules/windows.nix turns it on.
  losos.common.mdns = {
    inherit (config.losos.mdns) enable services;
  };
}
