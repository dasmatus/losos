# The one part of LosOS Repos that reads other sites: the pictures people
# link in descriptions and comments, and GitHub, GitLab and other Git servers
# for an import (backend/src/forge/outside.rs).
#
# losos-repos holds everyone's code and cannot reach another site itself
# (its IPAddressDeny, modules/repos.nix). It asks this socket instead, and
# systemd starts one process per question, with the network and no files. The
# person's browser only ever talks to the box, so the site does not learn
# who is reading.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.repos;
  pkg = config.losos.backend.package;
  socket = "/run/losos-repos-outside/read.sock";
  sandbox = {
    StandardInput = "socket";
    StandardOutput = "socket";
    StandardError = "journal";
    LogLevelMax = "notice";
    DynamicUser = true;
    NoNewPrivileges = true;
    CapabilityBoundingSet = "";
    RestrictAddressFamilies = [
      "AF_UNIX"
      "AF_INET"
      "AF_INET6"
    ];
    # Anyone who may comment can name an address. Nothing on the box
    # and nothing on its networks answers one, whatever a name resolves
    # to or a site redirects to: RFC 1918, carrier-grade NAT and IPv6
    # unique local addresses are out too.
    IPAddressDeny = [
      "localhost"
      "link-local"
      "multicast"
      "10.0.0.0/8"
      "100.64.0.0/10"
      "172.16.0.0/12"
      "192.168.0.0/16"
      "fc00::/7"
    ];
    PrivateTmp = true;
    PrivateDevices = true;
    ProtectSystem = "strict";
    ProtectHome = true;
    TemporaryFileSystem = "/var/lib:ro";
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
    UMask = "0077";
  };
in
{
  config = lib.mkIf (cfg.enable && pkg != null) {
    systemd.services.losos-repos.environment.LOSOS_REPOS_OUTSIDE_SOCKET = socket;

    # A whole repository, for an import; losos-repos does one at a time.
    systemd.sockets.losos-repos-code = {
      description = "Code of other Git servers for LosOS Repos";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = "/run/losos-repos-outside/code.sock";
        Accept = true;
        SocketGroup = "losos-repos";
        SocketMode = "0660";
        MaxConnections = 1;
      };
    };
    systemd.services."losos-repos-code@" = {
      description = "Read one repository from another Git server for LosOS Repos";
      environment = {
        SSL_CERT_FILE = "/etc/ssl/certs/ca-certificates.crt";
        # On the disk: a repository can be larger than the memory.
        TMPDIR = "/var/tmp";
      };
      serviceConfig = sandbox // {
        ExecStart = "${pkg}/bin/losos-repos read-outside --git ${pkgs.gitMinimal}/bin/git";
        RuntimeMaxSec = "3h";
        MemoryMax = "1536M";
        Nice = 10;
        IOSchedulingClass = "idle";
      };
    };

    systemd.sockets.losos-repos-outside = {
      description = "Pictures of other sites for LosOS Repos";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = socket;
        Accept = true;
        SocketGroup = "losos-repos";
        SocketMode = "0660";
        # LosOS Repos asks six at once (forge/pictures/linked.rs).
        MaxConnections = 8;
      };
    };
    systemd.services."losos-repos-outside@" = {
      description = "Read one page or picture of another site for LosOS Repos";
      environment.SSL_CERT_FILE = "/etc/ssl/certs/ca-certificates.crt";
      serviceConfig = sandbox // {
        ExecStart = "${pkg}/bin/losos-repos read-outside --curl ${pkgs.curl}/bin/curl";
        # curl gives up after 20 s (outside::Limit::Seconds).
        RuntimeMaxSec = "30s";
        MemoryMax = "128M";
      };
    };
  };
}
