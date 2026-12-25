# What a test puts in the place of the T3 Code an edge runs
# (modules/edge-t3code.nix). No option of the operator's.
{
  lib,
  pkgs,
  self,
  ...
}:
let
  package =
    default: description:
    lib.mkOption {
      type = lib.types.package;
      inherit default description;
      internal = true;
    };
in
{
  options.lososInternal.edgeT3code = {
    package = package (import ../../nix/t3code.nix { inherit pkgs; }) "T3 Code, with `bin/t3`.";
    shim =
      package self.packages.x86_64-linux.losos-t3-shim
        "What T3 starts in place of an agent, with `bin/losos-t3-shim`.";
    nameservers = lib.mkOption {
      type = lib.types.nonEmptyListOf lib.types.str;
      default = [
        "9.9.9.9"
        "1.1.1.1"
      ];
      internal = true;
      description = ''
        Where T3 Code looks names up. It cannot use the edge's own resolver,
        which is on the loopback or on a cloud's private network.
      '';
    };
  };
}
