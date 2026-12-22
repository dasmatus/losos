# Traefik, which holds losos.apps.ports: one entrypoint per port, LAN
# only. It reads routes off notshared's containers, whose labels the
# shaping writes (backend/src/compose.rs `route`), through
# losos-podman-api, a socket-activated Podman API of notshared that only
# Traefik's group may open; an app of another account gets a route file
# in traefikDir from the job. Its API and metrics answer on 127.0.0.1
# only (losos.apps.traefikPort), for the job and for the statistics.
#
# nginx stays the front door: LosOS Login's auth_request, the CSP arms
# and the sockets only its group may open live in its vhost. Traefik is
# not notshared: whoever opens the Podman API can run anything as
# notshared anyway, but a Traefik bug still cannot read the owner's files.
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
    owner
    podmanApiSocket
    podmanEnv
    podmanPkg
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

    # notshared's Podman API, for Traefik alone: the socket is
    # notshared's and Traefik's group may open it. Socket-activated, so a
    # box with no installs runs no API until Traefik first asks.
    systemd.sockets.losos-podman-api = {
      description = "Podman API of notshared, for Traefik";
      wantedBy = [ "sockets.target" ];
      listenStreams = [ podmanApiSocket ];
      socketConfig = {
        SocketUser = "notshared";
        SocketGroup = "losos-traefik";
        SocketMode = "0660";
        DirectoryMode = "0755";
      };
    };
    systemd.services.losos-podman-api = {
      description = "Podman API of notshared, for Traefik";
      requires = [ "losos-podman-api.socket" ];
      wants = [ "user@${toString owner.uid}.service" ];
      after = [
        "losos-podman-api.socket"
        "user@${toString owner.uid}.service"
      ];
      environment = podmanEnv;
      path = [ "/run/wrappers" ];
      serviceConfig = {
        User = "notshared";
        Group = "notshared";
        # No address: Podman takes the socket systemd hands it.
        ExecStart = "${podmanPkg}/bin/podman system service --time=0";
        Restart = "on-failure";
        # Stopping the API must not take the apps' containers with it.
        KillMode = "process";
      };
    };

    systemd.services.losos-traefik = {
      description = "Traefik, the LAN ports of the installed apps";
      wantedBy = [ "multi-user.target" ];
      wants = [
        "network-online.target"
        "losos-podman-api.socket"
      ];
      after = [
        "network-online.target"
        "losos-podman-api.socket"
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
          "AF_UNIX"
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
