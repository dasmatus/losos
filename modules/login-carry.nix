# Carries the authenticator apps and passkeys an older build kept in LosOS
# Login's own SQLite file over to rqlite (modules/login-rqlite.nix), once
# (`losos-login import-sessions`, backend/src/signon/import/old_file.rs).
# Imported by modules/login.nix.
#
# Without it a box updated from such a build asks its people for a password
# alone. It runs before LosOS Login starts, also on a box that made the move
# without it: what rqlite has already is never replaced. The old file is
# only read and stays on disk for the erase. A run that fails is tried again,
# and the marker /var/lib/losos-login/carried says one went through.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.identity;
  enabled =
    cfg.enable && cfg.rqlite.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  peopleFile = "/var/lib/losos-identity/users.yml";
  state = "/var/lib/losos-login";
  sessions = "${state}/sessions.sqlite3";
  marker = "${state}/carried";
  rqlite = import ./login-rqlite-client.nix {
    inherit (cfg) rqlite;
    credentials = "%d";
  };
in
{
  config = lib.mkIf enabled {
    # The key the apps' secrets are sealed with (modules/identity-credentials.nix).
    losos.credentials.entries.login-factor-key.services = [ "losos-login-carry" ];
    losos.credentials.entries.rqlite-password.services = [ "losos-login-carry" ];

    systemd.services.losos-login-carry = {
      description = "Carry second factors over to LosOS Login's rqlite store, once";
      wantedBy = [
        "multi-user.target"
        "losos-login.service"
      ];
      # The newer of the two old stores first: the other fills what is missing.
      before = [
        "losos-login.service"
        "losos-login-import.service"
      ];
      after = [ "losos-login-rqlite.service" ];
      requires = [ "losos-login-rqlite.service" ];
      unitConfig.ConditionPathExists = [
        peopleFile
        sessions
        "!${marker}"
      ];
      serviceConfig = {
        Type = "oneshot";
        User = "losos-login";
        Group = "losos-login";
        StateDirectory = "losos-login";
        StateDirectoryMode = "0700";
        ExecStart = lib.concatStringsSep " " [
          "${config.losos.backend.package}/bin/losos-login import-sessions"
          "--people ${peopleFile}"
          "--sessions ${sessions}"
          rqlite.flags
          "--factor-key %d/login-factor-key"
        ];
        ExecStartPost = "${pkgs.coreutils}/bin/touch ${marker}";
        Restart = "on-failure";
        RestartSec = "30s";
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
  };
}
