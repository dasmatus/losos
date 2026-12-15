# Super duper secure messaging: SimpleX Chat CLI (nix/simplex-chat.nix) as a
# hardened service, one SimpleX profile per person, the SQLCipher key a sealed
# credential (`simplex-db-key`, never rotated), the WebSocket API on loopback
# for lososd alone, private routing always on, no message text logged.
# Tor, the firewall's owner rules and /sensitive/: ./super-duper-secure-messaging/network.nix.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.superDuperSecureMessaging;
  package = pkgs.callPackage ../nix/simplex-chat.nix { };
  live = config.losos.chat.enable && cfg.enable;
  name = "losos-super-duper-secure-messaging";

  # Every argument but `-d` and `-k`, which the wrapper adds; no key in
  # here. Tor flags only with tor.enable.
  simplexArgs = [
    "-p"
    (toString cfg.port)
    "-y"
    "--smp-proxy"
    "always"
    "--smp-proxy-fallback"
    "no"
  ]
  ++ lib.optionals (cfg.smpServers != [ ]) [
    "-s"
    (lib.concatStringsSep " " cfg.smpServers)
  ]
  ++ lib.optionals cfg.tor.enable [
    "--socks-proxy"
    "127.0.0.1:${toString cfg.tor.socksPort}"
    "--socks-mode"
    "always"
    "--host-mode"
    "onion"
    "--tcp-timeout"
    "30"
  ]
  ++ [
    "-l"
    "error"
  ];

  # simplex-chat 7.1.7 takes the key only as -k (no file, stdin or env option),
  # so it sits in /proc/<pid>/cmdline for any process that can see this one;
  # ProtectProc only hides other processes from this unit, not this from them.
  # The first user's name goes only to a new database: simplex-chat refuses to
  # start when it differs from the active user's, which is a person's later.
  wrapper = pkgs.writeShellScript name ''
    first=()
    [ -e "$STATE_DIRECTORY/simplex_chat.db" ] || first=(--user-display-name LosOS)
    exec ${lib.escapeShellArg (lib.getExe package)} \
      -d "$STATE_DIRECTORY/simplex" \
      -k "$(cat "$CREDENTIALS_DIRECTORY/simplex-db-key")" \
      "''${first[@]}" \
      ${lib.escapeShellArgs simplexArgs}
  '';
in
{
  imports = [ ./super-duper-secure-messaging/network.nix ];

  config = lib.mkMerge [
    (lib.mkIf config.losos.chat.enable {
      systemd.services.lososd.environment.LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS =
        if cfg.enable && cfg.suggestions.enable then "1" else "0";
    })

    (lib.mkIf live {
      users.groups.losos-super-duper-secure = { };
      users.users.losos-super-duper-secure = {
        isSystemUser = true;
        group = "losos-super-duper-secure";
      };

      losos.credentials.entries.simplex-db-key = {
        app = "chat";
        description = "The key of the SimpleX database behind Super duper secure messaging mode.";
        format = "hex-32";
        services = [ name ];
        legacy = [ "/var/secrets/losos-super-duper-secure-messaging/db.key" ];
      };

      systemd.services.${name} = {
        description = "Super duper secure messaging mode (SimpleX Chat CLI)";
        wantedBy = [ "multi-user.target" ];
        after = [ "network.target" ] ++ lib.optional cfg.tor.enable "tor.service";
        wants = lib.optional cfg.tor.enable "tor.service";
        environment.LOSOS_SIMPLEX_FLAGS = lib.concatStringsSep " " simplexArgs;
        serviceConfig = {
          ExecStart = "${wrapper}";
          User = "losos-super-duper-secure";
          Group = "losos-super-duper-secure";
          StateDirectory = name;
          StateDirectoryMode = "0700";
          StandardInput = "null";
          # As losos-chat (modules/chat.nix); MemoryDenyWriteExecute stays
          # off, GHC's runtime needs it.
          ProtectSystem = "strict";
          ProtectHome = true;
          PrivateTmp = true;
          PrivateDevices = true;
          NoNewPrivileges = true;
          CapabilityBoundingSet = "";
          ProtectKernelTunables = true;
          ProtectKernelModules = true;
          ProtectKernelLogs = true;
          ProtectControlGroups = true;
          ProtectClock = true;
          ProtectHostname = true;
          ProtectProc = "invisible";
          ProcSubset = "pid";
          RestrictNamespaces = true;
          RestrictRealtime = true;
          RestrictSUIDSGID = true;
          LockPersonality = true;
          RestrictAddressFamilies = [
            "AF_INET"
            "AF_INET6"
            "AF_UNIX"
          ];
          SystemCallArchitectures = "native";
          SystemCallFilter = [
            "@system-service"
            "~@privileged"
          ];
          UMask = "0077";
          Restart = "on-failure";
          MemoryMax = "512M";
        };
      };

      systemd.services.lososd = {
        after = [ "${name}.service" ];
        wants = [ "${name}.service" ];
        environment = {
          LOSOS_SUPER_DUPER_SECURE_API = "127.0.0.1:${toString cfg.port}";
          LOSOS_SUPER_DUPER_SECURE_USERS_FILE = "/var/lib/losos/super-duper-secure-users.json";
        };
      };
    })
  ];
}
