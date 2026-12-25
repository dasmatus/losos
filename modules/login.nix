# LosOS Login, the box's own sign-in service, `losos-login`
# (backend/src/signon/). It answers on a loopback port the /auth/api/ paths
# nginx, lososd and the pages without JavaScript ask, and serves its own
# sign-in page at /auth/. modules/identity.nix keeps the nginx side.
#
# It runs as its own user, reads the people file lososd writes (the group
# lososd hands it to is this user's) and keeps its sessions, second factors
# and OAuth tokens in SQLite under /var/lib/losos-login, which is persisted
# with the rest of /var. It starts only once the people file exists, so a
# box that is not claimed yet has nobody to sign in. The secrets of
# authenticator apps are sealed with a key of its own (`login-factor-key`,
# modules/identity-credentials.nix). The OAuth clients are
# modules/login-clients.nix.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.identity;
  enabled = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  user = "losos-login";
  peopleFile = "/var/lib/losos-identity/users.yml";
  # lososd's client secret's digest, made by losos-identity-setup
  # (modules/identity.nix) and handed to the unit as a credential.
  digestName = "oidc-lososd-digest";
  rqlite = import ./login-rqlite-client.nix {
    inherit (cfg) rqlite;
    credentials = "%d";
  };
  clients = import ./login-clients.nix {
    inherit pkgs;
    digestFile = "/run/credentials/losos-login.service/${digestName}";
  };
in
{
  imports = [
    ./login-rqlite.nix
    ./login-carry.nix
  ];
  config = lib.mkIf enabled {
    users.users.${user} = {
      isSystemUser = true;
      group = user;
    };
    users.groups.${user} = { };

    systemd.services.losos-login = {
      description = "LosOS Login, the box's sign-in";
      wantedBy = [ "multi-user.target" ];
      after =
        [ "losos-identity-setup.service" ]
        ++ lib.optional cfg.rqlite.enable "losos-login-rqlite.service";
      wants = [ "losos-identity-setup.service" ];
      requires = lib.optional cfg.rqlite.enable "losos-login-rqlite.service";
      # Not before the claim: there is nobody to sign in yet.
      unitConfig.ConditionPathExists = peopleFile;
      # An update restarts it in one step. Stopped first, the path unit below
      # would start it at once from the old unit, on the old store.
      stopIfChanged = false;
      serviceConfig = {
        User = user;
        Group = user;
        StateDirectory = "losos-login";
        StateDirectoryMode = "0700";
        LoadCredential = [ "${digestName}:/var/secrets/losos-identity/oidc-lososd.digest" ];
        ExecStart = lib.concatStringsSep " " (
          [
            "${config.losos.backend.package}/bin/losos-login"
            "--listen 127.0.0.1:${toString cfg.port}"
            "--people ${peopleFile}"
          ]
          ++ lib.optional cfg.rqlite.enable
            rqlite.flags
          ++ lib.optional (!cfg.rqlite.enable)
            "--sessions /var/lib/losos-login/sessions.sqlite3"
          ++ [
            # From the credential store (modules/identity-credentials.nix).
            "--factor-key %d/login-factor-key"
            "--oauth-clients ${clients}"
          ]
          ++ lib.optional (!cfg.rqlite.enable)
            "--grants /var/lib/losos-login/grants.sqlite3"
          ++ [
            "--tokens ${../admin-ui/app/src/styles/tokens.css}"
            "--logo ${../admin-ui/app/assets/images/salmon.png}"
            # The admin pages' pixel field behind the page, and its still
            # frame for a browser without JavaScript (admin-ui/app/login-field.ts).
            "--field ${config.losos.admin.ui}/auth/field.js"
            "--field-still ${config.losos.admin.ui}/backgrounds/pixels.svg"
          ]
        );
        Restart = "always";
        RestartSec = "2s";
        NoNewPrivileges = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectProc = "invisible";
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
