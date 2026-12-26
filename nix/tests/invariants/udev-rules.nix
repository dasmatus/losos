# /etc/udev/rules.d stays a real folder (modules/udev-rules.nix).
{
  lib,
  config,
  must,
}:

assert must (lib.hasSuffix "/*" config.environment.etc."udev/rules.d".source)
  "/etc/udev/rules.d is one link to the store: udevd reads every rule again each 3 seconds and a slow box waits minutes for its network card";
true
