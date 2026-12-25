# The unit that takes LosOS Cloud's boards into LosOS Repos's issues
# (modules/repos-boards.nix has the script), before LosOS Repos starts.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  pkg = config.losos.backend.package;
  importBoards = import ./repos-boards.nix {
    inherit pkgs pkg;
    inherit (config.lososInternal) copyDb;
    stateDir = "/var/lib/losos-repos";
  };
in
{
  imports = [ ./copy-db.nix ];

  config = lib.mkIf (config.losos.repos.enable && pkg != null) {
    systemd.services.losos-repos-boards-import = {
      description = "Carry LosOS Cloud's boards into LosOS Repos's issues";
      wantedBy = [ "multi-user.target" ];
      # The records may still be in the old folder. An update stops the older
      # LosOS Cloud first; the new one waits its turn for the file, as the
      # copy does.
      after = [
        "losos-repos-migrate.service"
        "losos-cloud.service"
      ];
      before = [ "losos-repos.service" ];
      unitConfig.ConditionPathExists = "/var/lib/losos-cloud/cloud.db";
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe importBoards;
        UMask = "0077";
      };
    };
  };
}
