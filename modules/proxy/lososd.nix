# What lososd is told about the box's link to an edge.
#
# Every scan ends by telling modules/proxy.nix's two units which edge to dial
# (backend/src/io_backend/drive.rs; handbook/docs/in-depth/edge-federation.md,
# "The box"). The files are on /run, so a boot starts clean.
{ config, lib, ... }:

let
  proxy = config.losos.edgeGateway;
  link = config.lososInternal.edgeLink;
in
{
  imports = [ ./link.nix ];

  config.systemd.services.lososd = lib.mkIf (config.losos.backend.package != null && link.live) {
    environment = {
      LOSOS_APPLIANCE_ID = proxy.applianceId;
      # lososd mints the token (64 hex characters, 0600) when absent, so a
      # stock box can enrol with a gateway of its network that takes any box
      # on first contact; an official edge has to be given it out of band.
      LOSOS_PROXY_TOKEN_FILE = toString proxy.tokenFile;
      # The env file carries the chosen edge, the marker says there is none.
      LOSOS_EDGE_PATH_FILE = "/run/losos/edge-path.env";
      LOSOS_EDGE_NONE_FILE = "/run/losos/edge-none";
      # The relay pass the official edge issues with the domains view, for
      # announce to hand a local edge. Good for hours, not across a boot.
      LOSOS_RELAY_PASS_FILE = "/run/losos/relay-pass";
      # Present while the gateway the box joined is in use and manages it;
      # announce says so on its heartbeats.
      LOSOS_EDGE_MANAGED_FILE = "/run/losos/edge-managed";
      # What the edge last answered announce: the box counts as joined, and
      # locks what the gateway sets, only once that says it took the box.
      LOSOS_EDGE_ANSWER_FILE = link.answerFile;
      # The configured edge's tunnel pin; a gateway's goes under the folder.
      LOSOS_EDGE_PIN_DIR = "/var/secrets/losos-edge-pins";
      LOSOS_EDGE_TUNNEL_PIN_FILE = toString proxy.tunnelPinFile;
    }
    // lib.optionalAttrs link.joined {
      # The units run for the gateway an administrator connected the box to,
      # and for no other edge.
      LOSOS_EDGE_LINK = "joined";
    };
  };
}
