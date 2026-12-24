# Options whose feature is gone. Each is a whole subtree that takes anything
# and does nothing, so an older overrides.nix still evaluates. lososd drops
# their lines when it next writes the file (`Retired` in
# backend/state-core/src/overrides/retired.rs), and nix/options-retired.nix keeps them off the
# Advanced pane.
{ lib, ... }:
let
  skypilot = lib.mkOption {
    type = lib.types.anything;
    default = { };
    visible = false;
    internal = true;
    description = "No longer used: the edge runs no SkyPilot. Accepted and ignored.";
  };
in
{
  options.losos = {
    ai.skypilot = skypilot;
    edge.skypilot = skypilot;
    edge.gateway.skypilot = skypilot;
    edgeGateway.skypilot = skypilot;
    edgeGateway.appliance.skypilot = skypilot;
  };
}
