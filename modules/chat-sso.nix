# Single sign-on for other Matrix apps (Element and the rest) through LosOS
# Login: nginx's two halves of it. lososd's half is backend/src/chat/sso.rs
# and cas.rs; Synapse's cas_config is in modules/chat.nix.
#
# The app's /login/sso/redirect goes through LosOS Login to lososd's
# /api/chat/sso, which hands the browser a one-time ticket for Synapse.
# Synapse checks it at the loopback listener below.
{
  config,
  lib,
  ...
}:

let
  identityPort = config.losos.identity.port;
  apiPort = toString config.losos.admin.apiPort;
  lanOnly = import ./lan-only.nix;
in
{
  imports = [ ./https-only.nix ];

  config = lib.mkIf config.lososInternal.chat {
    lososInternal.httpsOnly = [ "/_matrix/client/(r0|v3)/login/sso/redirect(/cas)?" ];
    services.nginx.virtualHosts."losos-front".locations = {
      # Single sign-on for other Matrix apps: lososd, with the person
      # LosOS Login knows or nobody, sends them on to LosOS Login or
      # to Synapse's ticket address. https, because LosOS Login's
      # cookie is Secure.
      "~ ^/_matrix/client/(r0|v3)/login/sso/redirect(/cas)?$" = {
        proxyPass = "http://127.0.0.1:${apiPort}";
        recommendedProxySettings = false;
        extraConfig = ''
          ${lanOnly}
          auth_request /internal/losos-chat-sso-authz;
          auth_request_set $losos_user $upstream_http_remote_user;
          auth_request_set $losos_groups $upstream_http_remote_groups;
          rewrite ^ /api/chat/sso break;
          proxy_set_header Host $host;
          proxy_set_header X-Real-IP $remote_addr;
          proxy_set_header X-Losos-Via-Edge "";
          proxy_set_header X-Losos-Edge "";
          proxy_set_header Remote-User $losos_user;
          proxy_set_header Remote-Groups $losos_groups;
          proxy_set_header X-Losos-As "";
        '';
      };
      # Who is signed in, or nobody: never a refusal, so lososd sends
      # nobody to LosOS Login itself, with the way back.
      "= /internal/losos-chat-sso-authz" = {
        proxyPass = "http://127.0.0.1:${toString identityPort}/auth/api/authz/auth-request";
        recommendedProxySettings = false;
        extraConfig = ''
          internal;
          client_max_body_size 0;
          proxy_pass_request_body off;
          proxy_set_header Content-Length "";
          proxy_set_header X-Original-Method $request_method;
          proxy_set_header X-Original-URL https://$host$request_uri;
          proxy_set_header X-Forwarded-For $remote_addr;
          proxy_intercept_errors on;
          error_page 401 403 500 502 503 504 = @losos-chat-sso-nobody;
        '';
      };
      "@losos-chat-sso-nobody".extraConfig = "return 200;";
    };

    # Synapse's one way to lososd: CAS ticket checks, on loopback. lososd's
    # own port takes root, nginx and the log reader alone (modules/daemon.nix),
    # never the owner's account Synapse runs as, so nginx asks for it and
    # passes nothing else through.
    services.nginx.virtualHosts."losos-chat-sso" = {
      serverName = "localhost";
      listen = [
        {
          addr = "127.0.0.1";
          port = config.losos.chat.ssoPort;
        }
      ];
      locations = {
        "/".return = "404";
        "= /proxyValidate" = {
          proxyPass = "http://127.0.0.1:${apiPort}/internal/chat/cas/proxyValidate";
          recommendedProxySettings = false;
          extraConfig = ''
            limit_except GET { deny all; }
            proxy_pass_request_body off;
            proxy_set_header Content-Length "";
            proxy_set_header Cookie "";
            proxy_set_header Authorization "";
            proxy_set_header Remote-User "";
            proxy_set_header Remote-Groups "";
            proxy_set_header X-Losos-As "";
            proxy_set_header X-Losos-Via-Edge "";
            proxy_set_header X-Losos-Edge "";
          '';
        };
      };
    };
  };
}
