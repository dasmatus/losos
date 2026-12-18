# LosOS Login's own sign-in service, `losos-login` (backend/src/signon/),
# when losos.identity.engine is "losos-login". It takes Authelia's place on
# the same loopback port, answers the same /auth/api/ paths nginx, lososd
# and the pages without JavaScript ask, and serves its own sign-in page at
# /auth/. modules/identity.nix keeps the nginx side and turns Authelia and
# its Redis off for it.
#
# It runs as its own user, reads the people file lososd writes (the group
# lososd hands it to is this user's) and keeps its sessions in SQLite under
# /var/lib/losos-login, which is persisted with the rest of /var. Like
# Authelia it starts only once the people file exists, so a box that is not
# claimed yet has nobody to sign in.
{
  config,
  lib,
  ...
}:
let
  cfg = config.losos.identity;
  enabled =
    cfg.enable
    && cfg.engine == "losos-login"
    && config.losos.admin.enable
    && config.losos.admin.ui != null;
  user = "losos-login";
  peopleFile = "/var/lib/losos-identity/users.yml";
in
{
  config = lib.mkIf enabled {
    users.users.${user} = {
      isSystemUser = true;
      group = user;
    };
    users.groups.${user} = { };

    systemd.services.losos-login = {
      description = "LosOS Login, the box's sign-in";
      wantedBy = [ "multi-user.target" ];
      after = [ "losos-identity-setup.service" ];
      wants = [ "losos-identity-setup.service" ];
      # Not before the claim: there is nobody to sign in yet.
      unitConfig.ConditionPathExists = peopleFile;
      serviceConfig = {
        User = user;
        Group = user;
        StateDirectory = "losos-login";
        StateDirectoryMode = "0700";
        ExecStart = lib.concatStringsSep " " [
          "${config.losos.backend.package}/bin/losos-login"
          "--listen 127.0.0.1:${toString cfg.port}"
          "--people ${peopleFile}"
          "--sessions /var/lib/losos-login/sessions.sqlite3"
          "--tokens ${../admin-ui/app/src/styles/tokens.css}"
          "--logo ${../admin-ui/app/assets/images/salmon.png}"
        ];
        Restart = "always";
        RestartSec = "2s";
        NoNewPrivileges = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_UNIX"
        ];
        RestrictNamespaces = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        SystemCallArchitectures = "native";
        CapabilityBoundingSet = "";
        UMask = "0077";
      };
    };

    # Start it once the claim writes the first person.
    systemd.paths.losos-login = {
      description = "Start LosOS Login once the box has its first person";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathExists = peopleFile;
        Unit = "losos-login.service";
      };
    };
  };
}
