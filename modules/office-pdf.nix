# LosOS Office's PDFs (backend/src/cloud/pdf/): GET /cloud/api/office/pdf/{id}
# has losos-mdx write the document for a paged layout and WeasyPrint lay
# it out, with footnotes at the foot of the page that cites them and the
# table of contents' page numbers. WeasyPrint is a large program reading
# a page a person wrote, so it runs here, apart from LosOS Cloud: one run
# per connection on a socket only the cloud opens, the page on stdin and
# the PDF on stdout, with no network, none of the box's files and bounds
# on time and memory. The cloud puts the pictures inside the page first.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.cloud;
  pkg = config.losos.backend.package;
  weasyprint = pkgs.python3Packages.weasyprint;
  # The faces print.css names; Liberation Sans for the text, DejaVu for
  # code and for any letter Liberation lacks.
  fonts = pkgs.makeFontsConf {
    fontDirectories = [
      pkgs.liberation_ttf
      pkgs.dejavu_fonts
    ];
  };
in
{
  config = lib.mkIf (cfg.enable && pkg != null) {
    systemd.sockets.losos-office-pdf = {
      description = "PDFs of LosOS Office documents";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        # backend/src/bin/losos-cloud.rs's --pdf-socket (modules/cloud.nix).
        ListenStream = "/run/losos-office-pdf/pdf.sock";
        Accept = true;
        SocketUser = "losos-cloud";
        SocketGroup = "losos-cloud";
        SocketMode = "0600";
        MaxConnections = 2;
      };
    };
    systemd.services."losos-office-pdf@" = {
      description = "Make one PDF of a LosOS Office document";
      path = [ weasyprint ];
      environment = {
        FONTCONFIG_FILE = "${fonts}";
        HOME = "/tmp";
        XDG_CACHE_HOME = "/tmp";
      };
      serviceConfig = {
        ExecStart = "${weasyprint}/bin/weasyprint --quiet - -";
        StandardInput = "socket";
        StandardOutput = "socket";
        StandardError = "journal";
        # The cloud waits two minutes (pdf/print.rs).
        RuntimeMaxSec = "110s";
        LogLevelMax = "notice";
        User = "losos-cloud";
        Group = "losos-cloud";
        MemoryMax = "768M";
        CPUQuota = "100%";
        TasksMax = 16;
        Nice = 10;
        UMask = "0077";
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        PrivateNetwork = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        # Not even the cloud's own files: the page comes on stdin.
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
      };
    };
  };
}
