# Traefik, which holds losos.apps.ports: one entrypoint per port, LAN
# only. It reads its routes from the files in traefikDir: the install job
# writes one per app with a page, the store one per service. No account's
# Docker socket is open to it. Its API and metrics answer on 127.0.0.1 only
# (losos.apps.traefikPort), for the job and for the statistics.
#
# nginx stays the front door: LosOS Login's auth_request, the CSP arms
# and the sockets only its group may open live in its vhost. Traefik is a
# user of its own, so a bug in it cannot read the owner's files.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  common = import ./common.nix { inherit pkgs lib config; };
  inherit (common)
    cfg
    enabled
    traefikDir
    ;
  traefik = import ./traefik-config.nix { inherit pkgs lib common; };
in
{
  config = lib.mkIf enabled {
    systemd.tmpfiles.rules = [
      "d /var/lib/losos-apps 0755 root root -"
      "d ${traefikDir} 0755 root root -"
      "L+ ${traefikDir}/00-losos.yml - - - - ${traefik.middleware}"
      # nginx's forwards, one file per app, before Traefik held the range.
      "R /var/lib/losos-apps/nginx - - - - -"
    ];

    users.users.losos-traefik = {
      isSystemUser = true;
      group = "losos-traefik";
      description = "Traefik, the LAN ports of the installed apps";
    };
    users.groups.losos-traefik = { };

    systemd.services.losos-traefik = {
      description = "Traefik, the LAN ports of the installed apps";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [
        "network-online.target"
        "systemd-tmpfiles-setup.service"
      ];
      serviceConfig = {
        ExecStart = "${pkgs.traefik}/bin/traefik --configFile=${traefik.static}";
        User = "losos-traefik";
        Group = "losos-traefik";
        Restart = "always";
        RestartSec = 2;
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectProc = "invisible";
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        RestrictNamespaces = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
        ];
        SystemCallArchitectures = "native";
        SystemCallFilter = [ "@system-service" ];
        LimitNOFILE = 65536;
      };
    };

    networking.firewall = {
      allowedTCPPortRanges = [
        {
          inherit (cfg.ports) from to;
        }
      ];
      # IPv4 only, as nginx's forwards were. `lan-only` can name the LAN
      # only there: an IPv6 neighbour has a global address like anyone
      # else's. Go listens on both families for any wildcard, so the
      # firewall resets IPv6 connections to the range, and a laptop that
      # tries IPv6 first falls back to IPv4 instead of reading a 403.
      extraCommands = lib.mkIf config.networking.firewall.enable ''
        ip6tables -w -D ${traefik.ipv6Refuse} 2>/dev/null || true
        ip6tables -w -I ${traefik.ipv6Refuse}
      '';
      extraStopCommands = lib.mkIf config.networking.firewall.enable ''
        ip6tables -w -D ${traefik.ipv6Refuse} 2>/dev/null || true
      '';
    };

  };
}
