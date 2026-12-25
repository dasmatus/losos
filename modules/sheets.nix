# LosOS Sheets: the spreadsheet/database hybrid.
#
# A workbook is one file under /var/lib/losos-sheets, in SQLite's format and
# on Turso's engine (backend/db). The first time Sheets reads a file an older
# build made, it keeps that file as `<workbook-id>.db.before-turso`.
# The service listens only on a Unix socket nginx's group can open; nginx
# puts it behind the same sign-in check as LosOS Office and passes the
# signed-in person in headers the service cannot be handed from anywhere
# else. The importer accepts Excel files and .sheets archives but never
# runs their contents: MDX passes through losos-mdx's sanitizer and archive
# members are checked before use.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.sheets;
  pkg = config.losos.backend.package;
  live = cfg.enable && pkg != null;
  socket = "/run/losos-sheets/http.sock";
  stateDir = "/var/lib/losos-sheets";
  lanOnly = import ./lan-only.nix;
in
{
  config = lib.mkIf live {
    users.users.losos-sheets = {
      isSystemUser = true;
      group = "losos-sheets";
      home = stateDir;
    };
    users.groups.losos-sheets = { };
    users.users.nginx.extraGroups = [ "losos-sheets" ];

    systemd.services.losos-sheets = {
      description = "LosOS Sheets: spreadsheets on Turso's engine, with MDX cells";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      path = [ pkgs.xz ];
      serviceConfig = {
        User = "losos-sheets";
        Group = "losos-sheets";
        ExecStart = lib.escapeShellArgs [
          "${pkg}/bin/losos-sheets"
          "serve"
          "--root"
          stateDir
          "--socket"
          socket
        ];
        StateDirectory = "losos-sheets";
        StateDirectoryMode = "0700";
        RuntimeDirectory = "losos-sheets";
        RuntimeDirectoryMode = "0750";
        ReadWritePaths = [ stateDir ];
        Restart = "on-failure";
        UMask = "0027";
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectProc = "invisible";
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        RestrictAddressFamilies = [
          "AF_UNIX"
        ];
        RestrictNamespaces = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
      };
    };

    systemd.tmpfiles.rules = [
      "d ${stateDir} 0700 losos-sheets losos-sheets -"
    ];

    services.nginx.virtualHosts."losos-front".locations = {
      "/sheets/api/" = {
        proxyPass = "http://unix:${socket}";
        recommendedProxySettings = false;
        extraConfig = ''
          ${lanOnly}
          client_max_body_size 64m;
          proxy_set_header Host $host;
          proxy_set_header X-Losos-Cloud-User "";
          proxy_set_header X-Losos-Cloud-Name "";
        ''
        + lib.optionalString config.losos.identity.enable ''
          auth_request /internal/losos-sheets-authz;
          auth_request_set $losos_sheets_user $upstream_http_remote_user;
          auth_request_set $losos_sheets_name $upstream_http_remote_name;
          proxy_set_header X-Losos-Cloud-User $losos_sheets_user;
          proxy_set_header X-Losos-Cloud-Name $losos_sheets_name;
        '';
      };
    }
    // lib.optionalAttrs config.losos.identity.enable {
      "= /internal/losos-sheets-authz" = {
        proxyPass = "http://127.0.0.1:${toString config.losos.identity.port}/auth/api/authz/auth-request";
        extraConfig = ''
          internal;
          client_max_body_size 0;
          proxy_pass_request_body off;
          proxy_set_header Content-Length "";
          proxy_set_header X-Original-Method $request_method;
          proxy_set_header X-Original-URL https://$host$request_uri;
          proxy_set_header X-Forwarded-For $remote_addr;
        '';
      };
    };
  };
}
