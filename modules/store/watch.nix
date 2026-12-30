# What starts losos-store-sync (modules/store/sync.nix): boot, and every
# record lososd writes or removes, so an install runs right away.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:

let
  inherit (config.losos.store) enable stateDir;
  userManagers = [ "user@${toString config.users.users.notshared.uid}.service" ];
  # One file per install, written and removed last (backend/src/store.rs).
  installed = "${stateDir}/installed";
in
{
  config = lib.mkIf (enable && (options.lososInternal.apps.traefikDir.isDefined or false)) {
    # Not RemainAfterExit: a path unit starts nothing that is still active,
    # and the box would run no install before its next boot.
    systemd.services.losos-store-sync = {
      description = "Make the store's units and stacks from the records lososd wrote";
      wantedBy = [ "losos-store-quadlets.target" ];
      wants = userManagers ++ [ "network-online.target" ];
      after = [
        "network-online.target"
        "losos-stacks-tidy.service"
      ]
      ++ userManagers;
      path = [ pkgs.findutils ];
      # Many records at once are no reason to stop looking at them.
      startLimitIntervalSec = 0;
      serviceConfig.Type = "oneshot";
      # systemd does not look at the paths while this runs, so a record that
      # came in meanwhile is another round here.
      script = ''
        records() {
          find ${lib.escapeShellArg installed} -printf '%p %T@ %s\n' 2> /dev/null | sort || true
        }
        seen=
        while now=$(records) && [ "$now" != "$seen" ]; do
          seen=$now
          ${lib.getExe config.lososInternal.store.syncScript}
        done
      '';
    };
    systemd.paths.losos-store-watch = {
      description = "Watch the store's installed records";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        # This folder and nothing else. With a second path here, an event for
        # it makes systemd set up every watch again, and a record removed at
        # that moment is never seen (nix/tests/store-watch.nix).
        PathChanged = installed;
        Unit = "losos-store-sync.service";
      };
    };
  };
}
