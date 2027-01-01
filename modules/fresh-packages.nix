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

  freshLinuxFirmware =
    if lib.versionOlder pkgs.linux-firmware.version "20261224" then
      pkgs.linux-firmware.overrideAttrs (old: {
        version = "20261224";
        src = pkgs.fetchurl {
          url = builtins.replaceStrings [ old.version ] [ "20261224" ] (builtins.head old.src.urls);
          hash = "sha256-E3/XghycnT/hNkhaD2XfCoOmJfvAKDJYmCCHsOPRDZY=";
        };
      })
    else
      pkgs.linux-firmware;
in
{
  programs.ssh.package = freshOpenssh;
  hardware.firmware = lib.mkForce [ freshLinuxFirmware ];
}
