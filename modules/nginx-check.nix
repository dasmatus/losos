# What the build's check of nginx.conf (gixy, run by nixpkgs) leaves out, on
# top of nixpkgs' own list. Any other finding fails the build.
#
# Both report that a location with one header of its own drops the headers of
# the level above. That is how nginx works, and every location here writes its
# whole set for that reason.
{ options, ... }:

{
  services.nginx.checkConfig.skips = options.services.nginx.checkConfig.skips.default ++ [
    "add_header_redefinition"
    "proxy_set_header_redefinition"
  ];
}
