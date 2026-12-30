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
  # Why each of the others is gone.
  other = what: skypilot // { description = "No longer used: ${what} Accepted and ignored."; };
  market = {
    backups.enable = other "every storage order has its backup door.";
    storageClass = other "a storage order is a Docker volume.";
  };
in
{
  options.losos = {
    edge.market = market;
    edgeGateway.market = market;
    ai.skypilot = skypilot;
    cache.ghcr.ephemeral = other "the GHCR cache stores nothing.";
    t3code.machines = other "a box runs one T3 Code machine, for its edge.";
    edge.skypilot = skypilot;
    edge.gateway.skypilot = skypilot;
    edgeGateway.skypilot = skypilot;
    edgeGateway.appliance.skypilot = skypilot;
  };
}
