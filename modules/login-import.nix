# Carries the authenticator apps and passkeys an older build kept in
# Authelia's database over to LosOS Login, once, before LosOS Login first
# starts (`losos-login import-authelia`, backend/src/signon/import/).
# Imported by modules/identity.nix.
#
# It runs only on a box that has Authelia's database and has not been
# through it yet: the marker /var/lib/losos-login/imported says it has. The
# database belongs to Authelia's old user, which no longer exists, so root
# hands LosOS Login's user a copy and opens nothing itself. Authelia's own
# file stays on disk for the erase. What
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
    credentials = "%d";
  };
  marker = "${state}/imported";
  copies = "/run/losos-login-import";
  # Root owns the folder, so nothing can swap a file while it is made. A
  # link is not followed. An unfinished change (-journal) stops the import.
  handOver = pkgs.writeShellScript "losos-login-import-copy" ''
    set -eu
    export PATH=${pkgs.coreutils}/bin
    rm -rf ${copies}
    install -d -m 0750 -o root -g losos-login ${copies}
    for ending in "" -wal -journal; do
      if [ -f "${autheliaDb}$ending" ] && [ ! -L "${autheliaDb}$ending" ]; then
        install -m 0600 -o losos-login -g losos-login \
          "${autheliaDb}$ending" "${copies}/db.sqlite3$ending"
      fi
    done
  '';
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
      after = [ "losos-login-rqlite.service" ];
      requires = [ "losos-login-rqlite.service" ];
      unitConfig.ConditionPathExists = [
        autheliaDb
        "!${marker}"
      ];
      serviceConfig = {
        Type = "oneshot";
        User = "losos-login";
        Group = "losos-login";
        StateDirectory = "losos-login";
        StateDirectoryMode = "0700";
        ExecStartPre = "+${handOver}";
        # The two keys are credentials (modules/identity-credentials.nix).
        ExecStart = lib.concatStringsSep " " [
          "${config.losos.backend.package}/bin/losos-login import-authelia"
          "--authelia-db ${copies}/db.sqlite3"
          "--authelia-key %d/authelia-storage"
          rqlite.flags
          "--factor-key %d/login-factor-key"
          "--report ${state}/import.json"
        ];
        ExecStartPost = "${pkgs.coreutils}/bin/touch ${marker}";
        ExecStopPost = "+${pkgs.coreutils}/bin/rm -rf ${copies}";
        Restart = "on-failure";
        RestartSec = "30s";
        UMask = "0077";
        NoNewPrivileges = true;
        PrivateTmp = true;
        ProtectHome = true;
      };
    };
  };
}
