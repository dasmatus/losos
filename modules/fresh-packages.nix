{ lib, pkgs, ... }:

let
  freshOpenssh =
    if lib.versionOlder pkgs.openssh.version "10.7p2" then
      pkgs.openssh.overrideAttrs (old: {
        version = "10.7p2";
        src = pkgs.fetchurl {
          url = builtins.replaceStrings [ old.version ] [ "10.7p2" ] (builtins.head old.src.urls);
          hash = "sha256-FvkQB64LlzC6+qLV8uzwheA+gV0sQoPDJbS/uyDRJGA=";
        };
        patches = lib.filter (patch: !lib.hasInfix "openssh-auth-passwd-include-stdlib" (toString patch)) old.patches;
      })
    else
      pkgs.openssh;
in
{
  programs.ssh.package = freshOpenssh;
}
