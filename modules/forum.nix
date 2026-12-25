# LosOS Forum and everyone's blog (backend/src/forum/, `losos-forum`).
#
# One service of its own user on a Unix socket only nginx's group may open,
# its tables on Turso's engine under /var/lib/losos-forum. The pages are
# drawn by the server, so they read the same with or without JavaScript, to
# visitors and to search engines; a channel's newer messages come through
# one small script.
#
# Anyone may read. nginx asks LosOS Login who is calling on every request
# (`/internal/losos-app-authz`, never a refusal) and passes the person in
# X-Losos-Forum-User/-Name/-Groups, empty for a visitor, whatever the client
# sent. Writing and the blogs' federation follow the box's connection
# (`losos-gate`, the files lososd keeps under /run/losos): open on a
# tertiary or primary path, read-only behind a local gateway or with no
# edge.
#
# The blogs speak ActivityPub (`/blog/<name>`, WebFinger, signed inboxes and
# deliveries) under the box's public name: the owner's first own domain,
# else the name its edge routes to it.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  live = config.lososInternal.forum.live;
  pkg = config.losos.backend.package;
  socket = "/run/losos-forum/http.sock";
  stateDir = "/var/lib/losos-forum";
  identity =
    config.losos.identity.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  tunnelName = lib.optionalString config.losos.edgeGateway.tunnel.enable config.losos.edgeGateway.hostname;

  # Who is calling, for every request: LosOS Login's answer, or nobody.
  # Whatever the client sent in these headers never gets through.
  person =
    if identity then
      ''
        auth_request /internal/losos-app-authz;
        auth_request_set $losos_forum_user $upstream_http_remote_user;
        auth_request_set $losos_forum_groups $upstream_http_remote_groups;
        auth_request_set $losos_forum_name $upstream_http_remote_name;
        proxy_set_header X-Losos-Forum-User $losos_forum_user;
        proxy_set_header X-Losos-Forum-Groups $losos_forum_groups;
        proxy_set_header X-Losos-Forum-Name $losos_forum_name;
      ''
    else
      ''
        proxy_set_header X-Losos-Forum-User "";
        proxy_set_header X-Losos-Forum-Groups "";
        proxy_set_header X-Losos-Forum-Name "";
      '';

  toForum = ''
    ${person}
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Losos-Proto ${if identity then "$losos_proto" else "$scheme"};
    proxy_set_header X-Losos-Basic-Prefs $cookie_losos_basic;
    proxy_set_header Remote-User "";
    proxy_set_header Remote-Groups "";
    proxy_set_header X-Losos-As "";
    client_max_body_size 1m;
  '';
in
{
  config = lib.mkIf live {
    users.users.losos-forum = {
      isSystemUser = true;
      group = "losos-forum";
      home = stateDir;
    };
    users.groups.losos-forum = { };
    users.users.nginx.extraGroups = [ "losos-forum" ];

    systemd.services.losos-forum = {
      description = "LosOS Forum and the blogs";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      # Deliveries to other servers go through curl (backend/src/forum/activitypub/net.rs).
      path = [ pkgs.curl ];
      serviceConfig = {
        User = "losos-forum";
        Group = "losos-forum";
        ExecStart = lib.escapeShellArgs (
          [
            "${pkg}/bin/losos-forum"
            "serve"
            "--root"
            stateDir
            "--socket"
            socket
            "--ui-dir"
            "${config.losos.admin.ui}"
            "--lososd"
            "127.0.0.1:${toString config.losos.admin.apiPort}"
            "--public-names"
            config.lososInternal.forum.publicNames
          ]
          ++ lib.optionals (tunnelName != "") [
            "--tunnel-name"
            tunnelName
          ]
          ++ lib.optional (config.losos.office.enable && config.losos.office.folder != null) "--office"
          ++ lib.optionals (config.lososInternal.forum.gateDir != "/run/losos") [
            "--run-dir"
            config.lososInternal.forum.gateDir
          ]
          ++ lib.optional config.lososInternal.forum.privateNetwork "--allow-private-net"
        );
        StateDirectory = "losos-forum";
        StateDirectoryMode = "0700";
        RuntimeDirectory = "losos-forum";
        RuntimeDirectoryMode = "0750";
        ReadWritePaths = [ stateDir ];
        Restart = "on-failure";
        RestartSec = 2;
        UMask = "0007";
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
          "AF_INET"
          "AF_INET6"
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
      "d ${stateDir} 0700 losos-forum losos-forum -"
    ];

    # The sidebar's Forum and Blogs entries (backend/src/http.rs, /api/me).
    systemd.services.lososd.environment.LOSOS_FORUM_SOCKET = socket;

    # Public, like LosOS Cloud and LosOS Repos: through an edge this is how
    # the box's forum and blogs are read, and the service decides who may
    # write.
    services.nginx.virtualHosts."losos-front".locations = {
      "/forum/" = {
        proxyPass = "http://unix:${socket}";
        recommendedProxySettings = false;
        extraConfig = toForum;
      };
      "= /forum" = {
        return = "301 /forum/";
      };
      "/blog/" = {
        proxyPass = "http://unix:${socket}";
        recommendedProxySettings = false;
        extraConfig = toForum;
      };
      "= /blog" = {
        return = "301 /blog/";
      };
      "/api/forum/" = {
        proxyPass = "http://unix:${socket}";
        recommendedProxySettings = false;
        extraConfig = toForum;
      };
      "= /.well-known/webfinger" = {
        proxyPass = "http://unix:${socket}";
        recommendedProxySettings = false;
        extraConfig = toForum;
      };
    };
  };
}
