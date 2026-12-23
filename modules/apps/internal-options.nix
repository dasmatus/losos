# The apps' and the store's internal options, split out of
# modules/options.nix (imported through modules/options-split.nix, so
# every system declares them).
{ lib, ... }:
{
  # What modules/apps/ hands to modules/quadlets.nix.
  options.lososInternal.apps = {
    traefikDir = lib.mkOption {
      type = lib.types.str;
      internal = true;
      description = "Traefik's file-provider directory, where store services get their LAN-only routes.";
    };
  };

  # The store sync job, exposed as an internal option so the test can build
  # and run the exact script the appliance uses without booting a VM.
  options.lososInternal.store = {
    syncScript = lib.mkOption {
      type = lib.types.path;
      internal = true;
      description = "The script lososd triggers (and the path unit watches) to make the store's units and stacks from the records.";
    };
  };
}
