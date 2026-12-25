# Who may see a document of LosOS Cloud, for lososd, which keeps the
# document's chat room to those people (backend/src/office_rooms/viewers.rs).
#
# The answer is in LosOS Cloud's tables, and lososd is root: rather than
# open files another service writes, it asks over a socket only root can
# open. Each question gets its own process, as LosOS Cloud's user, with no
# network and nothing else of the box.
{
  config,
  lib,
  ...
}:

let
  pkg = config.losos.backend.package;
  stateDir = "/var/lib/losos-cloud";
  socket = "/run/losos-cloud-viewers/ask.sock";
in
{
  config = lib.mkIf config.lososInternal.appSignIn.cloud {
    systemd.services.lososd.environment.LOSOS_CLOUD_VIEWERS_SOCKET = socket;

    systemd.sockets.losos-cloud-viewers = {
      description = "Who may see a document of LosOS Cloud";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = socket;
        Accept = true;
        SocketMode = "0600";
        DirectoryMode = "0700";
        MaxConnections = 8;
      };
    };
    systemd.services."losos-cloud-viewers@" = {
      description = "Look up who may see one document of LosOS Cloud";
      # The first start carries an older box's files over.
      after = [ "losos-cloud.service" ];
      serviceConfig = {
        ExecStart = "${pkg}/bin/losos-cloud --root ${stateDir} viewers";
        StandardInput = "socket";
        StandardOutput = "socket";
        StandardError = "journal";
        RuntimeMaxSec = "30s";
        LogLevelMax = "notice";
        User = "losos-cloud";
        Group = "losos-cloud";
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        PrivateNetwork = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        TemporaryFileSystem = "/var/lib:ro";
        # Read-write: a reader marks its place beside the tables.
        BindPaths = [ stateDir ];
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
        MemoryMax = "128M";
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
        UMask = "0077";
      };
    };
  };
}
