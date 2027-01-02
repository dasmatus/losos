# The edge that manages this box.
#
# A company's own edge may change LosOS Cloud, LosOS Repos and the apps,
# once an administrator connected the box to it on the Mesh page
# (backend/edge-core/src/manage.rs). Its calls come through this box's
# own tunnel, which lands on loopback, so this server takes loopback
# only; the front door's LAN guard turns loopback away, which is why it is
# a server of its own. It tells lososd the call came this way and passes
# the box's proxy token the edge sends; lososd checks the token and the
# gateway the box joined on every call and opens only the sections
# backend/sections.json lists under `edge`. Nothing a person can send
# reaches lososd from here: no spare key, no signed-in name.
#
# On a box that is not reachable from outside, the tunnel ends at a port
# with this server and nothing else, so an edge that sends anything more
# than its own calls gets a 404.
{ config, lib, ... }:

let
  link = config.lososInternal.edgeLink;
  listen = [
    {
      addr = if link.joined then "127.0.0.1" else "0.0.0.0";
      port = if link.joined then link.managePort else 80;
    }
  ];
  served = link.live && config.losos.admin.enable && config.services.nginx.enable;
in
{
  imports = [ ./link.nix ];

  config.services.nginx.virtualHosts = {
    # What any other name on that port gets.
    losos-manage-only = lib.mkIf (served && link.joined) {
      inherit listen;
      default = true;
      serverName = "_";
      locations."/".return = "404";
    };

    losos-manage = lib.mkIf served {
      # `.invalid` never resolves, so no browser or public route can ask for it:
      # Traefik on the edge routes a box by its own host names only.
      serverName = "losos-manage.invalid";
      inherit listen;
      locations."/".return = "404";
      # Asked only through /basic/ (modules/basic-setup.nix).
      locations."/api/basic/".return = "404";
      locations."/api/" = {
        proxyPass = "http://127.0.0.1:${toString config.losos.admin.apiPort}";
        extraConfig = ''
          allow 127.0.0.1;
          deny all;
          proxy_set_header X-Real-IP $remote_addr;
          proxy_set_header X-Losos-Via-Edge 1;
          proxy_set_header Authorization "";
          proxy_set_header Remote-User "";
          proxy_set_header Remote-Groups "";
          proxy_set_header X-Losos-As "";
          proxy_read_timeout 600s;
          proxy_send_timeout 600s;
        '';
      };
    };
  };
}
