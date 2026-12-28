# Carries the authenticator apps and passkeys an older build kept in LosOS
# Login's own SQLite file over to rqlite (modules/login-rqlite.nix), once
# (`losos-login import-sessions`, backend/src/signon/import/old_file.rs).
# Imported by modules/login.nix.
#
# Without it a box updated from such a build asks its people for a password
# alone. It runs before LosOS Login starts, also on a box that made the move
# without it: what rqlite has already is never replaced. The old file is
# read from a copy in the unit's own /tmp and stays on disk for the erase. A run that fails is tried again,
# and the marker /var/lib/losos-login/carried says one went through. A box
# that turned rqlite off after that kept writing to the old file, so a file
# newer than the marker is carried again.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.identity;
  enabled = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  peopleFile = "/var/lib/losos-identity/users.yml";
  state = "/var/lib/losos-login";
  sessions = "${state}/sessions.sqlite3";
  marker = "${state}/carried";
  wanted = pkgs.writeShellScript "losos-login-carry-wanted" ''
    [ ! -e ${marker} ] || [ ${sessions} -nt ${marker} ] || [ ${sessions}-wal -nt ${marker} ]
  '';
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
      ];
      serviceConfig = {
        Type = "oneshot";
        User = "losos-login";
        Group = "losos-login";
        StateDirectory = "losos-login";
        StateDirectoryMode = "0700";
        ExecCondition = wanted;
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
