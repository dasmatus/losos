# hivemind: people's files kept ready on paired boxes
# (backend/hivemind, backend/hivemind-server, handbook in-depth/hivemind).
#
# One service, `losos-hivemind`, as its own user:
#   - LAN port losos.hivemind.port: links from paired boxes (`/link`, a
#     hybrid-signed handshake, then frames sealed per link with P-521 +
#     ML-KEM-1024) and the pairing exchange (`/pair`, closed unless the
#     owner is showing a code). The unit reaches and is reached by LAN
#     and link-local addresses only.
#   - /run/losos-hivemind/control.sock, 0600 under a 0700 directory, so
#     only root (lososd) asks it anything.
#   - its objects (sealed, never readable here without a session's key) and
#     its Turso index in /var/lib/losos-hivemind, under persisted /var.
# The signing key comes from one sealed seed credential, `hivemind-seed`.
# A box takes in other people's files only while it shares its storage, and
# the service runs only while the box shares something or is in a mesh
# (docker/swarm-side.nix). Turned off, everything it kept stays on disk.
{
  config,
  lib,
  ...
}:

let
  cfg = config.losos.hivemind;
  name = "${config.losos.hostName}.local";
in
{
  imports = [ ./hivemind-tls.nix ];
  config = lib.mkIf config.lososInternal.swarmSide.hivemind {
    users.users.losos-hivemind = {
      isSystemUser = true;
      group = "losos-hivemind";
    };
    users.groups.losos-hivemind = { };

    losos.credentials.entries.hivemind-seed = {
      app = "hivemind";
      description = "The seed of this box's hivemind key, which paired boxes know it by.";
      format = "hex-32";
      services = [ "losos-hivemind" ];
    };

    networking.firewall.allowedTCPPorts = [ cfg.port ];

    # The hive plugin (backend/plugins/hive, Settings › Mesh) runs
    # `losos-hivemind ask` from lososd: plugins reach programs, not sockets.
    systemd.services.lososd = {
      path = [ cfg.package ];
      # lososd tells the paired boxes who is on this one
      # (backend/src/http/chat/mesh_people.rs).
      environment.LOSOS_PEOPLE_HIVEMIND = "/run/losos-hivemind/control.sock";
    };

    systemd.services.losos-hivemind = {
      description = "hivemind: people's files kept ready on paired boxes";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      environment = {
        LOSOS_HIVEMIND_NAME = name;
        LOSOS_HIVEMIND_URL = "ws://${name}:${toString cfg.port}";
        LOSOS_HIVEMIND_LISTEN = "[::]:${toString cfg.port}";
        LOSOS_HIVEMIND_STATE = "/var/lib/losos-hivemind";
        LOSOS_HIVEMIND_CONTROL = "/run/losos-hivemind/control.sock";
        LOSOS_HIVEMIND_STANDBY = if config.losos.sharingMyStorage then "1" else "0";
        # The boxes this network's gateway listed (docker/storage-pool.nix).
        LOSOS_HIVEMIND_POOL = if config.losos.sharingLocally then "1" else "0";
      };
      serviceConfig = {
        ExecStart = lib.getExe cfg.package;
        User = "losos-hivemind";
        Group = "losos-hivemind";
        StateDirectory = "losos-hivemind";
        StateDirectoryMode = "0700";
        RuntimeDirectory = "losos-hivemind";
        RuntimeDirectoryMode = "0700";
        UMask = "0077";
        Restart = "on-failure";
        RestartSec = 5;
        # LAN, link-local and loopback only, both ways.
        IPAddressDeny = "any";
        IPAddressAllow = [
          "localhost"
          "link-local"
          "10.0.0.0/8"
          "172.16.0.0/12"
          "192.168.0.0/16"
          "fc00::/7"
        ];
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        RestrictAddressFamilies = [
          "AF_UNIX"
          "AF_INET"
          "AF_INET6"
        ];
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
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
        MemoryDenyWriteExecute = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
        # The worst-case box has 4 GiB; hivemind is a guest on it.
        MemoryMax = "512M";
        Nice = 5;
      };
    };
  };
}
