# What the build's check of nginx.conf (gixy, run by nixpkgs) leaves out, on
# top of nixpkgs' own list. Any other finding fails the build.
#
# A location with one header of its own drops the headers of the level above.
# That is how nginx works, and every location here writes its whole set for
# that reason. The security headers below are the ones that must be in it, so
# a location that drops one fails the build; nix/tests/nginx-headers.nix says
# so sooner, when the flake is evaluated. For the headers nginx sends on to a
# service there is no such list, so that check stays off.
{ lib, options, ... }:

{
  services.nginx.checkConfig = {
    skips = options.services.nginx.checkConfig.skips.default ++ [ "proxy_set_header_redefinition" ];
    extraArgs.add-header-redefinition-headers = lib.concatStringsSep "," (import ./nginx-headers.nix);
  };
}
