# The link a box keeps to an edge (modules/proxy.nix), and when.
#
# A box that is reachable from outside (losos.edgeGateway.tunnel.enable)
# always keeps one, and the edge sends it the public traffic. Any other box
# has the same two units built in, and lososd starts them only while the box
# is connected to a gateway on its own network: that gateway manages the box
# over the link, and nothing of the box is published through it
# (modules/proxy/manage.nix).
{ config, lib, ... }:

let
  inherit (config) losos;
  link = config.lososInternal.edgeLink;
  internal =
    type: description: default:
    lib.mkOption {
      inherit type default description;
      internal = true;
      readOnly = true;
    };
in
{
  options.lososInternal.edgeLink = {
    public = internal lib.types.bool "The edge sends this box the traffic of its public names." (
      losos.edgeGateway.tunnel.enable
    );
    joined = internal lib.types.bool "The link is there for the gateway the box is connected to alone." (
      !link.public
      && !losos.edgeless
      && losos.admin.enable
      && losos.backend.package != null
      && losos.edgeGateway.registrar.package != null
    );
    live = internal lib.types.bool "The two units of modules/proxy.nix exist." (
      link.public || link.joined
    );
    managePort = internal lib.types.port "Where the calls of the gateway arrive when nothing is public." 8449;
    answerFile = internal lib.types.str "The edge's last answer, for lososd." "/run/losos/edge-answer.json";
  };
}
