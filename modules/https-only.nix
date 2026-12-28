# Pages that need https although the box also answers on plain http: LosOS
# Login's cookie and the spare key's are Secure. A module names its paths in
# lososInternal.httpsOnly, and the front vhost sends a browser on http to the
# same address on https.
#
# The redirect belongs to the server and not to each location: nginx answers
# a location's `return` before it reads that location's allow, deny and
# auth_request, and the build's check of nginx.conf (gixy) refuses the pair.
{ config, lib, ... }:

{
  options.lososInternal.httpsOnly = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    internal = true;
    description = "Paths of the front vhost served on https only, each a whole regular expression.";
  };

  # modules/identity.nix defines $losos_proto.
  config = lib.mkIf (config.losos.identity.enable && config.lososInternal.httpsOnly != [ ]) {
    services.nginx.appendHttpConfig = ''
      map "$losos_proto:$uri" $losos_needs_https {
        default 0;
        ${lib.concatMapStringsSep "\n  " (path: ''"~^http:${path}\z" 1;'') config.lososInternal.httpsOnly}
      }
    '';
    services.nginx.virtualHosts."losos-front".extraConfig = ''
      if ($losos_needs_https) {
        return 301 https://$host$request_uri;
      }
    '';
  };
}
