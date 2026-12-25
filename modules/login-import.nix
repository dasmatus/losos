# Carries the authenticator apps and passkeys an older build kept in
# Authelia's database over to LosOS Login, once, before LosOS Login first
# starts (`losos-login import-authelia`, backend/src/signon/import/).
# Imported by modules/identity.nix.
#
# It runs only on a box that has Authelia's database and has not been
# through it yet: the marker /var/lib/losos-login/imported says it has. It
# runs as root, because the database belongs to Authelia's old user, which
# no longer exists, and hands LosOS Login's folder back to its user after.
# Authelia's database is only read and stays on disk for the erase. What
# was carried, and what was not, is in /var/lib/losos-login/import.json.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.identity;
  enabled = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  autheliaDb = "/var/lib/authelia-losos/db.sqlite3";
  state = "/var/lib/losos-login";
  rqlite = import ./login-rqlite-client.nix {
    inherit (cfg) rqlite;
    credentials = "$CREDENTIALS_DIRECTORY";
  };
  marker = "${state}/imported";
in
{
  config = lib.mkIf enabled {
    systemd.services.losos-login-import = {
      description = "Carry second factors over to LosOS Login, once";
      wantedBy = [
        "multi-user.target"
        "losos-login.service"
      ];
      before = [ "losos-login.service" ];
      after = lib.optional cfg.rqlite.enable "losos-login-rqlite.service";
      requires = lib.optional cfg.rqlite.enable "losos-login-rqlite.service";
      unitConfig.ConditionPathExists = [
        autheliaDb
        "!${marker}"
      ];
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        UMask = "0077";
        NoNewPrivileges = true;
        PrivateTmp = true;
        PrivateNetwork = !cfg.rqlite.enable;
        ProtectHome = true;
      };
      # The two keys are credentials (modules/identity-credentials.nix).
      script = ''
        install -d -m 0700 -o losos-login -g losos-login ${state}
        # Whatever happens, LosOS Login must own what this run made.
        trap 'chown -R losos-login:losos-login ${state}' EXIT
        ${config.losos.backend.package}/bin/losos-login import-authelia \
          --authelia-db ${autheliaDb} \
          --authelia-key "$CREDENTIALS_DIRECTORY/authelia-storage" \
          ${
            if cfg.rqlite.enable then
              rqlite.flags
            else
              "--sessions ${state}/sessions.sqlite3"
          } \
          --factor-key "$CREDENTIALS_DIRECTORY/login-factor-key" \
          --report ${state}/import.json
        touch ${marker}
      '';
    };
  };
}
