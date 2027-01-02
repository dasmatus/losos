# The release this tree is, as a package names its version: nix/version.nix
# without the tag's v. Every package LosOS makes takes its version from here
# (nix/check-versions.ts); only other people's software names its own.
let
  tag = import ./version.nix;
in
assert builtins.substring 0 1 tag == "v";
builtins.substring 1 (builtins.stringLength tag) tag
