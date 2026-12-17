# The apps' and the store's internal options, split out of
# modules/options.nix (imported through modules/options-split.nix, so
# every system declares them).
{ lib, ... }:
{
  # The seam modules/apps/ hands to modules/quadlets.nix: the SAME
  # compose-to-quadlet jq generator and the SAME rootless [Service] stub the
  # installed apps use, so a store service and an app service cannot drift
  # apart in how they are hardened. Internal: nothing outside the modules
  # chooses these paths.
  options.lososInternal.apps = {
    quadletGenerator = lib.mkOption {
      type = lib.types.path;
      internal = true;
      description = "The jq filter that turns one shaped Compose service into a .container file.";
    };
    quadletService = lib.mkOption {
      type = lib.types.path;
      internal = true;
      description = "The [Service] lines for Podman rootless as `notshared`, appended to every generated .container file.";
    };
    quadletServices = lib.mkOption {
      type = lib.types.lazyAttrsOf lib.types.path;
      internal = true;
      description = "The same [Service] lines for each account an app or a store service may run as.";
    };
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
      description = "The script lososd triggers (and the path unit watches) to regenerate store quadlets from the records.";
    };
  };
}
