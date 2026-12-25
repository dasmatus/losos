# The admin routes whose request body is over nginx's 10 MB: a person's
# background picture, the disk image of a machine, a mail with its files and
# a GraphQL request.
# All have the same LAN-only guard, sign-in and lososd as the rest of /api/
# (modules/containers.nix, modules/identity.nix), with a body cap of their
# own.
{ lib, config, ... }:

let
  admin = config.losos.admin;
  identity = config.losos.identity.enable;
  askSignIn = ''
    auth_request /internal/losos-authz;
    auth_request_set $losos_user $upstream_http_remote_user;
    auth_request_set $losos_groups $upstream_http_remote_groups;
    proxy_set_header Remote-User $losos_user;
    proxy_set_header Remote-Groups $losos_groups;
    proxy_set_header X-Losos-As "";
  '';
  upload = extraConfig: {
    proxyPass = "http://127.0.0.1:${toString admin.apiPort}";
    extraConfig = ''
      ${import ./lan-only.nix}
      proxy_set_header X-Real-IP $remote_addr;
      proxy_set_header X-Losos-Via-Edge "";
      proxy_set_header X-Losos-Edge "";
      ${lib.optionalString identity askSignIn}
      ${extraConfig}
    '';
  };
in
{
  config = lib.mkIf (admin.enable && admin.ui != null) {
    services.nginx.virtualHosts."losos-front".locations = {
      # A GIF that fills a window is often over 10 MB. The look plugin takes
      # 24 MiB (MAX_IMAGE_BYTES in backend/plugins/look/src/model.rs) and
      # says so itself; the room above it is for that answer.
      "= /api/look/background" = upload ''
        client_max_body_size 32m;
      '';
      # The owner's own disk image for a market machine: gigabytes,
      # streamed through lososd to the edge (backend/src/vm_upload.rs),
      # which holds it to its own size limit. Unbuffered, so nginx does
      # not spool the file to disk first, and with no body cap of its own.
      "= /api/vms/images" = upload ''
        client_max_body_size 0;
        proxy_request_buffering off;
        proxy_http_version 1.1;
        proxy_read_timeout 6h;
        proxy_send_timeout 6h;
      '';
      # A message with its attachments, base64 in the JSON: lososd stops it
      # at 27.7 MiB (MAX_SEND_BYTES in backend/src/mail.rs) and the page
      # offers 20 MiB of files. The waits are those of /api/
      # (modules/containers.nix), which this location takes it out of.
      "= /api/mail/send" = upload ''
        client_max_body_size 32m;
        proxy_read_timeout 600s;
        proxy_send_timeout 600s;
      '';
      # Every JSON route as a field of one (backend/graphql/), so it gets
      # what the largest of them needs: a message with its attachments,
      # which lososd stops at 27.7 MiB (MAX_SEND_BYTES in
      # backend/src/mail.rs) and says so itself, and the wait of
      # /api/market/llm/chat (modules/containers.nix).
      "= /api/graphql" = upload ''
        client_max_body_size 32m;
        proxy_read_timeout 1200s;
        proxy_send_timeout 1200s;
      '';
    };
  };
}
