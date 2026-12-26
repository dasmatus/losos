# The web UI's typeface (nix/slop-sans) where /assets/ alone does not do.
#
# A widget and one of the owner's apps run in a sandboxed frame, an origin
# of its own, and a browser asks for a font across origins only with leave.
# The files hold nothing of the owner's, so any origin gets it; every other
# path gets no header, for add_header sends none for an empty value.
#
# The sign-in page is reached from outside the LAN, where /assets/ may be
# shut, so it reads the same files under /auth/fonts/.
{ config, lib, ... }:
let
  inherit (config.losos) admin identity;
in
{
  config = lib.mkIf (admin.enable && admin.ui != null) {
    services.nginx = {
      appendHttpConfig = ''
        map $uri $losos_font_origin {
            default "";
            "~^/assets/slop-sans-[0-9.]+-[0-9]+\.woff2$" "*";
        }
      '';
      virtualHosts."losos-front" = {
        extraConfig = ''
          add_header Access-Control-Allow-Origin $losos_font_origin always;
        '';
        locations = lib.mkIf identity.enable {
          "~ ^/auth/fonts/(?<losos_font>slop-sans-[0-9.]+-[0-9]+\\.woff2)$" = {
            alias = "${admin.ui}/assets/$losos_font";
            extraConfig = "expires 1y;";
          };
        };
      };
    };
  };
}
