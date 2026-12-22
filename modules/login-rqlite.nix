# rqlite: the Raft-replicated SQLite store behind LosOS Login's sessions,
# second factors and OAuth grants (modules/login.nix), so they scale across
# Docker Swarm nodes. Imported by modules/login.nix.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.identity;
  rqlite = cfg.rqlite;
  enabled =
    cfg.enable && rqlite.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  peopleFile = "/var/lib/losos-identity/users.yml";
  # rqlited refuses to start on 0.0.0.0 with no address to advertise, and being
  # in the mesh gives it none, so only advertiseAddr leaves loopback.
  cluster = rqlite.advertiseAddr != null;
  bind = if cluster then "0.0.0.0" else "127.0.0.1";
  dataDir = "/var/lib/losos-login-rqlite";
  ready = pkgs.writeShellScript "losos-login-rqlite-ready" ''
    for _ in $(${pkgs.coreutils}/bin/seq 1 10); do
      if ${pkgs.curl}/bin/curl -fsS --max-time 1 \
        http://127.0.0.1:${toString rqlite.httpPort}/readyz >/dev/null; then
        exit 0
      fi
      ${pkgs.coreutils}/bin/sleep 1
    done
    exit 1
  '';
in
{
  config = lib.mkIf enabled {
    assertions = [
      {
        assertion = rqlite.join == [ ] || cluster;
        message = "losos.identity.rqlite.join needs losos.identity.rqlite.advertiseAddr: peers must reach this node.";
      }
    ];

    systemd.services.losos-login-rqlite = {
      description = "rqlite Raft-replicated SQLite store for LosOS Login";
      after = [ "network.target" ];
      # Not before the claim: there is nobody to sign in yet.
      unitConfig.ConditionPathExists = peopleFile;
      serviceConfig = {
        User = "losos-login";
        Group = "losos-login";
        StateDirectory = "losos-login-rqlite";
        StateDirectoryMode = "0700";
        ExecStart = lib.concatStringsSep " " (
          [
            "${pkgs.rqlite}/bin/rqlited"
            "-node-id ${rqlite.nodeId}"
            "-http-addr ${bind}:${toString rqlite.httpPort}"
            "-raft-addr ${bind}:${toString rqlite.raftPort}"
          ]
          ++ lib.optionals (rqlite.advertiseAddr != null) [
            "-http-adv-addr ${rqlite.advertiseAddr}:${toString rqlite.httpPort}"
            "-raft-adv-addr ${rqlite.advertiseAddr}:${toString rqlite.raftPort}"
          ]
          ++ lib.optional (rqlite.join != [ ])
            "-join ${lib.concatStringsSep "," rqlite.join}"
          ++ [ dataDir ]
        );
        ExecStartPost = ready;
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
          "AF_INET6"
          "AF_UNIX"
        ];
        RestrictNamespaces = true;
        LockPersonality = true;
        SystemCallArchitectures = "native";
        CapabilityBoundingSet = "";
        UMask = "0077";
      };
    };

    networking.firewall.allowedTCPPorts = lib.mkIf cluster [ rqlite.httpPort rqlite.raftPort ];
  };
}
